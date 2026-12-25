//! What the simulation has done on this thread, counted and not timed, for it has no clock.
//! A count is the same in every run and on a busy machine, so a poll that does too much can be
//! found, and what it did can be named (`cathedral-headless --trace-work`).

use std::cell::Cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Work {
    /// Copies of the whole [`World`](crate::World), with everybody in it.
    pub world_copies: u64,
    /// Searches of the quarter-metre surface for a way round a corner, how many of them found
    /// none, and the cells that they opened.
    pub walks: u64,
    pub walks_lost: u64,
    pub cells: u64,
    /// Searches of the street graph, and the nodes that they opened.
    pub routes: u64,
    pub nodes: u64,
    /// People looked at to see who stands under a roof when somebody wants to be out of the rain.
    pub heads: u64,
}

const NONE: Work = Work {
    world_copies: 0,
    walks: 0,
    walks_lost: 0,
    cells: 0,
    routes: 0,
    nodes: 0,
    heads: 0,
};

thread_local! {
    static DONE: Cell<Work> = const { Cell::new(NONE) };
}

impl Work {
    /// Everything done on this thread so far.
    pub fn done() -> Self {
        DONE.get()
    }

    /// What has been done since `before`.
    pub fn since(before: Self) -> Self {
        let now = Self::done();
        Self {
            world_copies: now.world_copies - before.world_copies,
            walks: now.walks - before.walks,
            walks_lost: now.walks_lost - before.walks_lost,
            cells: now.cells - before.cells,
            routes: now.routes - before.routes,
            nodes: now.nodes - before.nodes,
            heads: now.heads - before.heads,
        }
    }
}

pub(crate) fn count(add: impl FnOnce(&mut Work)) {
    let mut work = DONE.get();
    add(&mut work);
    DONE.set(work);
}

/// Lies in the world, so that whoever copies the world is counted.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct CountsCopies;

impl Clone for CountsCopies {
    fn clone(&self) -> Self {
        count(|work| work.world_copies += 1);
        Self
    }
}
