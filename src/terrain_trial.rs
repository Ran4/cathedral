//! The private picture host, the tables it reads and those it writes. This
//! module is test-only.

use bevy::math::Vec3;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

mod census;
mod host;
pub(crate) mod input;

fn directory(key: &str) -> PathBuf {
    let dir = PathBuf::from(
        std::env::var_os(key)
            .unwrap_or_else(|| panic!("{key} must point to a dedicated service mount")),
    );
    assert!(dir.is_absolute() && dir.is_dir());
    assert_eq!(dir.canonicalize().unwrap(), dir);
    dir
}

fn output(name: &str, head: &str) -> BufWriter<std::fs::File> {
    assert!(
        name.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    );
    let path = directory("CATHEDRAL_TERRAIN_TRACE").join(format!("{name}.tsv"));
    let mut log = BufWriter::new(std::fs::File::create_new(path).unwrap());
    writeln!(log, "{}", head.replace(' ', "\t")).unwrap();
    log
}

fn xyz(p: Vec3) -> String {
    format!("{}\t{}\t{}", p.x, p.y, p.z)
}
