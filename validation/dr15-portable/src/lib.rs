//! Compile and test the actual platform-independent DR XV sources on Linux.
//! The native Windows job compiles their real crate and host integrations.
#![allow(dead_code)]
#[path = "../../../crates/victory-loader/src/semantic_detour.rs"]
mod semantic_detour;
#[path = "../../../crates/victory-loader/src/root_sizes.rs"]
mod root_sizes;
#[path = "../../../crates/victory-gpu/src/rootsize.rs"]
mod rootsize;
mod frame {
    // The portable tests exercise explicit frame transitions directly.
    pub(crate) fn current() -> u64 { 0 }
}

#[path = "../../../crates/victory-loader/src/semantic_events.rs"]
mod semantic_events;

#[path = "../../../crates/victory-gpu/src/semantic_memory.rs"]
mod semantic_memory;

#[path = "../../../crates/victory-gpu/src/semantic_observer.rs"]
mod semantic_observer;

#[path = "../../../crates/victory-loader/src/heap_events.rs"]
mod heap_events;

#[path = "../../../crates/victory-gpu/src/semantic_ranges.rs"]
mod semantic_ranges;

#[path = "../../../crates/victory-gpu/src/semantic_heap.rs"]
mod semantic_heap;

#[path = "../../../crates/victory-gpu/src/semantic_pager.rs"]
mod semantic_pager;

#[path = "../../../crates/victory-gpu/src/semantic_pieces.rs"]
mod semantic_pieces;

#[path = "../../../crates/victory-loader/src/semantic_pager.rs"]
mod pager_hooks;
