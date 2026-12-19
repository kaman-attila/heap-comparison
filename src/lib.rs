pub mod binomial;
pub mod fibonacci;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    pub comparisons: u64,
    pub links: u64,
    pub cuts: u64,
}

pub trait PriorityQueue {
    fn new() -> Self;
    fn insert(&mut self, key: i64);
    fn find_min(&self) -> Option<i64>;
    fn merge(&mut self, other: Self);
    fn extract_min(&mut self) -> Option<i64>;
    fn decrease_key(&mut self, old_key: i64, new_key: i64);
    fn delete(&mut self, key: i64);
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn stats(&self) -> Stats;
    fn reset_stats(&mut self);
}
