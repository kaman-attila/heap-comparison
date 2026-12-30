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

    fn merge_root_lists(
        &mut self,
        mut a: *mut BinomialNode,
        mut b: *mut BinomialNode,
    ) -> (*mut BinomialNode, *mut BinomialNode) {
        let mut head: *mut BinomialNode = ptr::null_mut();
        let mut tail: *mut BinomialNode = ptr::null_mut();

        unsafe {
            while !a.is_null() && !b.is_null() {
                self.stats.comparisons += 1;
                let chosen = if (*a).degree <= (*b).degree {
                    &mut a
                } else {
                    &mut b
                };
                let next = *chosen;
                *chosen = (**chosen).sibling;

                if tail.is_null() {
                    head = next;
                } else {
                    (*tail).sibling = next;
                }
                tail = next;
            }
            let splice_point = if !a.is_null() { a } else { b };
            (*tail).sibling = splice_point;

            (head, splice_point)
        }
    }

    fn link_trees(&mut self, a: *mut BinomialNode, b: *mut BinomialNode) -> *mut BinomialNode {
        unsafe {
            self.stats.comparisons += 1;
            let mut bigger = a;
            let mut smaller = b;
            if (*a).key <= (*b).key {
                bigger = b;
                smaller = a;
            }

            (*bigger).parent = smaller;
            (*bigger).sibling = (*smaller).child;

            (*smaller).child = bigger;
            (*smaller).degree += 1;
            (*smaller).parent = ptr::null_mut();
            (*smaller).sibling = ptr::null_mut();

            self.stats.links += 1;

            if bigger == self.min {
                self.min = bigger;
            }

            smaller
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

    fn merge(&mut self, mut other: Self) {
        if other.head.is_null() {
            return;
        }

        if self.head.is_null() {
            self.head = other.head;
            self.min = other.min;
            other.head = ptr::null_mut();
            other.min = ptr::null_mut();
            return;
        }

        unsafe {
            self.stats.comparisons += 1;
            if (*other.min).key < (*self.min).key {
                self.min = other.min;
            }

            let (merged_head, splice_point) = self.merge_root_lists(self.head, other.head);
            self.head = merged_head;
            other.head = ptr::null_mut();
            other.min = ptr::null_mut();

            let mut previous: *mut BinomialNode = ptr::null_mut();
            let mut current = self.head;
            let mut next = (*current).sibling;
            let mut in_tail = false;

            while !next.is_null() {
                if next == splice_point {
                    in_tail = true;
                }

                self.stats.comparisons += 1;
                if (*current).degree != (*next).degree {
                    if in_tail {
                        break;
                    }

                    previous = current;
                    current = next;
                } else {
                    let next_of_next = (*next).sibling;
                    let mut are_there_three = false;

                    if !in_tail && !next_of_next.is_null() {
                        self.stats.comparisons += 1;
                        if (*next_of_next).degree == (*current).degree {
                            are_there_three = true;
                        }
                    }

                    if are_there_three {
                        previous = current;
                        current = next;
                    } else {
                        let merged = self.link_trees(current, next);
                        (*merged).sibling = next_of_next;

                        if previous.is_null() {
                            self.head = merged;
                        } else {
                            (*previous).sibling = merged;
                        }
                        current = merged;
                    }
                }

                next = (*current).sibling;
            }
        }
    }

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
            let mut child = (*min_node).child;

            dealloc(
                (*min_node).handle_slot as *mut u8,
                Layout::new::<*mut BinomialNode>(),
            );
            dealloc(min_node as *mut u8, Layout::new::<BinomialNode>());

            self.min = ptr::null_mut();
            let mut root = self.head;
            while !root.is_null() {
                self.stats.comparisons += 1;
                if (*root).key < (*self.min).key {
                    self.min = root;
                }
                root = (*root).sibling;
            }

            let mut rev_head: *mut BinomialNode = ptr::null_mut();
            let mut last_child: *mut BinomialNode = ptr::null_mut();

            while !child.is_null() {
                let next_child = (*child).sibling;
                (*child).sibling = rev_head;
                (*child).parent = ptr::null_mut();
                rev_head = child;

                if last_child.is_null() {
                    last_child = child;
                } else {
                    self.stats.comparisons += 1;
                    if (*child).key < (*last_child).key {
                        last_child = child;
                    }
                }

                child = next_child;
            }

            if !rev_head.is_null() {
                let child_heap = BinomialHeap {
                    head: rev_head,
                    min: last_child,
                    stats: Stats::default(),
                };
                self.merge(child_heap);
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

impl Drop for BinomialHeap {
    fn drop(&mut self) {
        if self.head.is_null() {
            return;
        }

        let node_layout = Layout::new::<BinomialNode>();
        let slot_layout = Layout::new::<*mut BinomialNode>();
        let mut stack = vec![self.head];

        unsafe {
            while let Some(node) = stack.pop() {
                if !(*node).sibling.is_null() {
                    stack.push((*node).sibling);
                }
                if !(*node).child.is_null() {
                    stack.push((*node).child);
                }

                dealloc((*node).handle_slot as *mut u8, slot_layout);
                dealloc(node as *mut u8, node_layout);
            }
        }
    }
}
