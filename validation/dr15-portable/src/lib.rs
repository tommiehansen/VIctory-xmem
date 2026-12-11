//! Platform-independent DR XV GPU ownership, range, pager and pieces tests.
//! Loader hook/ABI tests are separate; this fixture does not install or mock detours.
#![allow(dead_code)]
#[path = "../../../crates/victory-gpu/src/rootsize.rs"]
mod rootsize;
mod frame {
    // The portable tests exercise explicit frame transitions directly.
    pub(crate) fn current() -> u64 { 0 }
}

#[path = "../../../crates/victory-gpu/src/semantic_memory.rs"]
mod semantic_memory;

#[path = "../../../crates/victory-gpu/src/semantic_observer.rs"]
mod semantic_observer;

#[path = "../../../crates/victory-gpu/src/semantic_ranges.rs"]
mod semantic_ranges;

#[path = "../../../crates/victory-gpu/src/semantic_heap.rs"]
mod semantic_heap;

#[path = "../../../crates/victory-gpu/src/semantic_pager.rs"]
mod semantic_pager;

#[path = "../../../crates/victory-gpu/src/semantic_pieces.rs"]
mod semantic_pieces;
