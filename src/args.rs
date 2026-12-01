//! Command-line parsing and help text.

pub const HELP: &str = "\
Keqingsay is a CLI program like cowsay, but instead of a talking cow,
it's Keqing from Genshin Impact.

Usage: keqingsay [TEXT]
       keqingsay animate [TEXT] [-v|--variant <1|2|3>]
       keqingsay freestyle [TEXT]

Options:
  -v, --variant <N>  Animation variant (1, 2, or 3) [default: 1]
  -h, --help         Print help
  -V, --version      Print version
";

#[derive(Debug, PartialEq)]
pub enum Mode {
    Say,
    Animate,
    Freestyle,
}

#[derive(Debug)]
pub struct Args {
    pub mode: Mode,
    pub help: bool,
    pub version: bool,
    pub text: Option<String>,
    pub variant: i32,
}

/// Parses `argv` without the program name.
pub fn parse(v: &[String]) -> Args {
    let mut a = Args { mode: Mode::Say, help: false, version: false, text: None, variant: 1 };
    let sub = match v.first().map(String::as_str) {
        Some("animate") => Some(Mode::Animate),
        Some("freestyle") => Some(Mode::Freestyle),
        _ => None,
    };
    let is_sub = sub.is_some();
    let mut i = 0;
    if let Some(mode) = sub {
        a.mode = mode;
        i = 1;
    }
    while i < v.len() {
        let s = v[i].as_str();
        if s == "-h" || s == "--help" {
            a.help = true;
        } else if !is_sub && (s == "-V" || s == "--version") {
            a.version = true;
        } else if is_sub && (s == "-v" || s == "--variant") && i + 1 < v.len() {
            i += 1;
            a.variant = atoi(&v[i]);
        } else if let Some(n) = s.strip_prefix("--variant=").filter(|_| is_sub) {
            a.variant = atoi(n);
        } else if let Some(n) = s.strip_prefix("-v").filter(|n| is_sub && !n.is_empty()) {
            a.variant = atoi(n);
        } else if a.text.is_none() {
            a.text = Some(s.to_string());
        }
        i += 1;
    }
    a
}

/// C `atoi`: leading whitespace, optional sign, digits; 0 if none.
fn atoi(s: &str) -> i32 {
    let s = s.trim_start();
    let sign = usize::from(s.starts_with(['+', '-']));
    let end = sign + s[sign..].bytes().take_while(u8::is_ascii_digit).count();
    s[..end].parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(args: &[&str]) -> Args {
        parse(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn parses_modes_and_variants() {
        let a = p(&["hello", "extra"]);
        assert_eq!((a.mode, a.text.as_deref()), (Mode::Say, Some("hello")));
        assert_eq!(p(&["animate", "hi", "-v", "2"]).variant, 2);
        assert_eq!(p(&["animate", "-v3"]).variant, 3);
        assert_eq!(p(&["freestyle", "--variant=2x"]).variant, 2);
        assert!(p(&["-V"]).version);
        assert!(!p(&["animate", "-V"]).version); // `-V` is text in subcommands
        assert_eq!(p(&["animate", "-v"]).text.as_deref(), Some("-v")); // no value: becomes text
    }
}
