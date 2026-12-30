//! Connections to the cloud voices, held open for whoever is about to speak.
//!
//! To open one takes a tenth of a second, which is as long as the voice itself
//! needs. The city says who the player is talking to for as long as they are,
//! and says it again every few seconds ([`Tts::prepare`](cathedral_sim::Tts));
//! a line nobody asks for any more is hung up. An open line costs no credits.

use std::{
    collections::HashMap,
    future::Future,
    sync::{Arc, Mutex, Weak},
    time::Duration,
};

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::{
    sync::{oneshot, watch},
    task::JoinHandle,
    time::{Instant, interval_at, sleep_until, timeout},
};
use tokio_tungstenite::tungstenite::Message;

use crate::{websocket::Socket, worker::log};

/// How long a line is held after it was last asked for. The city asks every
/// four seconds.
pub(crate) const HOLD: Duration = Duration::from_secs(10);
/// The provider hangs up after twenty seconds without a message.
const KEEP_ALIVE: Duration = Duration::from_secs(8);
/// How long after a line the provider may still be sending the end of it.
const OLD_END: Duration = Duration::from_secs(1);
/// The player talks to one person at a time. The others are those they have
/// just turned away from.
const MAX_LINES: usize = 3;

enum Place {
    /// With its keeper, who gives it up when asked.
    Waiting {
        ask: oneshot::Sender<()>,
        keeper: JoinHandle<Option<Socket>>,
    },
    /// Somebody is speaking on it, for as long as they hold their claim. One
    /// who fails, or is given up, just lets go of it.
    InUse(Weak<()>),
}

struct Line {
    until: watch::Sender<Instant>,
    place: Place,
    spoken_on: Option<Instant>,
}

impl Line {
    fn is_over(&self) -> bool {
        match &self.place {
            Place::Waiting { keeper, .. } => keeper.is_finished(),
            Place::InUse(claim) => claim.strong_count() == 0,
        }
    }
}

/// What there was to speak on.
#[derive(Default)]
pub(crate) struct Taken {
    /// None: whoever wants to speak opens a connection of their own. If they
    /// have the claim they may leave it here afterwards.
    pub socket: Option<Socket>,
    /// The end of the line before this one may still be on its way.
    pub old_end: bool,
    claim: Option<Arc<()>>,
}

/// The open lines, by voice id.
pub(crate) struct HeldLines {
    hold: Duration,
    lines: Mutex<HashMap<String, Line>>,
}

impl HeldLines {
    pub fn new(hold: Duration) -> Self {
        Self {
            hold,
            lines: Mutex::default(),
        }
    }

    /// Hold a line to this voice from now on. `open` makes the connection if
    /// there is none.
    pub fn hold(
        &self,
        voice_id: &str,
        open: impl Future<Output = Option<Socket>> + Send + 'static,
    ) {
        let until = Instant::now() + self.hold;
        let mut lines = self.lines.lock().expect("held lines");
        lines.retain(|_, line| !line.is_over());
        if let Some(line) = lines.get(voice_id) {
            line.until.send_replace(until);
            return;
        }
        if lines.len() >= MAX_LINES {
            let oldest = lines
                .iter()
                .min_by_key(|(_, line)| *line.until.borrow())
                .map(|(voice_id, _)| voice_id.clone());
            // Its keeper hangs up when there is nobody left to ask for it.
            oldest.and_then(|voice_id| lines.remove(&voice_id));
        }
        let (until, watched) = watch::channel(until);
        let line = Line {
            until,
            place: wait_with(open, watched),
            spoken_on: None,
        };
        lines.insert(voice_id.to_string(), line);
    }

    /// The open line to this voice, or the one that is just being opened.
    pub async fn take(&self, voice_id: &str) -> Taken {
        let mut taken = Taken::default();
        let place = {
            let mut lines = self.lines.lock().expect("held lines");
            let Some(line) = lines.get_mut(voice_id) else {
                return taken;
            };
            if matches!(line.place, Place::InUse(_)) && !line.is_over() {
                return taken;
            }
            let claim = Arc::new(());
            let place = std::mem::replace(&mut line.place, Place::InUse(Arc::downgrade(&claim)));
            taken.claim = Some(claim);
            taken.old_end = line.spoken_on.is_some_and(|at| at.elapsed() < OLD_END);
            place
        };
        if let Place::Waiting { ask, keeper } = place
            && ask.send(()).is_ok()
        {
            taken.socket = keeper.await.ok().flatten();
        }
        taken
    }

    /// A line has been spoken to its end. The connection is kept if the talk
    /// goes on and it was spoken on by whoever had the claim to it.
    pub fn give_back(&self, voice_id: &str, taken: Taken, socket: Socket) {
        let now = Instant::now();
        let mut lines = self.lines.lock().expect("held lines");
        if let Some(claim) = &taken.claim
            && let Some(line) = lines.get_mut(voice_id)
            && matches!(&line.place, Place::InUse(user) if user.as_ptr() == Arc::as_ptr(claim))
            && *line.until.borrow() > now
        {
            let watched = line.until.subscribe();
            line.place = wait_with(std::future::ready(Some(socket)), watched);
            line.spoken_on = Some(now);
        } else {
            hang_up(socket);
        }
    }
}

fn wait_with(
    open: impl Future<Output = Option<Socket>> + Send + 'static,
    until: watch::Receiver<Instant>,
) -> Place {
    let (ask, asked) = oneshot::channel();
    let keeper = tokio::spawn(keep(open, until, asked));
    Place::Waiting { ask, keeper }
}

/// Keep one line alive until somebody speaks on it (`Some`), the talk is over,
/// or the provider has hung up.
async fn keep(
    open: impl Future<Output = Option<Socket>>,
    mut until: watch::Receiver<Instant>,
    mut asked: oneshot::Receiver<()>,
) -> Option<Socket> {
    let mut socket = open.await?;
    let mut beat = interval_at(Instant::now() + KEEP_ALIVE, KEEP_ALIVE);
    let mut answered = true;
    loop {
        let limit = *until.borrow_and_update();
        tokio::select! {
            biased;
            asked = &mut asked => match asked {
                Ok(()) => return Some(socket),
                Err(_) => break,
            },
            changed = until.changed() => if changed.is_err() {
                break;
            },
            () = sleep_until(limit) => break,
            _ = beat.tick() => {
                // `keep_alive` resets the provider's clock and is not answered.
                // The ping is, and tells a live line from one whose network
                // has gone.
                if !answered || !stay(&mut socket).await {
                    return None;
                }
                answered = false;
            }
            frame = socket.next() => match frame {
                Some(Ok(Message::Pong(_))) => answered = true,
                // Whoever speaks next opens a line of their own and is told why.
                Some(Ok(Message::Text(raw))) if is_refusal(raw.as_str()) => {
                    log("tts", "a held line was refused; the next line is told why");
                    break;
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
                Some(Ok(_)) => {}
            },
        }
    }
    hang_up(socket);
    None
}

fn is_refusal(message: &str) -> bool {
    serde_json::from_str::<Value>(message).is_ok_and(|message| !message["error"].is_null())
}

async fn stay(socket: &mut Socket) -> bool {
    let keep_alive = Message::text(json!({"keep_alive": true}).to_string());
    socket.send(keep_alive).await.is_ok()
        && socket.send(Message::Ping(Vec::new().into())).await.is_ok()
}

/// Close on the side: the line is over, and nobody waits for a courtesy.
pub(crate) fn hang_up(mut socket: Socket) {
    tokio::spawn(async move {
        let _ = timeout(Duration::from_secs(1), socket.close(None)).await;
    });
}
