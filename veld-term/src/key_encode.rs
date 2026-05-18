//! Translate veld KeyEvents into terminal escape sequences.

use veld_core::event::{KeyCode, KeyEvent, KeyMod};

/// Convert a KeyEvent to bytes to send to the PTY.
/// Returns None for keys that have no terminal representation.
pub fn key_to_bytes(key: &KeyEvent) -> Option<Vec<u8>> {
    let mods = key.modifiers();
    let ctrl = mods.ctrl();
    let alt = mods.alt();

    let bytes = match key.code() {
        KeyCode::Char(c) => {
            if ctrl {
                let b = ctrl_char(c)?;
                if alt {
                    vec![0x1b, b]
                } else {
                    vec![b]
                }
            } else if alt {
                let mut v = vec![0x1b];
                let mut buf = [0u8; 4];
                v.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                v
            } else {
                let mut buf = [0u8; 4];
                c.encode_utf8(&mut buf).as_bytes().to_vec()
            }
        }
        KeyCode::Enter => vec![b'\r'],
        KeyCode::Backspace => vec![0x7f],
        KeyCode::Tab => vec![b'\t'],
        KeyCode::BackTab => vec![0x1b, b'[', b'Z'],
        KeyCode::Esc => vec![0x1b],
        KeyCode::Up => csi_arrow(b'A', &mods),
        KeyCode::Down => csi_arrow(b'B', &mods),
        KeyCode::Right => csi_arrow(b'C', &mods),
        KeyCode::Left => csi_arrow(b'D', &mods),
        KeyCode::Home => b"\x1b[H".to_vec(),
        KeyCode::End => b"\x1b[F".to_vec(),
        KeyCode::PageUp => b"\x1b[5~".to_vec(),
        KeyCode::PageDown => b"\x1b[6~".to_vec(),
        KeyCode::Insert => b"\x1b[2~".to_vec(),
        KeyCode::Delete => b"\x1b[3~".to_vec(),
        KeyCode::F(n) => f_key(n),
    };
    Some(bytes)
}

fn ctrl_char(c: char) -> Option<u8> {
    match c {
        'a'..='z' => Some(c as u8 - b'a' + 1),
        '@' => Some(0),
        '[' => Some(0x1b),
        '\\' => Some(0x1c),
        ']' => Some(0x1d),
        '^' => Some(0x1e),
        '_' => Some(0x1f),
        _ => None,
    }
}

fn csi_arrow(ch: u8, mods: &KeyMod) -> Vec<u8> {
    let modifier = modifier_param(mods);
    if modifier > 1 {
        format!("\x1b[1;{modifier}{}", ch as char).into_bytes()
    } else {
        vec![0x1b, b'[', ch]
    }
}

fn modifier_param(mods: &KeyMod) -> u8 {
    let mut m = 1u8;
    if mods.shift() {
        m += 1;
    }
    if mods.alt() {
        m += 2;
    }
    if mods.ctrl() {
        m += 4;
    }
    m
}

fn f_key(n: u8) -> Vec<u8> {
    let code = match n {
        1 => "11",
        2 => "12",
        3 => "13",
        4 => "14",
        5 => "15",
        6 => "17",
        7 => "18",
        8 => "19",
        9 => "20",
        10 => "21",
        11 => "23",
        12 => "24",
        _ => return Vec::new(),
    };
    format!("\x1b[{code}~").into_bytes()
}
