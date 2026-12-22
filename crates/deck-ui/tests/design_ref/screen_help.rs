use super::super::sized::SIZES;
use super::super::{text, texts, Cases};
use super::hints;
use deck_ui::widgets::{ScreenHelp, TitledList};

const TABS: [&str; 3] = ["PATTERN", "EVERY SCREEN", "SETTINGS"];
const SCREEN_LINES: [(&str, &str, &str); 5] = [
    ("D-PAD", "ARROWS", "MOVE IN THE STEP GRID"),
    ("A", "Z", "STEP ON / OFF"),
    ("A + D-PAD", "Z+ARW", "NOTE UP / DOWN, OCTAVE"),
    ("X", "A", "NEXT KNOB: TRACK, STEP, KEY"),
    ("L2 / R2", "3 / 4", "COPY / PASTE PATTERN"),
];
const EVERY_LINES: [(&str, &str, &str); 5] = [
    ("L1 / R1", "1 / 2", "PREVIOUS / NEXT SCREEN"),
    ("START", "RET", "TAP: PLAY / PAUSE. HOLD: STOP"),
    ("SEL + STICK", "SPC+Q/E", "QUICK FILTER"),
    ("SEL+START", "-", "QUIT TO THE MENU"),
    ("SEL + B", "SPC+X", "HELP AND SETTINGS"),
];
const THEMES: [&str; 2] = ["WARM GREY", "CREAM"];
const PAGE_HINTS: [(&str, &str); 2] = [("D-PAD", "OTHER PAGE"), ("B", "CLOSE")];
const SETTINGS_HINTS: [(&str, &str); 3] = [("D-PAD", "CHOOSE, OTHER PAGE"), ("A", "USE"), ("B", "CLOSE")];

pub(super) fn add(cases: &mut Cases) {
    type Page = (&'static str, usize, &'static [(&'static str, &'static str, &'static str)], bool, &'static [(&'static str, &'static str)]);
    let pages: [Page; 4] = [
        ("screen", 0, &SCREEN_LINES, true, &PAGE_HINTS),
        ("every screen", 1, &EVERY_LINES, true, &PAGE_HINTS),
        ("every screen device", 1, &EVERY_LINES, false, &PAGE_HINTS),
        ("settings", 2, &[], true, &SETTINGS_HINTS),
    ];
    for (case, active, lines, keys, hint_list) in pages {
        let on = active == 2;
        let list: Vec<String> = lines.iter().map(|l| texts(&[l.0, l.1, l.2])).collect();
        let settings_json = if on {
            format!("{{\"heading\":\"THEME\",\"rows\":{},\"selected\":1,\"tag\":[0,\"NOW\"],\"muted\":null}}", texts(&THEMES))
        } else {
            "null".into()
        };
        let inputs = format!(
            "{{\"title\":{},\"open\":1,\"tabs\":{},\"active\":{active},\"lines\":[{}],\"keys\":{keys},\"settings\":{settings_json},\"hints\":{}}}",
            text("HELP // CONTROLS"),
            texts(&TABS),
            list.join(","),
            hints(hint_list)
        );
        let screen = ScreenHelp {
            title: "HELP // CONTROLS",
            open: 1.0,
            tabs: &TABS,
            active,
            lines,
            keys,
            settings: on.then(|| TitledList { heading: "THEME", rows: &THEMES, selected: 1, tag: Some((0, "NOW")), muted: None }),
            hints: hint_list,
        };
        for (size, suffix) in SIZES {
            cases.add_screen("screen-help", &format!("{case}{suffix}"), size, 5, inputs.clone(), |fb, rect| screen.render(fb, rect));
        }
    }
}
