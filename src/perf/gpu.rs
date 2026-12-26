//! What each pass of the renderer takes of the graphics card.
//!
//! Bevy reads the clocks of the card some frames later and keeps the last hundred numbers of each
//! pass, so at the end of a run it knows of the last place alone. Here they are summed over the same
//! windows as the stages, so that every place on the way has its own.

use std::collections::BTreeMap;

use bevy::{
    diagnostic::{DiagnosticMeasurement, DiagnosticsStore},
    platform::time::Instant,
};
use serde_json::{Map, Value, json};

const TIME: &str = "/elapsed_gpu";
const CORNERS: &str = "/vertex_shader_invocations";

/// The sums of this window, by the name of the pass.
#[derive(Default)]
pub(super) struct Passes {
    /// When the newest numbers came.
    last: Option<Instant>,
    /// The frames that they are of.
    frames: u32,
    ms: BTreeMap<String, f64>,
    corners: BTreeMap<String, f64>,
}

impl Passes {
    /// Add what has come since the last time, once a frame. If a frame has several passes of one
    /// name, that name gets them all.
    pub(super) fn gather(&mut self, store: &DiagnosticsStore) {
        let last = self.last;
        let is_new = |found: &&DiagnosticMeasurement| last.is_none_or(|last| found.time > last);
        for diagnostic in store.iter() {
            let Some(path) = diagnostic.path().as_str().strip_prefix("render/") else {
                continue;
            };
            let (name, sums) = if let Some(name) = path.strip_suffix(TIME) {
                (name, &mut self.ms)
            } else if let Some(name) = path.strip_suffix(CORNERS) {
                (name, &mut self.corners)
            } else {
                continue;
            };
            let Some(newest) = diagnostic.measurement().filter(is_new) else {
                continue;
            };
            let found = diagnostic.measurements().filter(is_new);
            let found: f64 = found.map(|found| found.value).sum();
            if let Some(sum) = sums.get_mut(name) {
                *sum += found;
            } else {
                sums.insert(name.to_owned(), found);
            }
            self.last = self.last.max(Some(newest.time));
        }
        self.frames += u32::from(self.last > last);
    }

    /// The means for a frame, and then a new window.
    pub(super) fn take(&mut self) -> Value {
        let frames = std::mem::take(&mut self.frames);
        let mean = |sums: &mut BTreeMap<String, f64>| {
            let sums = std::mem::take(sums).into_iter();
            sums.map(|(name, sum)| (name, (sum / f64::from(frames.max(1))).into()))
                .collect::<Map<String, Value>>()
        };
        json!({"frames": frames, "ms": mean(&mut self.ms), "corners": mean(&mut self.corners)})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::diagnostic::{Diagnostic, DiagnosticPath};

    fn tell(store: &mut DiagnosticsStore, path: &'static str, time: Instant, value: f64) {
        let path = DiagnosticPath::new(path);
        if store.get(&path).is_none() {
            store.add(Diagnostic::new(path.clone()));
        }
        let diagnostic = store.get_mut(&path).unwrap();
        diagnostic.add_measurement(DiagnosticMeasurement { time, value });
    }

    #[test]
    fn every_window_has_the_passes_of_its_own_frames() {
        let (mut store, mut passes) = (DiagnosticsStore::default(), Passes::default());
        let start = Instant::now();
        let at = |ms: u64| start + std::time::Duration::from_millis(ms);
        passes.gather(&store);
        // Two shadows of one name in the first frame, and none in the second.
        tell(&mut store, "render/shadow/elapsed_gpu", at(1), 2.0);
        tell(&mut store, "render/shadow/elapsed_gpu", at(1), 3.0);
        tell(&mut store, "render/main/elapsed_gpu", at(1), 1.0);
        tell(&mut store, "render/main/elapsed_cpu", at(1), 9.0);
        tell(
            &mut store,
            "render/main/vertex_shader_invocations",
            at(1),
            60.0,
        );
        tell(&mut store, "fps", at(1), 100.0);
        passes.gather(&store);
        // A frame in which nothing came from the card.
        passes.gather(&store);
        tell(&mut store, "render/main/elapsed_gpu", at(2), 2.0);
        passes.gather(&store);
        assert_eq!(
            passes.take(),
            json!({"frames": 2, "ms": {"main": 1.5, "shadow": 2.5}, "corners": {"main": 30.0}})
        );

        tell(&mut store, "render/main/elapsed_gpu", at(3), 7.0);
        passes.gather(&store);
        assert_eq!(
            passes.take(),
            json!({"frames": 1, "ms": {"main": 7.0}, "corners": {}})
        );
        assert_eq!(passes.take(), json!({"frames": 0, "ms": {}, "corners": {}}));
    }
}
