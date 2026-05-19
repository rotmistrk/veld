//! Tests for StatusPicker filtering, key dispatch, and navigation.

#[cfg(test)]
mod tests {
    use veld_core::event::{Event, HandleResult, KeyCode, KeyEvent, KeyMod, ViewOptions};
    use veld_core::leaf::LeafContent;

    use crate::picker_entry::PickerEntry;
    use crate::status_item_content::StatusItemContent;
    use crate::status_picker::StatusPicker;

    fn key(ch: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(ch), KeyMod::new(false, false, false))
    }

    fn ctrl(ch: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(ch), KeyMod::new(true, false, false))
    }

    fn special(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyMod::new(false, false, false))
    }

    fn make_picker() -> StatusPicker {
        StatusPicker::new(&[ctrl('x')], "C-x")
            .bind('2', 10, "split")
            .bind('3', 11, "vsplit")
            .bind('o', 12, "other")
            .entry("compile", 20)
            .entry("test", 21)
    }

    #[test]
    fn activation_key_activates() {
        let mut picker = make_picker();
        let result = picker.handle_event(&Event::Key(ctrl('x')));
        assert_eq!(result, HandleResult::Consumed);
        assert!(picker.options().modal());
    }

    #[test]
    fn unrelated_key_ignored() {
        let mut picker = make_picker();
        let result = picker.handle_event(&Event::Key(key('a')));
        assert_eq!(result, HandleResult::Ignored);
        assert!(!picker.options().modal());
    }

    #[test]
    fn hotkey_fires_command() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(key('2')));
        let pending = picker.take_pending();
        assert!(pending.is_some());
        assert_eq!(pending.map(|p| p.command()), Some(10));
        assert!(!picker.options().modal());
    }

    #[test]
    fn escape_cancels() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        let result = picker.handle_event(&Event::Key(special(KeyCode::Esc)));
        assert_eq!(result, HandleResult::Consumed);
        assert!(!picker.options().modal());
    }

    #[test]
    fn filter_narrows_entries() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(key('s')));
        picker.handle_event(&Event::Key(key('p')));
        let indices = picker.filtered_indices();
        assert_eq!(indices.len(), 2);
    }

    #[test]
    fn filter_then_hotkey_still_works() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(key('s')));
        picker.handle_event(&Event::Key(key('3')));
        let pending = picker.take_pending();
        assert_eq!(pending.map(|p| p.command()), Some(11));
    }

    #[test]
    fn arrow_navigation_wraps() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        for _ in 0..5 {
            picker.handle_event(&Event::Key(special(KeyCode::Right)));
        }
        picker.handle_event(&Event::Key(special(KeyCode::Enter)));
        let pending = picker.take_pending();
        assert_eq!(pending.map(|p| p.command()), Some(10));
    }

    #[test]
    fn backspace_removes_filter_char() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(key('c')));
        assert_eq!(picker.filtered_indices().len(), 1);
        picker.handle_event(&Event::Key(special(KeyCode::Backspace)));
        assert_eq!(picker.filtered_indices().len(), 5);
    }

    #[test]
    fn nested_descend_and_ascend() {
        let children = vec![
            PickerEntry::new("open-other", 30).with_key('f'),
            PickerEntry::new("buf-other", 31).with_key('b'),
        ];
        let mut picker = StatusPicker::new(&[ctrl('x')], "C-x")
            .bind('2', 10, "split")
            .nest('4', "more", children);

        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(key('4')));
        assert_eq!(picker.filtered_indices().len(), 2);

        picker.handle_event(&Event::Key(key('f')));
        let pending = picker.take_pending();
        assert_eq!(pending.map(|p| p.command()), Some(30));
    }

    #[test]
    fn nested_ascend_with_backspace() {
        let children = vec![PickerEntry::new("open-other", 30).with_key('f')];
        let mut picker = StatusPicker::new(&[ctrl('x')], "C-x")
            .bind('2', 10, "split")
            .nest('4', "more", children);

        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(key('4')));
        assert_eq!(picker.filtered_indices().len(), 1);

        picker.handle_event(&Event::Key(special(KeyCode::Backspace)));
        assert_eq!(picker.filtered_indices().len(), 2);
    }

    #[test]
    fn enter_selects_cursor_position() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(special(KeyCode::Right)));
        picker.handle_event(&Event::Key(special(KeyCode::Enter)));
        let pending = picker.take_pending();
        assert_eq!(pending.map(|p| p.command()), Some(11));
    }
}
