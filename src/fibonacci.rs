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
    head: *mut FibonacciNode,
    size: usize,
    stats: Stats,
}

impl PriorityQueue for FibonacciHeap {
    type Handle = FibonacciHandle;

    fn new() -> Self {
        FibonacciHeap {
            head: std::ptr::null_mut(),
            size: 0,
            stats: Stats {
                comparisons: 0,
                links: 0,
                cuts: 0,
            },
        }
    }
}
