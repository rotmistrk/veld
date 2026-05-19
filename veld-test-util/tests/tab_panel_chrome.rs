//! Integration tests for TabPanelChrome.

use std::sync::Arc;

use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};
use veld_core::geometry::Size;
use veld_core::group::GroupCore;
use veld_core::group_chrome::GroupChrome;
use veld_core::layout::{Orientation, StackLayout};
use veld_core::leaf::{Leaf, LeafContent};
use veld_core::style::{GlyphId, StyleId};
use veld_core::theme::BasicTheme;
use veld_core::view::View;
use veld_test_util::snapshot;
use veld_widgets::TabPanelChrome;

fn theme() -> Arc<BasicTheme> {
    Arc::new(BasicTheme::default())
}

fn ctrl_tab() -> Event {
    Event::Key(KeyEvent::new(KeyCode::Tab, KeyMod::new(true, false, false)))
}

fn ctrl_shift_tab() -> Event {
    Event::Key(KeyEvent::new(KeyCode::Tab, KeyMod::new(true, false, true)))
}

#[test]
fn tab_panel_chrome_starts_at_zero() {
    let chrome = TabPanelChrome::new();
    assert_eq!(chrome.active(), 0);
}

#[test]
fn tab_panel_chrome_ctrl_tab_advances() {
    let mut chrome = TabPanelChrome::new();
    chrome.tab_bar_mut().add_tab("File1", true);
    chrome.tab_bar_mut().add_tab("File2", true);
    chrome.tab_bar_mut().add_tab("File3", true);
    chrome.handle_event(&ctrl_tab());
    assert_eq!(chrome.active(), 1);
    chrome.handle_event(&ctrl_tab());
    assert_eq!(chrome.active(), 2);
}

#[test]
fn tab_panel_chrome_ctrl_shift_tab_goes_back() {
    let mut chrome = TabPanelChrome::new();
    chrome.tab_bar_mut().add_tab("A", true);
    chrome.tab_bar_mut().add_tab("B", true);
    chrome.tab_bar_mut().add_tab("C", true);
    chrome.set_active(2);
    chrome.handle_event(&ctrl_shift_tab());
    assert_eq!(chrome.active(), 1);
}
