//! GPUI keystroke → Windows virtual-key mapping for in-window hotkey recording (Linux).
//!
//! Profiles store bindings as Windows VK codes plus `MOD_*` flags on every platform. Windows
//! records hotkeys by polling the global key state; Linux has no portable equivalent, so
//! recording uses GPUI key-down events in the DSMaster window and this module maps GPUI's
//! (xkb-style, lowercase) key names to the VK codes the Windows recorder would produce.
//!
//! Limitations of GPUI's key names: keypad digits arrive as top-row digits (`Num1` records
//! as `1`; keypad operators are distinct), and shifted punctuation arrives as the shifted
//! symbol with Shift stripped, so it is mapped back to base key + Shift on a US layout.

use gpui::{Keystroke, Modifiers};

use crate::engine::profile::{MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN};

/// Converts GPUI modifier state into DSMaster `MOD_*` flags.
///
/// `platform` is the Super/Windows key on Linux and Windows; `function` has no VK
/// equivalent and is ignored.
pub fn modifier_flags(m: &Modifiers) -> u8 {
    let mut flags = 0u8;
    if m.control {
        flags |= MOD_CTRL;
    }
    if m.shift {
        flags |= MOD_SHIFT;
    }
    if m.alt {
        flags |= MOD_ALT;
    }
    if m.platform {
        flags |= MOD_WIN;
    }
    flags
}

/// Maps a GPUI key name to a Windows virtual-key code plus any modifier flags implied by the
/// name itself (US-layout shifted punctuation such as `"!"` → `1` + Shift).
///
/// Returns `None` for modifier keys, `escape` (handled as "cancel" by the caller), and keys
/// with no stable VK equivalent; recording simply keeps waiting for another key in that case.
pub fn key_name_to_vk(key: &str) -> Option<(u16, u8)> {
    let lower;
    let key = if key.bytes().any(|b| b.is_ascii_uppercase()) {
        lower = key.to_ascii_lowercase();
        lower.as_str()
    } else {
        key
    };

    // Single printable ASCII characters.
    let mut chars = key.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return char_to_vk(c);
    }

    // Function keys F1..F24.
    if let Some(n) = key.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()) {
        return (1..=24).contains(&n).then(|| (0x70 + n - 1, 0));
    }

    let vk = match key {
        "enter" | "return" => 0x0D,
        "tab" => 0x09,
        "space" => 0x20,
        "backspace" => 0x08,
        "delete" => 0x2E,
        "insert" => 0x2D,
        "home" => 0x24,
        "end" => 0x23,
        "pageup" => 0x21,
        "pagedown" => 0x22,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "print" | "sys_req" | "printscreen" => 0x2C,
        "pause" | "break" => 0x13,
        "scroll_lock" => 0x91,
        "num_lock" => 0x90,
        "caps_lock" | "capslock" => 0x14,
        "help" => 0x2F,
        "select" => 0x29,
        "execute" => 0x2B,
        // Keypad operators; KP_Begin (keypad 5 without NumLock) is VK_CLEAR.
        "add" => 0x6B,
        "subtract" => 0x6D,
        "multiply" => 0x6A,
        "divide" => 0x6F,
        "decimal" => 0x6E,
        "separator" => 0x6C,
        "equal" => 0xBB,
        "begin" | "clear" => 0x0C,
        // Media / browser / launcher keys (XF86 keysyms, lowercased).
        "xf86audioraisevolume" => 0xAF,
        "xf86audiolowervolume" => 0xAE,
        "xf86audiomute" => 0xAD,
        "xf86audionext" => 0xB0,
        "xf86audioprev" => 0xB1,
        "xf86audiostop" => 0xB2,
        "xf86audioplay" | "xf86audiopause" => 0xB3,
        "back" | "xf86back" => 0xA6,
        "forward" | "xf86forward" => 0xA7,
        "xf86reload" | "xf86refresh" => 0xA8,
        "xf86stop" => 0xA9,
        "xf86search" => 0xAA,
        "xf86favorites" => 0xAB,
        "xf86homepage" => 0xAC,
        "xf86mail" => 0xB4,
        "xf86audiomedia" | "xf86tools" => 0xB5,
        "xf86mycomputer" | "xf86explorer" | "xf86launch0" => 0xB6,
        "xf86calculator" | "xf86launch1" => 0xB7,
        // Modifiers, Escape (cancel), Menu/Apps (skipped by the Windows recorder too) and
        // anything else (dead keys, IME keys, ...) are not recordable.
        _ => return None,
    };
    Some((vk, 0))
}

/// US-layout punctuation keys: `(unshifted, shifted, VK)`.
const OEM_KEYS: [(char, char, u16); 11] = [
    (';', ':', 0xBA),
    ('=', '+', 0xBB),
    (',', '<', 0xBC),
    ('-', '_', 0xBD),
    ('.', '>', 0xBE),
    ('/', '?', 0xBF),
    ('`', '~', 0xC0),
    ('[', '{', 0xDB),
    ('\\', '|', 0xDC),
    (']', '}', 0xDD),
    ('\'', '"', 0xDE),
];
/// Shifted digit row on a US layout, from `0` to `9`.
const SHIFTED_DIGITS: &str = ")!@#$%^&*(";

/// Maps a single (lowercase) character key; GPUI strips Shift from shifted symbols, so it is
/// added back here.
fn char_to_vk(c: char) -> Option<(u16, u8)> {
    match c {
        'a'..='z' | '0'..='9' => return Some((c.to_ascii_uppercase() as u16, 0)),
        ' ' => return Some((0x20, 0)),
        _ => {}
    }
    if let Some(i) = SHIFTED_DIGITS.find(c) {
        return Some((u16::from(b'0') + i as u16, MOD_SHIFT));
    }
    for &(base, shifted, vk) in &OEM_KEYS {
        if c == base {
            return Some((vk, 0));
        }
        if c == shifted {
            return Some((vk, MOD_SHIFT));
        }
    }
    None
}

/// Maps a Linux evdev key code (`linux/input-event-codes.h`, as delivered by Wayland
/// `wl_keyboard::Key` or X11 `keycode - 8`) directly to a Windows virtual-key code.
///
/// This is layout-independent (physical key position, matching Windows scan codes and
/// DSMaster's Linux uinput `vk_to_evdev` injector), so non-US keyboard layouts (Turkish Q/F,
/// German QWERTZ, French AZERTY, Cyrillic, etc.) and keypad digits (`KEY_KP0`–`KEY_KP9`)
/// record and replay accurately. Returns `None` for modifiers, `KEY_ESC` (handled as cancel),
/// and unmapped keys.
pub fn evdev_to_vk(code: u32) -> Option<u16> {
    let vk = match code {
        // Digits 1..9, 0
        2..=10 => 0x31 + (code as u16 - 2),
        11 => 0x30,
        12 => 0xBD, // KEY_MINUS
        13 => 0xBB, // KEY_EQUAL
        14 => 0x08, // KEY_BACKSPACE
        15 => 0x09, // KEY_TAB
        // Top letter row (QWERTY physical positions)
        16 => 0x51, // Q
        17 => 0x57, // W
        18 => 0x45, // E
        19 => 0x52, // R
        20 => 0x54, // T
        21 => 0x59, // Y
        22 => 0x55, // U
        23 => 0x49, // I
        24 => 0x4F, // O
        25 => 0x50, // P
        26 => 0xDB, // KEY_LEFTBRACE
        27 => 0xDD, // KEY_RIGHTBRACE
        28 => 0x0D, // KEY_ENTER
        // Middle letter row
        30 => 0x41, // A
        31 => 0x53, // S
        32 => 0x44, // D
        33 => 0x46, // F
        34 => 0x47, // G
        35 => 0x48, // H
        36 => 0x4A, // J
        37 => 0x4B, // K
        38 => 0x4C, // L
        39 => 0xBA, // KEY_SEMICOLON
        40 => 0xDE, // KEY_APOSTROPHE
        41 => 0xC0, // KEY_GRAVE
        43 => 0xDC, // KEY_BACKSLASH
        // Bottom letter row
        44 => 0x5A, // Z
        45 => 0x58, // X
        46 => 0x43, // C
        47 => 0x56, // V
        48 => 0x42, // B
        49 => 0x4E, // N
        50 => 0x4D, // M
        51 => 0xBC, // KEY_COMMA
        52 => 0xBE, // KEY_DOT
        53 => 0xBF, // KEY_SLASH
        55 => 0x6A, // KEY_KPASTERISK
        57 => 0x20, // KEY_SPACE
        58 => 0x14, // KEY_CAPSLOCK
        59..=68 => 0x70 + (code as u16 - 59), // F1..F10
        69 => 0x90, // KEY_NUMLOCK
        70 => 0x91, // KEY_SCROLLLOCK
        // Keypad
        71 => 0x67, // KP7
        72 => 0x68, // KP8
        73 => 0x69, // KP9
        74 => 0x6D, // KPMINUS
        75 => 0x64, // KP4
        76 => 0x65, // KP5
        77 => 0x66, // KP6
        78 => 0x6B, // KPPLUS
        79 => 0x61, // KP1
        80 => 0x62, // KP2
        81 => 0x63, // KP3
        82 => 0x60, // KP0
        83 => 0x6E, // KPDOT
        86 => 0xE2, // KEY_102ND (ISO <>)
        87 => 0x7A, // F11
        88 => 0x7B, // F12
        92 => 0x1C, // KEY_HENKAN
        94 => 0x1D, // KEY_MUHENKAN
        96 => 0x0D, // KEY_KPENTER
        98 => 0x6F, // KEY_KPSLASH
        99 => 0x2C, // KEY_SYSRQ (Print Screen)
        102 => 0x24, // KEY_HOME
        103 => 0x26, // KEY_UP
        104 => 0x21, // KEY_PAGEUP
        105 => 0x25, // KEY_LEFT
        106 => 0x27, // KEY_RIGHT
        107 => 0x23, // KEY_END
        108 => 0x28, // KEY_DOWN
        109 => 0x22, // KEY_PAGEDOWN
        110 => 0x2D, // KEY_INSERT
        111 => 0x2E, // KEY_DELETE
        113 => 0xAD, // KEY_MUTE
        114 => 0xAE, // KEY_VOLUMEDOWN
        115 => 0xAF, // KEY_VOLUMEUP
        119 => 0x13, // KEY_PAUSE
        121 => 0x6C, // KEY_KPCOMMA
        122 => 0x15, // KEY_HANGEUL
        123 => 0x19, // KEY_HANJA
        128 => 0xA9, // KEY_STOP
        138 => 0x2F, // KEY_HELP
        140 => 0xB7, // KEY_CALC
        142 => 0x5F, // KEY_SLEEP
        144 => 0xB6, // KEY_FILE
        155 => 0xB4, // KEY_MAIL
        156 => 0xAB, // KEY_BOOKMARKS
        158 => 0xA6, // KEY_BACK
        159 => 0xA7, // KEY_FORWARD
        163 => 0xB0, // KEY_NEXTSONG
        164 => 0xB3, // KEY_PLAYPAUSE
        165 => 0xB1, // KEY_PREVIOUSSONG
        166 => 0xB2, // KEY_STOPCD
        171 => 0xB5, // KEY_CONFIG
        172 => 0xAC, // KEY_HOMEPAGE
        173 => 0xA8, // KEY_REFRESH
        183..=194 => 0x7C + (code as u16 - 183), // F13..F24
        210 => 0x2A, // KEY_PRINT
        217 => 0xAA, // KEY_SEARCH
        0x161 => 0x29, // KEY_SELECT
        0x163 => 0x0C, // KEY_CLEAR
        _ => return None,
    };
    Some(vk)
}

fn is_evdev_modifier(code: u32) -> bool {
    matches!(code, 29 | 42 | 54 | 56 | 97 | 100 | 125 | 126)
}

/// Interprets a key-down event using the raw Linux evdev keycode when available, falling
/// back to GPUI's key-name mapping when `evdev_code == 0`.
pub fn recorded_hotkey_from_event(
    keystroke: &Keystroke,
    evdev_code: u32,
) -> Option<Result<(u16, u8), ()>> {
    if evdev_code == 1 || keystroke.key.eq_ignore_ascii_case("escape") {
        return Some(Err(()));
    }
    if evdev_code != 0 {
        if is_evdev_modifier(evdev_code) {
            return None;
        }
        if let Some(vk) = evdev_to_vk(evdev_code) {
            return Some(Ok((vk, modifier_flags(&keystroke.modifiers))));
        }
    }
    recorded_hotkey_from_keystroke(keystroke)
}

/// Interprets a key-down keystroke while hotkey recording is active, with the same contract
/// as the Windows `poll_recorded_hotkey`:
///
/// - `Some(Err(()))` for Escape (cancel recording, regardless of modifiers),
/// - `Some(Ok((vk, modifiers)))` for any recordable non-modifier key,
/// - `None` when the key cannot be recorded (keep waiting).
pub fn recorded_hotkey_from_keystroke(keystroke: &Keystroke) -> Option<Result<(u16, u8), ()>> {
    if keystroke.key.eq_ignore_ascii_case("escape") {
        return Some(Err(()));
    }
    let (vk, implied) = key_name_to_vk(&keystroke.key)?;
    Some(Ok((vk, modifier_flags(&keystroke.modifiers) | implied)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::profile::{format_key_combo, vk_label};

    fn ks(key: &str, control: bool, alt: bool, shift: bool, platform: bool) -> Keystroke {
        Keystroke {
            modifiers: Modifiers {
                control,
                alt,
                shift,
                platform,
                function: false,
            },
            key: key.to_owned(),
            key_char: None,
        }
    }

    #[test]
    fn letters_digits_and_function_keys() {
        for (i, c) in ('a'..='z').enumerate() {
            assert_eq!(key_name_to_vk(&c.to_string()), Some((0x41 + i as u16, 0)));
        }
        for (i, c) in ('0'..='9').enumerate() {
            assert_eq!(key_name_to_vk(&c.to_string()), Some((0x30 + i as u16, 0)));
        }
        assert_eq!(key_name_to_vk("Q"), Some((0x51, 0)));
        assert_eq!(key_name_to_vk("f1"), Some((0x70, 0)));
        assert_eq!(key_name_to_vk("F7"), Some((0x76, 0)));
        assert_eq!(key_name_to_vk("f24"), Some((0x87, 0)));
        assert_eq!(key_name_to_vk("f0"), None);
        assert_eq!(key_name_to_vk("f25"), None);
        assert_eq!(key_name_to_vk("f65535"), None);
        assert_eq!(key_name_to_vk("forward"), Some((0xA7, 0)));
    }

    #[test]
    fn punctuation_matches_profile_labels_and_adds_shift() {
        for (base, shifted) in [
            ('1', '!'),
            ('2', '@'),
            ('3', '#'),
            ('4', '$'),
            ('5', '%'),
            ('6', '^'),
            ('7', '&'),
            ('8', '*'),
            ('9', '('),
            ('0', ')'),
            (';', ':'),
            ('=', '+'),
            (',', '<'),
            ('-', '_'),
            ('.', '>'),
            ('/', '?'),
            ('`', '~'),
            ('[', '{'),
            ('\\', '|'),
            (']', '}'),
            ('\'', '"'),
        ] {
            let (vk, flags) = key_name_to_vk(&base.to_string()).unwrap();
            assert_eq!(flags, 0, "{base}");
            assert_eq!(vk_label(vk), base.to_string());
            assert_eq!(
                key_name_to_vk(&shifted.to_string()),
                Some((vk, MOD_SHIFT)),
                "{shifted}"
            );
        }
    }

    #[test]
    fn named_keypad_and_media_keys() {
        for (name, vk) in [
            ("enter", 0x0D),
            ("tab", 0x09),
            ("space", 0x20),
            ("backspace", 0x08),
            ("delete", 0x2E),
            ("insert", 0x2D),
            ("home", 0x24),
            ("end", 0x23),
            ("pageup", 0x21),
            ("pagedown", 0x22),
            ("left", 0x25),
            ("up", 0x26),
            ("right", 0x27),
            ("down", 0x28),
            ("print", 0x2C),
            ("sys_req", 0x2C),
            ("pause", 0x13),
            ("scroll_lock", 0x91),
            ("num_lock", 0x90),
            ("caps_lock", 0x14),
            ("add", 0x6B),
            ("subtract", 0x6D),
            ("multiply", 0x6A),
            ("divide", 0x6F),
            ("decimal", 0x6E),
            ("begin", 0x0C),
            ("xf86audioraisevolume", 0xAF),
            ("xf86audiolowervolume", 0xAE),
            ("xf86audiomute", 0xAD),
            ("xf86audionext", 0xB0),
            ("xf86audioprev", 0xB1),
            ("xf86audioplay", 0xB3),
            ("XF86AudioStop", 0xB2),
        ] {
            assert_eq!(key_name_to_vk(name), Some((vk, 0)), "{name}");
        }
        assert_eq!(vk_label(0x6B), "Num+");
        assert_eq!(vk_label(0xAF), "Vol +");
    }

    #[test]
    fn unrecordable_keys_return_none() {
        for name in [
            "escape",
            "shift",
            "control",
            "alt",
            "super",
            "shift_l",
            "menu",
            "dead_grave",
            "",
            "unknown_key",
            "é",
        ] {
            assert_eq!(key_name_to_vk(name), None, "{name:?}");
        }
    }

    #[test]
    fn keystrokes_record_like_the_windows_recorder() {
        let record = |k: Keystroke| recorded_hotkey_from_keystroke(&k);
        let label = |k: Keystroke| match record(k) {
            Some(Ok((vk, mods))) => format_key_combo(vk, mods),
            other => panic!("not recordable: {other:?}"),
        };
        assert_eq!(
            record(ks("escape", false, false, false, false)),
            Some(Err(()))
        );
        assert_eq!(
            record(ks("escape", true, false, true, false)),
            Some(Err(()))
        );
        assert_eq!(record(ks("menu", false, false, false, false)), None);
        assert_eq!(
            record(ks("d", true, true, true, true)),
            Some(Ok((0x44, MOD_CTRL | MOD_ALT | MOD_SHIFT | MOD_WIN)))
        );
        assert_eq!(label(ks("d", false, false, false, true)), "Win+D");
        assert_eq!(label(ks("m", true, false, true, false)), "Ctrl+Shift+M");
        assert_eq!(label(ks("space", false, true, false, false)), "Alt+Space");
        assert_eq!(label(ks("pageup", false, false, false, false)), "PgUp");
        // Ctrl+Shift+1 arrives from GPUI as "!" with Shift stripped.
        assert_eq!(label(ks("!", true, false, false, false)), "Ctrl+Shift+1");
        assert_eq!(label(ks("?", false, false, false, false)), "Shift+/");
    }

    #[test]
    fn evdev_recording_handles_non_us_layouts_and_keypad_digits() {
        // Turkish Q 'ğ' sits at physical KEY_LEFTBRACE (26); GPUI delivers "ğ" which
        // `key_name_to_vk` cannot map, but `evdev_code` records VK_OEM_4 cleanly.
        assert_eq!(
            recorded_hotkey_from_event(&ks("ğ", false, false, false, false), 26),
            Some(Ok((0xDB, 0)))
        );
        // Turkish Q 'ş' at KEY_SEMICOLON (39) with Ctrl.
        assert_eq!(
            recorded_hotkey_from_event(&ks("ş", true, false, false, false), 39),
            Some(Ok((0xBA, MOD_CTRL)))
        );
        // Keypad 1 (KEY_KP1 = 79) stays distinct from top-row '1' (0x31).
        assert_eq!(
            recorded_hotkey_from_event(&ks("1", false, false, false, false), 79),
            Some(Ok((0x61, 0)))
        );
        // KEY_ESC (1) cancels even if key name differs.
        assert_eq!(
            recorded_hotkey_from_event(&ks("", false, false, false, false), 1),
            Some(Err(()))
        );
        // Modifier evdev codes keep waiting.
        for mod_code in [29u32, 42, 54, 56, 97, 100, 125, 126] {
            assert_eq!(
                recorded_hotkey_from_event(&ks("shift", false, false, true, false), mod_code),
                None
            );
        }
        // Fallback when evdev_code == 0 still uses GPUI keystroke mapping.
        assert_eq!(
            recorded_hotkey_from_event(&ks("f5", true, false, false, false), 0),
            Some(Ok((0x74, MOD_CTRL)))
        );
    }
}
