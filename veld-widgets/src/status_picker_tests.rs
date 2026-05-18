//! Tests for StatusPicker filtering, key dispatch, and navigation.

#[cfg(test)]
mod tests {
    use veld_core::event::{Event, KeyCode, KeyEvent, KeyMod};

    use crate::picker_entry::PickerEntry;
    use crate::status_action::StatusAction;
    use crate::status_item::StatusItem;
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
        let action = picker.handle_event(&Event::Key(ctrl('x')));
        assert!(matches!(action, StatusAction::Activate));
        assert!(picker.is_exclusive());
    }

    #[test]
    fn unrelated_key_ignored() {
        let mut picker = make_picker();
        let action = picker.handle_event(&Event::Key(key('a')));
        assert!(matches!(action, StatusAction::Ignored));
        assert!(!picker.is_exclusive());
    }

    #[test]
    fn hotkey_fires_command() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x'))); // activate
        let action = picker.handle_event(&Event::Key(key('2')));
        match action {
            StatusAction::Emit(cmd, _) => assert_eq!(cmd, 10),
            _ => panic!("expected Emit, got other"),
        }
        assert!(!picker.is_exclusive());
    }

    #[test]
    fn escape_cancels() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        let action = picker.handle_event(&Event::Key(special(KeyCode::Esc)));
        assert!(matches!(action, StatusAction::Deactivate));
        assert!(!picker.is_exclusive());
    }

    #[test]
    fn filter_narrows_entries() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        // Type 'sp' — should filter to "split" and "vsplit"
        picker.handle_event(&Event::Key(key('s')));
        picker.handle_event(&Event::Key(key('p')));
        let indices = picker.filtered_indices();
        assert_eq!(indices.len(), 2); // "split" and "vsplit"
    }

    #[test]
    fn filter_then_hotkey_still_works() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(key('s'))); // filter to "split", "vsplit"
                                                    // Hotkey '3' for vsplit should still work (it's in filtered set)
        let action = picker.handle_event(&Event::Key(key('3')));
        match action {
            StatusAction::Emit(cmd, _) => assert_eq!(cmd, 11),
            _ => panic!("expected Emit for vsplit"),
        }
    }

    #[test]
    fn arrow_navigation_wraps() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        // 5 entries total, cursor starts at 0
        picker.handle_event(&Event::Key(special(KeyCode::Right))); // cursor=1
        picker.handle_event(&Event::Key(special(KeyCode::Right))); // cursor=2
        picker.handle_event(&Event::Key(special(KeyCode::Right))); // cursor=3
        picker.handle_event(&Event::Key(special(KeyCode::Right))); // cursor=4
        picker.handle_event(&Event::Key(special(KeyCode::Right))); // cursor=0 (wrap)
                                                                   // Confirm should select first entry
        let action = picker.handle_event(&Event::Key(special(KeyCode::Enter)));
        match action {
            StatusAction::Emit(cmd, _) => assert_eq!(cmd, 10), // "split"
            _ => panic!("expected Emit"),
        }
    }

    #[test]
    fn backspace_removes_filter_char() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(key('c'))); // filter="c"
        assert_eq!(picker.filtered_indices().len(), 1); // "compile"
        picker.handle_event(&Event::Key(special(KeyCode::Backspace))); // filter=""
        assert_eq!(picker.filtered_indices().len(), 5); // all entries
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

        picker.handle_event(&Event::Key(ctrl('x'))); // activate
        picker.handle_event(&Event::Key(key('4'))); // descend into "more"
        assert_eq!(picker.filtered_indices().len(), 2); // children

        // Hotkey in nested level
        let action = picker.handle_event(&Event::Key(key('f')));
        match action {
            StatusAction::Emit(cmd, _) => assert_eq!(cmd, 30),
            _ => panic!("expected Emit for open-other"),
        }
    }

    #[test]
    fn nested_ascend_with_backspace() {
        let children = vec![PickerEntry::new("open-other", 30).with_key('f')];
        let mut picker = StatusPicker::new(&[ctrl('x')], "C-x")
            .bind('2', 10, "split")
            .nest('4', "more", children);

        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(key('4'))); // descend
        assert_eq!(picker.filtered_indices().len(), 1); // one child

        picker.handle_event(&Event::Key(special(KeyCode::Backspace))); // ascend
        assert_eq!(picker.filtered_indices().len(), 2); // back to root
    }

    #[test]
    fn enter_selects_cursor_position() {
        let mut picker = make_picker();
        picker.handle_event(&Event::Key(ctrl('x')));
        picker.handle_event(&Event::Key(special(KeyCode::Right))); // cursor=1 (vsplit)
        let action = picker.handle_event(&Event::Key(special(KeyCode::Enter)));
        match action {
            StatusAction::Emit(cmd, _) => assert_eq!(cmd, 11), // vsplit
            _ => panic!("expected Emit"),
        }
    }
}
