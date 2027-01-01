//! How far it is from one node to every other.
use super::NavData;
use crate::work;

/// Nodes wait in rows of so many metres, and the nearest row is taken first. As long as one
/// of the common edges: a wider row has more nodes that are taken before their way is the
/// shortest, and are taken again.
const ROW_M: f64 = 4.0;
/// The end of a row.
const NOBODY: u32 = u32::MAX;

impl NavData {
    /// The length of the shortest way from `start` to every node, and infinity where there is
    /// none. It is the least of the sums along all the ways, whatever order the nodes are taken
    /// in, so the rows give each bit that a heap gives, and keep nothing sorted.
    pub(super) fn reach(&self, start: usize) -> Vec<f64> {
        let mut dist = vec![f64::INFINITY; self.nodes.len()];
        // Who waits, and who waits behind them in the same row.
        let mut waiting: Vec<(u32, u32)> = Vec::with_capacity(2 * self.nodes.len());
        let mut rows = vec![NOBODY];
        dist[start] = 0.0;
        waiting.push((start as u32, NOBODY));
        rows[0] = 0;
        let mut opened = 0;
        let mut row = 0;
        while row < rows.len() {
            let Some(&(node, behind)) = waiting.get(rows[row] as usize) else {
                row += 1;
                continue;
            };
            rows[row] = behind;
            opened += 1;
            let node = node as usize;
            let here = dist[node];
            // Their way has become shorter since, and they were taken in that row.
            if ((here / ROW_M) as usize) < row {
                continue;
            }
            for edge in &self.adjacency[node] {
                let next = here + edge.cost;
                if next < dist[edge.to] && !self.cuts_through(start, node, edge.to) {
                    dist[edge.to] = next;
                    let at = (next / ROW_M) as usize;
                    if at >= rows.len() {
                        rows.resize(at + 1, NOBODY);
                    }
                    waiting.push((edge.to as u32, rows[at]));
                    rows[at] = waiting.len() as u32 - 1;
                }
            }
        }
        work::count(|work| {
            work.routes += 1;
            work.nodes += opened;
        });
        dist
    }
}

#[cfg(test)]
mod tests {
    use super::super::HeapEntry;
    use super::*;
    use std::collections::BinaryHeap;

    /// The plain way to reckon it, a heap of all that wait.
    fn by_heap(nav: &NavData, start: usize) -> Vec<f64> {
        let mut dist = vec![f64::INFINITY; nav.nodes.len()];
        let mut heap = BinaryHeap::new();
        dist[start] = 0.0;
        heap.push(HeapEntry {
            cost: 0.0,
            node: start,
        });
        while let Some(HeapEntry { cost, node }) = heap.pop() {
            if cost > dist[node] {
                continue;
            }
            for edge in &nav.adjacency[node] {
                let next = cost + edge.cost;
                if next < dist[edge.to] && !nav.cuts_through(start, node, edge.to) {
                    dist[edge.to] = next;
                    heap.push(HeapEntry {
                        cost: next,
                        node: edge.to,
                    });
                }
            }
        }
        dist
    }

    #[test]
    fn the_rows_give_every_bit_that_a_heap_gives() {
        for nav in [NavData::level(), NavData::terraced().unwrap()] {
            let nav = nav.with_rooms(crate::rooms::ROOMS_JSON).unwrap();
            let nodes = nav.nodes.len();
            // Some from all over the streets, and the last from the rooms over them.
            for start in (0..nodes)
                .step_by(nodes / 9)
                .chain([nav.forecourt(), nodes - 1])
            {
                let [rows, heap] = [nav.reach(start), by_heap(&nav, start)]
                    .map(|dist| dist.into_iter().map(f64::to_bits).collect::<Vec<_>>());
                assert!(rows == heap, "from {start}");
            }
        }
    }
}
