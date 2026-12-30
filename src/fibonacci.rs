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

impl FibonacciHeap {
    fn decrease_key_unchecked(&mut self, handle: &FibonacciHandle, new_key: i64) {
        unsafe {
            let current = *handle.0;
            let current_key = (*current).key;

            assert!(
                new_key <= current_key,
                "New key: ({new_key}) must be <= current key: ({current_key})"
            );

            (*current).key = new_key;

            let parent = (*current).parent;
            if !parent.is_null() && (*current).key < (*parent).key {
                self.stats.comparisons += 1;
                if (*current).key < (*parent).key {
                    self.cut(current, parent);
                    self.cascading_cut(parent);
                }
            }

            if (*current).key < (*self.root).key {
                self.root = current;
            }
        }
    }

    fn cascading_cut(&mut self, mut node: *mut FibonacciNode) {
        unsafe {
            let mut parent = (*node).parent;
            while !parent.is_null() {
                if !(*node).mark {
                    (*node).mark = true;
                    break;
                }

                self.cut(node, parent);
                node = parent;
                parent = (*node).parent;
            }
        }
    }

    fn cut(&mut self, node: *mut FibonacciNode, parent: *mut FibonacciNode) {
        unsafe {
            if (*node).right == node {
                (*parent).child = ptr::null_mut();
            } else {
                let left = (*node).left;
                let right = (*node).right;
                (*left).right = right;
                (*right).left = left;

                if (*parent).child == node {
                    (*parent).child = right;
                }
            }

            (*parent).degree -= 1;

            self.splice(node);

            (*node).parent = ptr::null_mut();
            (*node).mark = false;

            self.stats.cuts += 1;
        }
    }

    fn splice(&mut self, node: *mut FibonacciNode) {
        unsafe {
            let root = (*self).root;
            (*node).left = (*root).left;
            (*node).right = root;
            (*root).left = node;
            (*(*root).left).right = node;
        }
    }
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
        assert!(key != i64::MIN, "i64::MIN is not a valid key");

        let layout = Layout::new::<FibonacciNode>();

        let node = unsafe { alloc(layout) as *mut FibonacciNode };
        if node.is_null() {
            handle_alloc_error(layout);
        }

        let slot_layout = Layout::new::<*mut FibonacciNode>();
        let slot = unsafe { alloc(slot_layout) as *mut *mut FibonacciNode };
        if slot.is_null() {
            handle_alloc_error(slot_layout);
        }

        unsafe {
            ptr::write(slot, node);
            ptr::write(
                node,
                FibonacciNode {
                    parent: ptr::null_mut(),
                    child: ptr::null_mut(),
                    left: ptr::null_mut(),
                    right: ptr::null_mut(),
                    handle_slot: slot,
                    key,
                    degree: 0,
                    mark: false,
                },
            );

            if self.root.is_null() {
                (*node).left = node;
                (*node).right = node;
                self.root = node;
            } else {
                let left = (*self.root).left;
                (*node).left = left;
                (*node).right = self.root;
                (*left).right = node;
                (*self.root).left = node;
            }

            if key < (*self.root).key {
                self.root = node;
            }
        }

        self.size += 1;

        FibonacciHandle(slot)
    }

    fn find_min(&self) -> Option<i64> {
        if self.root.is_null() {
            return None;
        }

        unsafe { Some((*self.root).key) }
    }

    fn merge(&mut self, other: Self) {
        if other.is_empty() {
            return;
        }

        if self.is_empty() {
            self.root = other.root;
            self.size = other.size;

            return;
        }

        unsafe {
            let self_left = (*self.root).left;
            let other_left = (*other.root).left;

            (*self_left).right = other.root;
            (*other.root).left = self_left;

            (*other_left).right = self.root;
            (*self.root).left = other_left;

            if (*other.root).key < (*self.root).key {
                self.root = other.root;
            }
        }

        self.size += other.size;
    }

    fn extract_min(&mut self) -> Option<i64> {
        todo!()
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

impl Drop for FibonacciHeap {
    fn drop(&mut self) {
        if self.root.is_null() {
            return;
        }

        let node_layout = Layout::new::<FibonacciNode>();
        let slot_layout = Layout::new::<*mut FibonacciNode>();
        let mut stack = vec![self.root];

        unsafe {
            while let Some(start_node) = stack.pop() {
                let mut current = start_node;

                loop {
                    let next = (*current).right;
                    let child = (*current).child;
                    if !child.is_null() {
                        stack.push(child);
                    }

                    dealloc((*current).handle_slot as *mut u8, slot_layout);
                    dealloc(current as *mut u8, node_layout);

                    current = next;
                    if current == start_node {
                        return;
                    }
                }
            }
        }
    }
}
