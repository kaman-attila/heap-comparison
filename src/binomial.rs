use crate::{PriorityQueue, Stats};
use std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use std::ptr;

struct BinomialNode {
    parent: *mut BinomialNode,
    child: *mut BinomialNode,
    sibling: *mut BinomialNode,
    handle_slot: *mut *mut BinomialNode,
    key: i64,
    degree: usize,
}

struct BinomialHandle(*mut *mut BinomialNode);

struct BinomialHeap {
    head: *mut BinomialNode,
    min: *mut BinomialNode,
    stats: Stats,
}

impl BinomialHeap {
    fn decrease_key_unchecked(&mut self, handle: &BinomialHandle, new_key: i64) {
        unsafe {
            let mut current = *handle.0;
            let current_key = (*current).key;

            assert!(
                new_key <= current_key,
                "New key: ({new_key}) must be <= current key: ({current_key})"
            );

            (*current).key = new_key;

            let mut parent = (*current).parent;
            while !parent.is_null() {
                self.stats.comparisons += 1;
                if (*current).key < (*parent).key {
                    let temp_key = (*current).key;
                    (*current).key = (*parent).key;
                    (*parent).key = temp_key;

                    let temp_handle_slot = (*current).handle_slot;
                    (*current).handle_slot = (*parent).handle_slot;
                    (*parent).handle_slot = temp_handle_slot;

                    *(*current).handle_slot = current;
                    *(*parent).handle_slot = parent;

                    current = parent;
                    parent = (*current).parent;
                } else {
                    break;
                }
            }

            if current != self.min {
                self.stats.comparisons += 1;
                if (*current).key < (*self.min).key {
                    self.min = current;
                }
            }
        }
    }
}

impl PriorityQueue for BinomialHeap {
    type Handle = BinomialHandle;

    fn new() -> Self {
        BinomialHeap {
            head: ptr::null_mut(),
            min: ptr::null_mut(),
            stats: Stats {
                comparisons: 0,
                links: 0,
                cuts: 0,
            },
        }
    }

    fn insert(&mut self, key: i64) -> Self::Handle {
        assert!(key != i64::MIN, "i64::MIN is not a valid key");

        let layout = Layout::new::<BinomialNode>();

        let node = unsafe { alloc(layout) as *mut BinomialNode };
        if node.is_null() {
            handle_alloc_error(layout);
        }

        let slot_layout = Layout::new::<*mut BinomialNode>();
        let slot = unsafe { alloc(slot_layout) as *mut *mut BinomialNode };
        if slot.is_null() {
            handle_alloc_error(slot_layout);
        }

        unsafe {
            ptr::write(slot, node);
            ptr::write(
                node,
                BinomialNode {
                    parent: ptr::null_mut(),
                    child: ptr::null_mut(),
                    sibling: ptr::null_mut(),
                    handle_slot: slot,
                    key,
                    degree: 0,
                },
            );
        }

        let temp_heap = BinomialHeap {
            head: node,
            min: node,
            stats: Stats {
                comparisons: 0,
                links: 0,
                cuts: 0,
            },
        };
        self.merge(temp_heap);

        BinomialHandle(slot)
    }

    fn find_min(&self) -> Option<i64> {
        if self.min.is_null() {
            return None;
        }

        unsafe { Some((*self.min).key) }
    }

    fn merge(&mut self, other: Self) {}

    fn extract_min(&mut self) -> Option<i64> {
        if self.min.is_null() {
            return None;
        }

        let min_node = self.min;
        let mut min_prev: *mut BinomialNode = ptr::null_mut();

        let mut current = self.head;

        unsafe {
            while !current.is_null() && current != min_node {
                min_prev = current;
                current = (*current).sibling;
            }

            if min_prev.is_null() {
                self.head = (*min_node).sibling;
            } else {
                (*min_prev).sibling = (*min_node).sibling;
            }

            let min_key = (*min_node).key;

            dealloc(
                (*min_node).handle_slot as *mut u8,
                Layout::new::<*mut BinomialNode>(),
            );
            dealloc(min_node as *mut u8, Layout::new::<BinomialNode>());

            self.min = ptr::null_mut();
            let mut root = self.head;
            while !root.is_null() {
                self.stats.comparisons += 1;
                if self.min.is_null() || (*root).key < (*self.min).key {
                    self.min = root;
                }
                root = (*root).sibling;
            }

            Some(min_key)
        }
    }

    fn decrease_key(&mut self, handle: &Self::Handle, new_key: i64) {
        assert!(new_key != i64::MIN, "i64::MIN is not a valid key");

        self.decrease_key_unchecked(handle, new_key);
    }

    fn delete(&mut self, handle: Self::Handle) {
        self.decrease_key_unchecked(&handle, i64::MIN);

        self.extract_min();
    }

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
