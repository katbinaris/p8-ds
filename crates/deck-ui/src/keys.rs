//! What to call a control on screen. Screens name the handheld's buttons; a build for a
//! desktop computer shows the keyboard keys that stand in for them.

/// Device name, then the simulator's keyboard.
const KEYBOARD: [(&str, &str); 26] = [
    ("A", "Z"),
    ("B", "X"),
    ("X", "A"),
    ("Y", "S"),
    ("R-STICK", "Q/E"),
    ("L-STICK", ",/."),
    ("L1/R1", "1/2"),
    ("L2/R2", "3/4"),
    ("SEL", "SPC"),
    ("START", "RET"),
    ("D-PAD", "ARROWS"),
    ("UP", "UP"),
    ("A/B", "Z/X"),
    ("B/Y", "X/S"),
    ("ABXY", "ZXAS"),
    ("A+PAD", "Z+ARW"),
    ("SEL+PAD", "SPC+ARW"),
    ("SEL+STICK", "SPC+Q/E"),
    ("SEL+B", "SPC+X"),
    ("SEL+X", "SPC+A"),
    ("SEL+L2", "SPC+3"),
    ("SEL+R2", "SPC+4"),
    ("SEL+UP", "SPC+UP"),
    ("HOLD Y", "HOLD S"),
    ("L1", "1"),
    ("R1", "2"),
];

/// The keyboard key for a device control; names it does not know are kept.
pub fn keyboard(device: &str) -> &str {
    KEYBOARD.iter().find(|(name, _)| *name == device).map_or(device, |&(_, key)| key)
}

/// What this build shows for a device control.
pub fn label(device: &str) -> &str {
    if cfg!(target_os = "macos") {
        keyboard(device)
    } else {
        device
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_buttons_turn_into_the_simulator_keys() {
        assert_eq!((keyboard("A"), keyboard("X"), keyboard("SEL+R2")), ("Z", "A", "SPC+4"));
        assert_eq!((keyboard("L1"), keyboard("R1"), keyboard("LEFT")), ("1", "2", "LEFT"));
    }
}
