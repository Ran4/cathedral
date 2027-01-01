//! Save slots (D06): one file per slot, `<dir>/<slot>.save`.
//!
//! The first line is a small JSON [`SlotHeader`] — version, label, wall-clock
//! save time — so a slot list never has to decode a city; the rest of the file
//! is the gzip'd JSON of a [`SaveGame`].
//!
//! Writes run on one worker thread ([`SaveWriter`]), never in the engine pump
//! (D05): encode, decode the bytes back as a check, write `<slot>.tmp` and
//! fsync it, keep the previous save as `<slot>.bak`, then rename the new file
//! into place. A load during play reads and decodes on the same thread, so it
//! always sees a save requested before it.

use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    thread::{self, JoinHandle},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use cathedral_sim::{CHECKPOINT_VERSION, Checkpoint, CheckpointLabel};
use crossbeam_channel::{Receiver, Sender, unbounded};
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde::{Deserialize, Serialize};

/// The player state only the host has. The sim knows where the player stands
/// and which way they face; where they look and whether they fly are the
/// controller's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct HostSave {
    /// Radians, positive up.
    pub pitch: f32,
    pub flying: bool,
    /// A save from before there were dreams has none.
    #[serde(default)]
    pub dreams: Dreams,
}

/// What the player has dreamt. Nobody in the city knows of it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dreams {
    /// What a raven has carried to its nest, one bit for each kind of thing.
    pub nest: u8,
    /// How many dreams there have been.
    pub had: u32,
    /// Nights without one since the last.
    pub nights: u32,
    /// The night that was counted last, by the day on which it began.
    pub last: Option<i64>,
}

/// Everything one slot holds.
#[derive(Clone, Serialize, Deserialize)]
pub struct SaveGame {
    pub checkpoint: Checkpoint,
    pub host: HostSave,
}

/// A slot's first line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotHeader {
    pub version: u32,
    pub label: CheckpointLabel,
    /// Wall-clock seconds since the Unix epoch.
    pub saved_at_unix: u64,
}

/// What one write cost, for the log line.
#[derive(Debug, Clone, PartialEq)]
pub struct SlotWrite {
    pub path: PathBuf,
    pub json_bytes: usize,
    pub file_bytes: usize,
    pub encode_ms: f64,
    pub write_ms: f64,
}

/// A slot name is a file stem: 1–64 of `[A-Za-z0-9_-]`.
pub fn slot_path(dir: &Path, slot: &str) -> Result<PathBuf, String> {
    let valid = (1..=64).contains(&slot.len())
        && slot
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    if !valid {
        return Err(format!(
            "slot name {slot:?} must be 1-64 letters, digits, `_` or `-`"
        ));
    }
    Ok(dir.join(format!("{slot}.save")))
}

/// The other of the two cities, for a player who looks for a save of it.
pub struct OtherCity {
    /// As `CATHEDRAL_CITY` names it.
    pub name: &'static str,
    /// As the player is told of it.
    pub told: &'static str,
    pub saves: PathBuf,
}

/// The city that does not keep its slots in `dir`. The one that climbs has its own in
/// `terraces`, below those of the level one.
pub fn other_city(dir: &Path) -> OtherCity {
    if dir.ends_with("terraces") {
        OtherCity {
            name: "level",
            told: "the level city",
            saves: dir.parent().unwrap_or(dir).to_path_buf(),
        }
    } else {
        OtherCity {
            name: "terraces",
            told: "the city that climbs",
            saves: dir.join("terraces"),
        }
    }
}

/// Encode, check and atomically write one slot.
pub fn write_slot(dir: &Path, slot: &str, game: &SaveGame) -> Result<SlotWrite, String> {
    let path = slot_path(dir, slot)?;
    let started = Instant::now();
    let json = serde_json::to_vec(game).map_err(|error| format!("could not encode: {error}"))?;
    serde_json::from_slice::<SaveGame>(&json)
        .map_err(|error| format!("the encoded save does not decode: {error}"))?;
    let header = SlotHeader {
        version: game.checkpoint.version,
        label: game.checkpoint.label.clone(),
        saved_at_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs()),
    };
    let mut bytes = serde_json::to_vec(&header).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    let mut gzip = GzEncoder::new(bytes, Compression::default());
    gzip.write_all(&json).map_err(|error| error.to_string())?;
    let bytes = gzip.finish().map_err(|error| error.to_string())?;
    let encode_ms = started.elapsed().as_secs_f64() * 1e3;

    let started = Instant::now();
    let io = |error: std::io::Error| format!("could not write {}: {error}", path.display());
    fs::create_dir_all(dir).map_err(io)?;
    let tmp = path.with_extension("tmp");
    let mut file = File::create(&tmp).map_err(io)?;
    file.write_all(&bytes).map_err(io)?;
    file.sync_all().map_err(io)?;
    drop(file);
    if path.exists() {
        fs::rename(&path, path.with_extension("bak")).map_err(io)?;
    }
    fs::rename(&tmp, &path).map_err(io)?;
    Ok(SlotWrite {
        json_bytes: json.len(),
        file_bytes: bytes.len(),
        encode_ms,
        write_ms: started.elapsed().as_secs_f64() * 1e3,
        path,
    })
}

/// The file that a slot is read from.
fn slot_file(dir: &Path, slot: &str) -> Result<PathBuf, String> {
    let path = slot_path(dir, slot)?;
    // A crash between `write_slot`'s two renames leaves only the previous save.
    let previous = path.with_extension("bak");
    Ok(if !path.exists() && previous.exists() {
        previous
    } else {
        path
    })
}

/// The other city, if it has this slot and the one with its slots in `dir` has not.
pub fn saved_elsewhere(dir: &Path, slot: &str) -> Option<OtherCity> {
    let other = other_city(dir);
    let has = |dir: &Path| slot_file(dir, slot).is_ok_and(|path| path.exists());
    (!has(dir) && has(&other.saves)).then_some(other)
}

/// Read and decode one slot. A save of another format version is refused on
/// its header, before the city is decoded. A slot that only the other city has is
/// refused with how to play there.
pub fn read_slot(dir: &Path, slot: &str) -> Result<SaveGame, String> {
    let path = slot_file(dir, slot)?;
    let file = File::open(&path).map_err(|error| match saved_elsewhere(dir, slot) {
        Some(OtherCity { name, told, .. }) => format!(
            "it was saved in {told}, so start the game with CATHEDRAL_CITY={name} to play it"
        ),
        None => format!("{}: {error}", path.display()),
    })?;
    let mut reader = BufReader::new(file);
    let header = read_header(&mut reader)?;
    if header.version != CHECKPOINT_VERSION {
        return Err(format!(
            "slot {slot} is from another build of the game (save format {}; this one reads \
             {CHECKPOINT_VERSION})",
            header.version
        ));
    }
    let mut json = Vec::new();
    GzDecoder::new(reader)
        .read_to_end(&mut json)
        .map_err(|error| format!("slot {slot} is damaged: {error}"))?;
    serde_json::from_slice(&json).map_err(|error| format!("slot {slot} does not decode: {error}"))
}

/// Every slot in `dir` with a readable header, newest first. Headers only.
pub fn list_slots(dir: &Path) -> Vec<(String, SlotHeader)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut slots: Vec<(String, SlotHeader)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension()? != "save" {
                return None;
            }
            let slot = path.file_stem()?.to_str()?.to_string();
            let header = read_header(&mut BufReader::new(File::open(&path).ok()?)).ok()?;
            Some((slot, header))
        })
        .collect();
    slots.sort_by(|a, b| {
        b.1.saved_at_unix
            .cmp(&a.1.saved_at_unix)
            .then_with(|| a.0.cmp(&b.0))
    });
    slots
}

fn read_header(reader: &mut impl BufRead) -> Result<SlotHeader, String> {
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|error| format!("unreadable save header: {error}"))?;
    serde_json::from_str(&line).map_err(|error| format!("not a save file: {error}"))
}

/// One finished write.
pub struct SaveOutcome {
    pub slot: String,
    pub result: Result<SlotWrite, String>,
}

/// One finished read: the decoded slot, or why it could not be had.
pub struct LoadOutcome {
    pub slot: String,
    /// Reading and decoding, on the save thread.
    pub read_ms: f64,
    pub result: Result<SaveGame, String>,
}

enum Job {
    Write(String, Box<SaveGame>),
    Read(String),
}

/// The one thread every save is written and read on. Dropping it waits for
/// the jobs already handed to it, so a save requested just before quitting
/// lands.
pub struct SaveWriter {
    jobs: Option<Sender<Job>>,
    done: Receiver<SaveOutcome>,
    loads: Receiver<LoadOutcome>,
    thread: Option<JoinHandle<()>>,
}

impl SaveWriter {
    pub fn spawn(dir: PathBuf) -> Result<Self, String> {
        let (jobs, inbox) = unbounded::<Job>();
        let (report, done) = unbounded();
        let (report_load, loads) = unbounded();
        let thread = thread::Builder::new()
            .name("save-writer".into())
            .spawn(move || {
                for job in inbox {
                    let sent = match job {
                        Job::Write(slot, game) => {
                            let result = write_slot(&dir, &slot, &game);
                            report.send(SaveOutcome { slot, result }).is_ok()
                        }
                        Job::Read(slot) => {
                            let started = Instant::now();
                            let result = read_slot(&dir, &slot);
                            let read_ms = started.elapsed().as_secs_f64() * 1e3;
                            report_load
                                .send(LoadOutcome {
                                    slot,
                                    read_ms,
                                    result,
                                })
                                .is_ok()
                        }
                    };
                    if !sent {
                        break;
                    }
                }
            })
            .map_err(|error| format!("could not start the save writer: {error}"))?;
        Ok(Self {
            jobs: Some(jobs),
            done,
            loads,
            thread: Some(thread),
        })
    }

    pub fn save(&self, slot: String, game: SaveGame) -> Result<(), String> {
        self.send(Job::Write(slot, Box::new(game)))
    }

    /// Read and decode a slot off the caller's thread; [`Self::loaded`] hands
    /// it back.
    pub fn load(&self, slot: String) -> Result<(), String> {
        self.send(Job::Read(slot))
    }

    fn send(&self, job: Job) -> Result<(), String> {
        self.jobs
            .as_ref()
            .and_then(|jobs| jobs.send(job).ok())
            .ok_or_else(|| "the save writer has stopped".to_string())
    }

    /// The writes finished since the last call.
    pub fn finished(&self) -> Vec<SaveOutcome> {
        self.done.try_iter().collect()
    }

    /// The reads finished since the last call.
    pub fn loaded(&self) -> Vec<LoadOutcome> {
        self.loads.try_iter().collect()
    }
}

impl Drop for SaveWriter {
    fn drop(&mut self) {
        self.jobs = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
