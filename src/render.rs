//! Static and animated output.

use std::io::Write;

use crate::bubble::speech_bubble;
use crate::frames::{self, FrameSet};
use crate::term;

pub const ANIM_W: i32 = 64;
pub const ANIM_H: i32 = 29;

fn sat_sub(a: i32, b: i32) -> i32 {
    (a - b).max(0)
}

fn move_to(x: i32, y: i32) -> String {
    format!("\x1b[{};{}H", y + 1, x + 1)
}

/// Static Keqing with the bubble beside her.
pub fn say(text: &str) {
    let bubble = speech_bubble(text);
    let frame = frames::static_frame();
    let lines: Vec<&str> = frame.split('\n').collect();
    let mut out = String::new();
    for i in 0..lines.len().max(bubble.len()) {
        out += lines.get(i).copied().unwrap_or("");
        out.push(' ');
        out += bubble.get(i).map_or("", String::as_str);
        out.push('\n');
    }
    print!("{out}");
}

/// Plays one full animation cycle. Returns true if the user asked to exit.
pub fn animate_once(set: &FrameSet, text: Option<&str>) -> bool {
    let bubble = text.map(speech_bubble).unwrap_or_default();
    let Some((tw, th)) = term::size() else { return true };
    let bubble_w = bubble.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;

    let total_w = if text.is_some() { ANIM_W + bubble_w + 2 } else { ANIM_W };
    let start_x = sat_sub(tw, total_w) / 2;
    let start_y = sat_sub(th, ANIM_H) / 2;
    let mut stdout = std::io::stdout();

    for frame in &set.frames {
        if term::exit_key_pressed(0) {
            return true;
        }
        let mut out = String::from("\x1b[2J");
        for (i, line) in frame.split('\n').enumerate() {
            out += &move_to(start_x, start_y + i as i32);
            out += line;
        }
        let bx = start_x + ANIM_W + 2;
        let by = start_y + sat_sub(ANIM_H, bubble.len() as i32) / 2;
        for (i, line) in bubble.iter().enumerate() {
            out += &move_to(bx, by + i as i32);
            out += line;
        }
        let _ = stdout.write_all(out.as_bytes());
        let _ = stdout.flush();

        if term::exit_key_pressed(set.interval_ms) {
            return true;
        }
    }
    false
}
