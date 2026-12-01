//! keqingsay -- a cowsay-like CLI featuring Keqing ASCII-art animations.

mod args;
mod bubble;
mod frames;
mod render;
mod term;

use std::hash::{BuildHasher, RandomState};

use args::Mode;

const MIN_TERM_W: i32 = 72;
const MIN_TERM_H: i32 = 30;

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = args::parse(&argv);
    if args.help {
        print!("{}", args::HELP);
        return;
    }
    if args.version {
        println!("keqingsay {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.mode == Mode::Say {
        render::say(args.text.as_deref().unwrap_or(""));
        return;
    }

    if !term::size().is_some_and(|(w, h)| w >= MIN_TERM_W && h >= MIN_TERM_H) {
        println!("your terminal is too small for keqing");
        return;
    }
    let _term = term::Term::new().unwrap_or_else(|_| {
        eprintln!("Error setting up terminal");
        std::process::exit(1);
    });

    let rng = RandomState::new();
    for n in 0u64.. {
        let variant = match args.mode {
            Mode::Freestyle => (rng.hash_one(n) % 3) as i32 + 1,
            _ => args.variant,
        };
        if render::animate_once(&frames::set(variant), args.text.as_deref()) {
            break;
        }
    }
}
