//! Reference cases for the groups, the scrim, and the parts that live in dialogs.

use super::Cases;
use deck_ui::widgets::overlay::dim;
use deck_ui::widgets::{card, HintBar, ListPicker, Modal, Panel};
use deck_ui::Rect;

pub(super) fn add(cases: &mut Cases) {
    for (name, title, active, w, h) in [
        ("active", "MONO  //  FILTER", true, 300, 120),
        ("inactive", "SCOPE", false, 160, 100),
        ("narrow, small label", "A LABEL TOO WIDE", false, 120, 60),
        ("tab clipped", "A LABEL FAR TOO WIDE", true, 80, 50),
    ] {
        let inputs = format!("{{\"title\":{title:?},\"active\":{active}}}");
        cases.add_group("panel", name, (w, h), 5, inputs, |fb, slot| {
            slot.0.set(Some(Panel { rect: Rect::new(0, 0, w, h), title, active }.render(fb)));
        });
    }
    cases.add("card", "plain", (200, 80), 5, "{}".into(), |fb| card(fb, Rect::new(0, 0, 200, 80)));

    // The scrim on its own, on a light ground so every dithered pixel shows.
    for amount in [0.0f32, 0.3, 0.5, 0.8125, 1.0] {
        let inputs = format!("{{\"amount\":{amount}}}");
        cases.add("dim-backdrop", &format!("amount {amount}"), (48, 32), 5, inputs, |fb| dim(fb, Rect::new(0, 0, 48, 32), amount));
    }
    for open in [0.0f32, 0.4, 0.75, 1.0] {
        let inputs = format!(
            "{{\"box\":{{\"x\":40,\"y\":30,\"w\":240,\"h\":150}},\"backdrop\":{{\"x\":0,\"y\":10,\"w\":320,\"h\":230}},\"title\":\"PICK A SAMPLE\",\"open\":{open}}}"
        );
        cases.add_group("modal", &format!("open {open}"), (320, 240), 5, inputs, |fb, slot| {
            let modal = Modal { rect: Rect::new(40, 30, 240, 150), backdrop: Rect::new(0, 10, 320, 230), title: "PICK A SAMPLE", open };
            slot.0.set(modal.render(fb));
        });
    }

    let rows: Vec<String> = (1..=9).map(|n| format!("SOUND NUMBER {n} WITH A LONG NAME")).collect();
    for (name, count, selected, tag, muted) in [
        ("top", 9, 0, Some((0, "NOW")), None),
        ("scrolled", 9, 6, Some((6, "LOADED")), Some(5)),
        ("short", 3, 2, None, Some(0)),
    ] {
        let inputs = format!(
            "{{\"rect\":{{\"x\":0,\"y\":0,\"w\":240,\"h\":170}},\"rows\":{:?},\"selected\":{selected},\"tag\":{},\"muted\":{}}}",
            &rows[..count],
            tag.map_or("null".into(), |(i, t): (usize, &str)| format!("[{i},{t:?}]")),
            muted.map_or("null".to_string(), |m: usize| m.to_string())
        );
        cases.add("list-picker", name, (240, 172), 0, inputs, |fb| {
            ListPicker { rows: &rows[..count], selected, tag, muted }.render(fb, Rect::new(0, 0, 240, 170));
        });
    }

    let few = [("A", "LOAD"), ("B", "CLOSE")];
    let many = [("[A]", "STEP"), ("A+PAD", "NOTE"), ("X", "KNOB"), ("R-STICK", "TURN"), ("B", "PAT"), ("Y", "CLEAR"), ("START", "PLAY")];
    for (name, hints, time) in [
        ("one page", &few[..], 0.0f32),
        ("first page", &many[..], 0.0),
        ("second page rolling", &many[..], 3.6),
        ("second page", &many[..], 5.0),
    ] {
        let pairs: Vec<[&str; 2]> = hints.iter().map(|h| [h.0, h.1]).collect();
        let inputs = format!("{{\"rect\":{{\"x\":0,\"y\":0,\"w\":360,\"h\":22}},\"hints\":{pairs:?},\"time\":{time}}}");
        cases.add("hint-bar", name, (360, 24), 5, inputs, |fb| HintBar { hints, time }.render(fb, Rect::new(0, 0, 360, 22)));
    }
}
