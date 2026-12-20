//! Optional movement evidence for the real Highmarket fixture. The caller
//! supplies copies in its own temporary directory. No save browser or normal
//! slot directory is involved. Keep each sample separate from its screenshot.

use super::*;
use crate::smart_actors::bridge::BridgeEvent;
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
    time::Instant,
};

pub(super) fn record_if_requested(config: &crate::config::AppConfig) {
    let Some(flag) = std::env::var_os("CATHEDRAL_BELLFOOT_TRACE") else {
        return;
    };
    assert_eq!(flag, "1");
    assert!(config.smart_actors.fake_backend && config.smart_actors.tts_backend == "off");
    let dir = std::env::temp_dir().join("bellfoot-trace");
    assert_eq!(dir.canonicalize().unwrap(), dir);
    let list = dir.join("cases.tsv");
    assert_eq!(list.canonicalize().unwrap(), list);
    let cases = fs::read_to_string(list).unwrap();
    assert!(!cases.is_empty());
    for line in cases.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [slot, steps, clear_at] = fields.as_slice() else {
            panic!("expected slot, step count and clearing step")
        };
        let steps: usize = steps.parse().unwrap();
        let clear_at: usize = clear_at.parse().unwrap();
        assert!((1..=20000).contains(&steps) && clear_at <= steps);
        assert!(!slot.is_empty() && slot.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
        probe(config, &dir, slot, steps, clear_at);
    }
}

fn probe(config: &crate::config::AppConfig, dir: &Path, slot: &str, steps: usize, clear_at: usize) {
    let file = dir.join(format!("{slot}.save"));
    assert_eq!(file.canonicalize().unwrap(), file);
    let checkpoint = cathedral_backends::save::read_slot(dir, slot)
        .unwrap()
        .checkpoint;
    let now = checkpoint.now;
    // The snapshot lies anywhere within a slice. Poll immediately after
    // each *next* movement boundary, independently of the rendering rate.
    let mut boundary = serde_json::to_value(checkpoint).unwrap()["state"]["movement_now"]
        .as_f64()
        .unwrap();
    assert!((0.0..sim::MOVEMENT_TICK_SECONDS).contains(&(now - boundary)));
    let (handle, events, _guard, mut engine) = local_engine::spawn(
        &config.smart_actors,
        &config.weather,
        &SaveSettings {
            dir: dir.to_owned(),
            boot_slot: Some(slot.into()),
        },
    );
    handle
        .try_send(BridgeCommand::Hello {
            position_m: Position::new(0., 0.91, 95.).unwrap(),
            spatial_seq: 0,
        })
        .unwrap();
    let mut output = BufWriter::new(fs::File::create_new(dir.join(format!("{slot}.tsv"))).unwrap());
    writeln!(output,"step\tclock_s\tmovement_s\tday\tfraction\train\tid\tx\ty\tz\twalking\tclaim\tdest_x\tdest_z").unwrap();
    let mut restored = false;
    let mut claimed = false;
    let mut tracked = std::collections::BTreeSet::new();
    let mut spent = Duration::ZERO;
    for step in 0..=steps {
        if step != 0 {
            boundary += sim::MOVEMENT_TICK_SECONDS;
        }
        if clear_at > 0 && step == clear_at {
            handle
                .try_send(BridgeCommand::SetWeatherOverride {
                    kind: WeatherKind::Clear,
                    intensity: None,
                })
                .unwrap();
        }
        let elapsed = if step == 0 { 0. } else { boundary - now + 1e-7 };
        let start = Instant::now();
        engine.pump(elapsed);
        spent += start.elapsed();
        while let Some(event) = events.try_recv() {
            match event {
                BridgeEvent::Restored { .. } => restored = true,
                BridgeEvent::Disconnected(reason) => panic!("{slot} at {step}: {reason}"),
                _ => {}
            }
        }
        assert!(restored, "{slot}: no restored city");
        let (town, round) = (engine.world().unwrap(), engine.round().unwrap());
        let time = town.current_time.unwrap();
        let rain = town.current_weather.unwrap().precipitation;
        for actor in town.characters.values() {
            let p = actor.position_m();
            let id = actor.id();
            let claim = round.weather_shelter(town, id) == Some(Roof::Bellfoot.id());
            if claim {
                tracked.insert(id.clone());
                claimed = true;
            }
            if !tracked.contains(id)
                && (!(25.0..=46.0).contains(&p.x) || !(-180.0..=-154.0).contains(&p.z))
            {
                continue;
            }
            if !town.is_present(id) {
                continue;
            }
            let end = actor
                .state
                .movement
                .as_ref()
                .and_then(|m| m.path.last())
                .copied()
                .unwrap_or(p);
            writeln!(output,"{step}\t{:.9}\t{boundary:.9}\t{}\t{:.12}\t{rain:.6}\t{}\t{:.6}\t{:.6}\t{:.6}\t{}\t{}\t{:.6}\t{:.6}",
                     now+elapsed,time.day,time.fraction,id.as_str(),p.x,p.y,p.z,u8::from(actor.is_walking()),u8::from(claim),end.x,end.z).unwrap();
        }
    }
    output.flush().unwrap();
    assert!(claimed, "{slot}: no Bellfoot claim measured");
    println!(
        "BELLFOOT_TRACE {slot} start={now:.9} last={boundary:.9} steps={steps} holders={} pump_s={:.5}",
        tracked.len(),
        spent.as_secs_f64()
    );
}
