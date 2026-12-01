//! Word wrapping and the speech bubble.

const WRAP: usize = 30;

/// Greedy wrap on whitespace; widths are in bytes.
pub fn wrap_text(text: &str, max_width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        if cur.is_empty() {
            cur = word.to_string();
        } else if cur.len() + word.len() < max_width {
            cur.push(' ');
            cur.push_str(word);
        } else {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        }
    }
    if !cur.is_empty() || lines.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Boxed text with a tail pointing left toward the character.
pub fn speech_bubble(text: &str) -> Vec<String> {
    let lines = wrap_text(text, WRAP);
    let width = lines.iter().map(String::len).max().unwrap_or(0).max(1);
    let bar = "─".repeat(width + 2);

    let mut b = vec![format!("┌{bar}┐")];
    b.extend(lines.iter().map(|l| format!("│ {l:<width$} │")));
    b.push(format!("└{bar}┘"));
    b.extend(["   /", "  /", " /"].map(String::from));
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_boxes() {
        let text = "the quick brown fox jumps over the lazy dog";
        assert_eq!(wrap_text(text, WRAP), ["the quick brown fox jumps over", "the lazy dog"]);
        assert_eq!(wrap_text("", WRAP), [""]);

        let b = speech_bubble("hi");
        assert_eq!(b[0], "┌────┐");
        assert_eq!(b[1], "│ hi │");
        assert_eq!(b.len(), 6);
    }
}
