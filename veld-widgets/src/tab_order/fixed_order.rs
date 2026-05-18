//! FixedOrder — tabs stay in insertion order. For panels.

use super::traits::TabOrder;

/// Fixed order — tabs stay in insertion order.
pub struct FixedOrder;

impl TabOrder for FixedOrder {
    fn on_activate(&mut self, _order: &mut Vec<usize>, _activated_idx: usize) {}
    fn insert_position(&self, order: &[usize]) -> usize {
        order.len()
    }
}
