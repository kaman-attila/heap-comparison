use crate::{PriorityQueue, Stats};
use std::alloc::{alloc, handle_alloc_error, Layout};
use std::ptr;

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

    fn insert(&mut self, key: i64) {
        let layout = Layout::new::<BinomialNode>();

        let node = unsafe {alloc(layout) as *mut BinomialNode };
        if node.is_null() {
            handle_alloc_error(layout);
        }

        unsafe {
            ptr::write(node, BinomialNode {
                parent: ptr::null_mut(),
                child: ptr::null_mut(),
                sibling: ptr::null_mut(),
                key,
                degree: 0,
            });
        }

        let temp_heap = BinomialHeap { head: node };
        self.merge(temp_heap);
    }

    fn find_min(&self) -> Option<i64> {
        if self.head.is_null() {
            return None;
        }

        let mut current = self.head;
        let mut min_key = unsafe { (*current).key };

        unsafe {
            while !current.is_null() {
                if (*current).key < min_key {
                    min_key = (*current).key;
                }
                current = (*current).sibling;
            }
        }

        Some(min_key)
    }

    fn merge(&mut self, other: Self) {}

    fn extract_min(&mut self) -> Option<i64> {
        if self.head.is_null() {
            return None;
        }

        let mut min_node = self.head;
        let mut min_prev: *mut BinomialNode = ptr::null_mut();

        let mut previous: *mut BinomialNode = ptr::null_mut();
        let mut current = self.head;

        unsafe {
            while !current.is_null() {
                if (*current).key < (*min_node).key {
                    min_node = current;
                    min_prev = previous;
                }
                previous = current;
                current = (*current).sibling;
            }

            if min_prev.is_null() {
                self.head = (*min_node).sibling;
            } else {
                (*min_prev).sibling = (*min_node).sibling;
            }

            let min_key = (*min_node).key;
            
            Some(min_key)
        }
    }

    fn decrease_key(&mut self, old_key: i64, new_key: i64) {}
    fn delete(&mut self, key: i64) {}

    fn len(&self) -> usize {
        let mut length = 0;
        let mut current = self.head;

        unsafe {
            while !current.is_null() {
                length += 2usize.pow((*current).degree as u32);
                current = (*current).sibling;
            }
        }

        length
    }

    fn stats(&self) -> Stats {}
    fn reset_stats(&mut self) {}
}