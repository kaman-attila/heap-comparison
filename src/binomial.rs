use crate::{PriorityQueue, Stats};

struct BinomialNode {
    parent: *mut BinomialNode,
    child: *mut BinomialNode,
    sibling: *mut BinomialNode,
    key: i64,
    degree: usize,
}

struct BinomialHeap {
    head: *mut BinomialNode,
}

impl PriorityQueue for BinomialHeap {
    fn new() -> Self {
        BinomialHeap { head: std::ptr::null_mut() }
    }
}