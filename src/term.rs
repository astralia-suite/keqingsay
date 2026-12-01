//! Raw-mode terminal: setup/restore, size, exit-key polling.

use std::io::{self, Write};

/// Alternate screen, hidden cursor, raw input; restored on drop.
pub struct Term(libc::termios);

impl Term {
    pub fn new() -> io::Result<Term> {
        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &mut orig) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut raw = orig;
        unsafe { libc::cfmakeraw(&mut raw) };
        if unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &raw) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut out = io::stdout();
        let _ = out.write_all(b"\x1b[?1049h\x1b[?25l");
        let _ = out.flush();
        Ok(Term(orig))
    }
}

impl Drop for Term {
    fn drop(&mut self) {
        unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, &self.0) };
        let mut out = io::stdout();
        let _ = out.write_all(b"\x1b[?25h\x1b[?1049l");
        let _ = out.flush();
    }
}

/// `(cols, rows)` of the terminal on stdout.
pub fn size() -> Option<(i32, i32)> {
    let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
    (unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) } == 0)
        .then_some((ws.ws_col as i32, ws.ws_row as i32))
}

/// Polls stdin up to `ms`; true if `q`, Esc or Ctrl-C was pressed.
pub fn exit_key_pressed(ms: i32) -> bool {
    let mut pfd = libc::pollfd { fd: libc::STDIN_FILENO, events: libc::POLLIN, revents: 0 };
    if unsafe { libc::poll(&mut pfd, 1, ms) } <= 0 || pfd.revents & libc::POLLIN == 0 {
        return false;
    }
    let mut buf = [0u8; 64];
    let n = unsafe { libc::read(libc::STDIN_FILENO, buf.as_mut_ptr().cast(), buf.len()) };
    buf[..n.max(0) as usize].iter().any(|b| matches!(b, b'q' | 0x1b | 0x03))
}
