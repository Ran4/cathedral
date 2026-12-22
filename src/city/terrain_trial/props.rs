//! What hangs on a house goes up with it.
use super::View;
use crate::city::MeshData;

pub(in crate::city) fn move_sign(
    view: &View,
    id: &str,
    edge: usize,
    start: [usize; 4],
    batches: [&mut MeshData; 4],
) {
    let y = view.town_lift(id);
    let mut count = 0;
    for (batch, first) in batches.into_iter().zip(start) {
        count += batch.positions.len() - first;
        super::parcels::shift(batch, first, y);
    }
    if count > 0 {
        eprintln!("M2_SIGN id={id} edge={edge} vertices={count} y={y}");
    }
}
