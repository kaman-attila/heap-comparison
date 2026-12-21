use crate::{PriorityQueue, Stats};
use std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use std::ptr;

struct FibonacciNode {
    parent: *mut FibonacciNode,
    child: *mut FibonacciNode,
    left: *mut FibonacciNode,
    right: *mut FibonacciNode,
    handle_slot: *mut *mut FibonacciNode,
    key: i64,
    degree: usize,
    mark: bool,
}

struct FibonacciHandle(*mut *mut FibonacciNode);

struct FibonacciHeap {
    root: *mut FibonacciNode,
    size: usize,
    stats: Stats,
}

impl PriorityQueue for FibonacciHeap {
    type Handle = FibonacciHandle;

    fn new() -> Self {
        FibonacciHeap {
            root: ptr::null_mut(),
            size: 0,
            stats: Stats {
                comparisons: 0,
                links: 0,
                cuts: 0,
            },
        }
    }

    fn insert(&mut self, key: i64) -> Self::Handle {
        todo!()
    }

    fn find_min(&self) -> Option<i64> {
        if self.root.is_null() {
            return None;
        }

        unsafe { Some((*self.root).key) }
    }

    fn merge(&mut self, other: Self) {}

    fn extract_min(&mut self) -> Option<i64> {
        todo!()
    }

    fn decrease_key(&mut self, handle: &Self::Handle, new_key: i64) {}

    fn delete(&mut self, handle: Self::Handle) {}

    fn len(&self) -> usize {
        self.size
    }

    fn stats(&self) -> Stats {
        self.stats
    }

    fn reset_stats(&mut self) {
        self.stats = Stats {
            comparisons: 0,
            links: 0,
            cuts: 0,
        }
    }
}
