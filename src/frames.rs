//! Embedded animation frames.

macro_rules! frames {
    ($set:literal: $($n:literal),*) => {
        &[$(include_str!(concat!("../frames/", $set, "/", $n, ".txt"))),*]
    };
}

const SET1: &[&str] = frames!("1": "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11");
const SET2: &[&str] = frames!("2": "01", "02", "03", "04", "05", "06", "07", "08", "09", "10");
const SET3: &[&str] = frames!("3": "01", "02", "03", "04", "05");

pub struct FrameSet {
    pub frames: Vec<String>,
    pub interval_ms: i32,
}

/// Animation `variant` (1, 2 or 3); anything else is 1.
pub fn set(variant: i32) -> FrameSet {
    let (raw, interval_ms) = match variant {
        2 => (SET2, 100),
        3 => (SET3, 40),
        _ => (SET1, 60),
    };
    FrameSet { frames: raw.iter().map(|f| clean(f)).collect(), interval_ms }
}

/// The frame shown by plain `keqingsay`.
pub fn static_frame() -> String {
    clean(SET1[0])
}

/// Every line ends in a `"` sentinel that guards trailing padding from editors.
fn clean(raw: &str) -> String {
    let lines: Vec<&str> =
        raw.split('\n').filter(|l| !l.is_empty()).map(|l| l.strip_suffix('"').unwrap_or(l)).collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_have_expected_frames() {
        assert_eq!(set(1).frames.len(), 11);
        assert_eq!(set(2).frames.len(), 10);
        assert_eq!(set(3).frames.len(), 5);
        assert_eq!(set(9).frames.len(), 11);
        for raw in SET1.iter().chain(SET2).chain(SET3) {
            assert!(raw.lines().all(|l| l.is_empty() || l.ends_with('"')), "missing sentinel");
        }
    }
}
