//! Connections to the cloud voices, held open for whoever is about to speak.
//!
//! To open one takes a tenth of a second, which is as long as the voice itself
//! needs. The city says who the player is talking to for as long as they are,
//! and says it again every few seconds ([`Tts::prepare`](cathedral_sim::Tts));
//! a line nobody asks for any more is hung up. An open line costs no credits.

use std::{collections::HashMap, future::Future, sync::Mutex, time::Duration};

use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::{
    sync::{oneshot, watch},
    task::JoinHandle,
    time::{Instant, interval_at, sleep_until, timeout},
};
use tokio_tungstenite::tungstenite::Message;

use crate::websocket::Socket;

/// How long a line is held after it was last asked for. The city asks every
/// four seconds.
pub(crate) const HOLD: Duration = Duration::from_secs(10);
/// The provider hangs up after twenty seconds without a message.
const KEEP_ALIVE: Duration = Duration::from_secs(8);
/// The player talks to one person at a time. The others are those they have
/// just turned away from.
const MAX_LINES: usize = 3;

enum Place {
    /// With its keeper, who gives it up when asked.
    Waiting {
        ask: oneshot::Sender<()>,
        keeper: JoinHandle<Option<Socket>>,
    },
    /// Somebody is speaking on it.
    InUse,
}

struct Line {
    until: watch::Sender<Instant>,
    place: Place,
}

impl Line {
    fn is_over(&self, now: Instant) -> bool {
        match &self.place {
            Place::Waiting { keeper, .. } => keeper.is_finished(),
            Place::InUse => *self.until.borrow() <= now,
        }
    }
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
        let now = Instant::now();
        let until = now + self.hold;
        let mut lines = self.lines.lock().expect("held lines");
        lines.retain(|_, line| !line.is_over(now));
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
        let place = wait_with(open, watched);
        lines.insert(voice_id.to_string(), Line { until, place });
    }

    /// The open line to this voice, or the one that is just being opened.
    pub async fn take(&self, voice_id: &str) -> Option<Socket> {
        let (ask, keeper) = {
            let mut lines = self.lines.lock().expect("held lines");
            let line = lines.get_mut(voice_id)?;
            match std::mem::replace(&mut line.place, Place::InUse) {
                Place::Waiting { ask, keeper } => (ask, keeper),
                Place::InUse => return None,
            }
        };
        ask.send(()).ok()?;
        keeper.await.ok().flatten()
    }

    /// The line has been spoken on. It is kept if the talk goes on.
    pub fn give_back(&self, voice_id: &str, socket: Socket) {
        let mut lines = self.lines.lock().expect("held lines");
        match lines.get_mut(voice_id) {
            Some(line)
                if matches!(line.place, Place::InUse) && !line.is_over(Instant::now()) =>
            {
                let watched = line.until.subscribe();
                line.place = wait_with(std::future::ready(Some(socket)), watched);
            }
            _ => hang_up(socket),
        }
    }

    /// The line failed while it was spoken on. The next one is a new one.
    pub fn forget(&self, voice_id: &str) {
        let mut lines = self.lines.lock().expect("held lines");
        if lines
            .get(voice_id)
            .is_some_and(|line| matches!(line.place, Place::InUse))
        {
            lines.remove(voice_id);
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
                Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
                Some(Ok(_)) => {}
            },
        }
    }
    hang_up(socket);
    None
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
