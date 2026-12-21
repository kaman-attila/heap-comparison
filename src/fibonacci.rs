use crate::{PriorityQueue, Stats};
use std::alloc::{Layout, alloc, handle_alloc_error, dealloc};
use std::ptr;

struct FibonacciNode {
    parent: *mut FibonacciNode,
    child: *mut FibonacciNode,
    sibling: *mut FibonacciNode,
    handle_slot: *mut *mut FibonacciNode,
    key: i64,
    degree: usize,
}

struct FibonacciHandle(*mut *mut FibonacciNode);

struct FibonacciHeap {
    head: *mut FibonacciNode,
    min: *mut FibonacciNode,
    stats: Stats,
}

impl PriorityQueue for FibonacciHeap {
    type Handle = FibonacciHandle;

    
}
