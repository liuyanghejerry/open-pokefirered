//! The approved compact save layout, using the field dialogue's original art.
use crate::game::{draw_field_message_frame_rect, text_window_ink, text_window_shadow};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::LatinFont;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x as f32
            && y >= self.y as f32
            && x < (self.x + self.w) as f32
            && y < (self.y + self.h) as f32
    }
}
#[derive(Clone)]
pub struct Button {
    pub rect: Rect,
    pub action: String,
    pub label: String,
    pub primary: bool,
}
#[derive(Clone)]
pub struct Layout {
    pub revision: u32,
    pub buttons: Vec<Button>,
}

fn width(s: &str) -> i32 {
    LatinFont::expand_codes(s)
        .iter()
        .map(|c| LatinFont::width(*c) as i32 + 1)
        .sum()
}
fn text(fb: &mut FrameBuffer, x: i32, y: i32, s: &str, ink: Rgba, shadow: Rgba) {
    crate::battle::draw_text_shadow_ls(fb, x, y, s, ink, shadow, 1);
}
fn fit(s: &str, max: i32) -> String {
    if width(s) <= max {
        return s.into();
    }
    let mut out = String::new();
    for c in s.chars() {
        if width(&format!("{out}{c}…")) > max {
            break;
        }
        out.push(c);
    }
    out.push('…');
    out
}
fn wrap(s: &str, max: i32) -> Vec<String> {
    let mut lines = vec![];
    for paragraph in s.split('\n') {
        let mut row = String::new();
        for word in paragraph.split_whitespace() {
            let next = if row.is_empty() {
                word.into()
            } else {
                format!("{row} {word}")
            };
            if width(&next) > max && !row.is_empty() {
                lines.push(std::mem::take(&mut row));
                row = word.into();
            } else {
                row = next;
            }
        }
        lines.push(fit(&row, max));
    }
    lines
}

/// Fixed 208×128 panel in the original 240×160 frame. Painted option trays
/// define their complete hit areas; the map remains visible around the panel.
pub fn draw(fb: &mut FrameBuffer, model: &Value, pressed: Option<Rect>, keyboard: bool) -> Layout {
    let (ink, shadow) = (text_window_ink(), text_window_shadow());
    let palette = &firered_data::text_codes::WINDOW_PALETTE;
    let color = |i: usize| Rgba::rgb(palette[i][0], palette[i][1], palette[i][2]);
    let phase = model["phase"].as_str().unwrap_or("");
    let nurse = phase == "nurse_heal";
    let compact = phase == "overwrite";
    // The nurse keeps her original bottom dialogue. Stack only the action
    // window above it, overlapping the rims without covering the question.
    let (top, height) = if nurse {
        (9, 6)
    } else if compact {
        (9, 10)
    } else {
        (3, 16)
    };
    fb.fill_rect(
        32,
        (top * 8 + 8) as u32,
        176,
        ((height - 2) * 8) as u32,
        color(1),
    );
    draw_field_message_frame_rect(fb, false, 2, top, 26, height);
    if !nurse {
        let title = fit(model["title"].as_str().unwrap_or(""), 176);
        text(
            fb,
            (240 - width(&title)) / 2,
            top * 8 + 10,
            &title,
            ink,
            shadow,
        );
        let normal = |fb: &mut FrameBuffer, x, y, text: &str| {
            crate::battle::draw_text_shadow_ls(fb, x, y, text, ink, shadow, 0);
        };
        let small = |fb: &mut FrameBuffer, x, y, text: &str| {
            crate::battle::draw_text_small(fb, x, y, text, ink, shadow);
        };
        let summary = &model["summary"];
        let badges = summary["badges"]
            .as_u64()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "?".into());
        let time = summary["time"].as_str().unwrap_or("");
        if compact {
            let message = model["message"].as_str().unwrap_or("Cannot be undone.");
            text(fb, (240 - width(message)) / 2, 100, message, ink, shadow);
        } else if phase == "failure" {
            for (i, line) in wrap(model["message"].as_str().unwrap_or(""), 172)
                .iter()
                .take(3)
                .enumerate()
            {
                normal(fb, 36, 62 + i as i32 * 15, line);
            }
        } else {
            crate::battle::draw_text_shadow_ls(
                fb,
                36,
                54,
                &fit(summary["location"].as_str().unwrap_or(""), 172),
                color(8),
                color(9),
                0,
            );
            small(fb, 36, 72, "PLAYER");
            normal(
                fb,
                144,
                72,
                &fit(summary["player"].as_str().unwrap_or(""), 64),
            );
            small(fb, 36, 86, "BADGES");
            normal(fb, 144, 86, &badges);
            small(fb, 36, 100, "TIME");
            normal(fb, 144, 100, time);
        }
    }
    let mut buttons = vec![];
    for (i, action) in model["actions"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let rect = Rect {
            x: 32 + i as i32 * 104,
            y: if nurse { 86 } else { 118 },
            w: 72,
            h: 24,
        };
        let down = pressed == Some(rect);
        let left = rect.x;
        let right = rect.x + rect.w - 1;
        // A shallow stepped tray, in the field frame's own light-blue colour.
        let line = if down { color(14) } else { color(12) };
        fb.fill_rect(left as u32, (rect.y + 17) as u32, 1, 4, line);
        fb.fill_rect((left + 1) as u32, (rect.y + 20) as u32, 2, 1, line);
        fb.fill_rect((left + 2) as u32, (rect.y + 21) as u32, 1, 2, line);
        fb.fill_rect(
            (left + 2) as u32,
            (rect.y + 22) as u32,
            (rect.w - 4) as u32,
            1,
            line,
        );
        fb.fill_rect((right - 2) as u32, (rect.y + 21) as u32, 1, 2, line);
        fb.fill_rect((right - 2) as u32, (rect.y + 20) as u32, 2, 1, line);
        fb.fill_rect(right as u32, (rect.y + 17) as u32, 1, 4, line);
        let label = action["label"].as_str().unwrap_or("");
        let focused = down || (keyboard && model["focus"].as_u64() == Some(i as u64));
        // Reserve the cursor's column even when unfocused. Focus and press
        // feedback must never move the option text.
        let pen = rect.x + (rect.w - width(label) - 14) / 2;
        if focused {
            crate::battle::draw_field_menu_cursor(fb, pen, rect.y + 8, ink, shadow);
        }
        text(fb, pen + 14, rect.y + 4, label, ink, shadow);
        buttons.push(Button {
            rect,
            action: action["id"].as_str().unwrap_or("").into(),
            label: label.into(),
            primary: action["primary"].as_bool().unwrap_or(false),
        });
    }
    debug_assert!(buttons.len() <= 2);
    Layout {
        revision: model["revision"].as_u64().unwrap_or(0) as u32,
        buttons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_focus_and_press_feedback_keeps_labels_fixed() {
        let mut model = serde_json::json!({"title":"Save your adventure?", "phase":"ready",
            "summary":{"location":"PALLET TOWN","player":"AA","badges":0,"time":"0:05"},
            "actions":[{"id":"cancel","label":"Cancel"},{"id":"save","label":"Save"}], "focus":0});
        let mut frame = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        let layout = draw(&mut frame, &model, None, true);
        let crop = |fb: &FrameBuffer| -> Vec<_> {
            (122..135)
                .flat_map(|y| (50..104).chain(164..208).map(move |x| fb.get_pixel(x, y)))
                .collect()
        };
        let labels = crop(&frame);
        model["focus"] = serde_json::json!(1);
        draw(&mut frame, &model, None, true);
        assert_eq!(labels, crop(&frame), "focus changes only the cursor");
        draw(&mut frame, &model, Some(layout.buttons[1].rect), false);
        assert_eq!(labels, crop(&frame), "press feedback keeps text stationary");
    }
}
