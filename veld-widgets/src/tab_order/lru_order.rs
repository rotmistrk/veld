//! LruOrder — activated tab moves to front. For editor tabs.

use super::traits::TabOrder;

/// LRU order — activated tab moves to front.
pub struct LruOrder;

impl TabOrder for LruOrder {
    fn on_activate(&mut self, order: &mut Vec<usize>, activated_idx: usize) {
        if let Some(pos) = order.iter().position(|&i| i == activated_idx) {
            let val = order.remove(pos);
            order.insert(0, val);
        }
    }
    fn insert_position(&self, _order: &[usize]) -> usize {
        0
    }
}
