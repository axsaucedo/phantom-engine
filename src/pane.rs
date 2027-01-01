//! The terminal side: raw mode, the mouse in pixels, the size of a cell, and pictures sent by file.
//! The way to send pictures is the 3D renderer's: raw pixels in a file, 4 names in turn, placeholder characters that are written once.
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant, SystemTime};

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Pixels from the corner of the pane. The button is 0 left, 1 middle, 2 right, 3 none.
    Press(u8, f32, f32),
    Release(u8, f32, f32),
    Move(u8, f32, f32),
    /// Up is positive. Sideways is the first number.
    Wheel(f32, f32, f32, f32, bool),
    /// A letter, or a name of NAMES. And whether shift is held, as far as the terminal says so.
    Key(String, bool),
    /// All that was pasted, at once.
    Paste(String),
    Resize,
    /// The terminal is gone.
    Gone,
}

pub struct Pane {
    pub cols: u32,
    pub rows: u32,
    pub cell: (u32, u32),
    /// Whether the size of a cell counts: the terminal told it, or the wait for it is over and the guess is in use.
    pub cell_known: bool,
    /// The pane in pixels, as it was said last.
    pixels: (u16, u16),
    pub sent: usize,
    heard: Receiver<(Vec<u8>, Instant)>,
    held: Vec<u8>,
    /// How much of a paste was searched for its end already.
    looked: usize,
    ready: Vec<(Event, Instant)>,
    folder: PathBuf,
    /// Files that are mapped into memory, by their name, with where and how long.
    maps: HashMap<PathBuf, (*mut u8, usize)>,
    /// The files of each picture that were sent and that the terminal may still read, oldest first.
    sent_files: HashMap<u32, VecDeque<(PathBuf, Instant)>>,
    /// The file that is being filled for each picture, until it is sent.
    open_files: HashMap<u32, PathBuf>,
    /// Whether a file on this disk says that it was read.
    tells: bool,
}

/// The keys that are no letter, named as in a browser but for Space, with how a terminal sends them: a byte, or what stands behind ESC [.
pub const NAMES: [(&str, &str); 14] = [
    ("Enter", "\r"), ("Tab", "\t"), ("Space", " "), ("Escape", "\x1b"), ("Backspace", "\x7f"), ("ArrowUp", "A"), ("ArrowDown", "B"), ("ArrowRight", "C"),
    ("ArrowLeft", "D"), ("Home", "H"), ("End", "F"), ("PageUp", "5~"), ("PageDown", "6~"), ("Delete", "3~"),
];
fn named(s: &str) -> Option<String> {
    NAMES.iter().find(|n| n.1 == s).map(|n| n.0.into())
}

/// The pane is being closed.
static OVER: AtomicBool = AtomicBool::new(false);
pub fn over() -> bool {
    OVER.load(Ordering::Relaxed)
}

const ON: &str = "\x1b[?1049h\x1b[?25l\x1b[?1002h\x1b[?1003h\x1b[?1006h\x1b[?1016h\x1b[?2004h\x1b[2J";
const OFF: &str = "\x1b_Ga=d,d=A,q=2\x1b\\\x1b[?2004l\x1b[?1016l\x1b[?1006l\x1b[?1003l\x1b[?1002l\x1b[?25h\x1b[0m\x1b[?1049l";

const PASTE: &[u8] = b"\x1b[200~";
const PASTED: &[u8] = b"\x1b[201~";

/// How the terminal was before, and the folder of the pictures.
static BEFORE: OnceLock<(libc::termios, PathBuf)> = OnceLock::new();
/// Gives the terminal back. Also for a thread that ends the program while the main one is stuck.
pub fn leave() {
    let Some((before, folder)) = BEFORE.get() else { return };
    let _ = std::io::stdout().write_all(OFF.as_bytes());
    let _ = std::io::stdout().flush();
    // SAFETY: gives back what open() read.
    unsafe { libc::tcsetattr(0, libc::TCSANOW, before) };
    let _ = std::fs::remove_dir_all(folder);
}

/// Whether there is a terminal, and not a test.
pub fn shown() -> bool {
    BEFORE.get().is_some()
}

/// Hands a text to the clipboard of the terminal, which works from another machine too. Says whether there is a terminal.
pub fn copy(text: &str) -> bool {
    if shown() {
        let mut out = std::io::stdout().lock();
        let _ = write!(out, "\x1b]52;c;{}\x1b\\", base64(text.as_bytes())).and_then(|_| out.flush());
    }
    shown()
}

/// A folder for the pictures of this program.
fn folder() -> PathBuf {
    let tmp = std::env::temp_dir().join("e2d");
    // Folders of programs that were killed and could not tidy up.
    for f in std::fs::read_dir(&tmp).into_iter().flatten().flatten() {
        let pid = f.file_name().to_str().and_then(|n| n.strip_prefix("pictures-")?.parse::<i32>().ok());
        // SAFETY: signal 0 only asks whether the process is there.
        if pid.is_some_and(|p| unsafe { libc::kill(p, 0) } != 0) {
            let _ = std::fs::remove_dir_all(f.path());
        }
    }
    let folder = tmp.join(format!("pictures-{}", std::process::id()));
    std::fs::create_dir_all(&folder).and_then(|()| folder.canonicalize()).unwrap_or_else(|e| {
        eprintln!("no folder for the pictures at {}: {e}", folder.display());
        std::process::exit(1)
    })
}

impl Pane {
    pub fn open() -> Pane {
        // SAFETY: plain calls on our own standard input, with a struct that tcgetattr fills.
        let before = unsafe {
            let mut t: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(0, &mut t) != 0 {
                eprintln!("this needs a terminal");
                std::process::exit(1);
            }
            t
        };
        let folder = folder();
        let _ = BEFORE.set((before, folder.clone()));
        // SAFETY: as above. Only now, when leave() knows how to give it back.
        unsafe {
            let mut raw = before;
            libc::cfmakeraw(&mut raw);
            libc::tcsetattr(0, libc::TCSANOW, &raw);
        }
        // When the pane is closed the files of the pictures are taken away first. ph gives a program a second for that.
        extern "C" fn over(_: libc::c_int) {
            OVER.store(true, Ordering::Relaxed);
        }
        // SAFETY: the handler only sets a flag, and the others have none.
        unsafe {
            for s in [libc::SIGHUP, libc::SIGTERM, libc::SIGINT, libc::SIGQUIT] {
                libc::signal(s, over as *const () as libc::sighandler_t);
            }
            // Who touches the terminal from the background is stopped by these, and that is where we are once a shell above us has ended with the pane.
            for s in [libc::SIGTTIN, libc::SIGTTOU] {
                libc::signal(s, libc::SIG_IGN);
            }
        }
        let (send, heard) = channel();
        std::thread::spawn(move || {
            let mut b = [0; 4096];
            loop {
                let n = std::io::stdin().read(&mut b).unwrap_or(0);
                if send.send((b[..n].to_vec(), Instant::now())).is_err() || n == 0 {
                    return;
                }
            }
        });
        let mut p = Pane { cols: 0, rows: 0, cell: (10, 20), cell_known: false, pixels: (0, 0), sent: 0, heard, held: vec![], looked: 0, ready: vec![], folder, maps: HashMap::new(), sent_files: HashMap::new(), open_files: HashMap::new(), tells: false };
        let probe = p.folder.join("probe");
        let _ = std::fs::write(&probe, "x");
        send_off(&probe);
        p.tells = !was_read(&probe) && std::fs::read(&probe).is_ok() && was_read(&probe);
        ((p.cols, p.rows), p.pixels) = size();
        p.write(ON);
        p.write("\x1b[16t");
        // The answer comes in the first moments, but for a busy machine or a terminal that has none. It is no event, so next() waits on after it: a longer wait here is lost at each start.
        let until = Instant::now() + Duration::from_millis(400);
        // Kept apart until then: what waits in ready is handed out before next() reads on, so the answer behind a first key would stay unread. A new size is no news yet, since nothing is drawn.
        let mut early = vec![];
        while !p.cell_known && Instant::now() < until {
            early.extend(p.next(Duration::from_millis(2)).filter(|e| !matches!(e.0, Event::Resize)));
        }
        p.ready.splice(..0, early);
        // From here on another answer is a new size, and all is drawn anew.
        p.cell_known = true;
        p
    }

    /// The room for pictures: all rows but the last, which is for a line of text.
    pub fn pixels(&self) -> (u32, u32) {
        (self.cols.max(1) * self.cell.0, (self.rows.max(2) - 1) * self.cell.1)
    }

    pub fn write(&mut self, s: &str) {
        self.sent += s.len();
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(s.as_bytes()).and_then(|_| out.flush());
    }

    /// The characters that stand for picture `id`, over `c` columns and `r` rows from the cell x, y. Written once.
    pub fn places(id: u32, x: u32, y: u32, c: u32, r: u32) -> String {
        let mut s = format!("\x1b[38;2;{};{};{}m", id >> 16 & 255, id >> 8 & 255, id & 255);
        for row in 0..r {
            s += &format!("\x1b[{};{}H", y + row + 1, x + 1);
            // Each cell says its own place, since what spins takes some out of the middle of a row. Beyond the marks it follows the one before.
            for col in 0..c { if col < 297 { cell(&mut s, row, col) } else { s.push('\u{10eeee}') } }
        }
        s + "\x1b[0m"
    }

    /// Whether there is a file for the next picture that nobody reads any more. The terminal takes pictures in their order, so once it has begun to read
    /// one it is done with all before it. It says nothing of that, and ph would not pass it on, but the file does: reading it changes when it was last
    /// read. In a tab that nobody sees nothing is read, and there it goes on once a second.
    pub fn free(&mut self, id: u32) -> bool {
        if self.open_files.contains_key(&id) {
            return true;
        }
        let most = if self.tells { 4 } else { 8 };
        let sent = self.sent_files.entry(id).or_default();
        // Now and then macOS says so of a file that nobody has read, about one in 25, so two later ones have to say it.
        if let Some(i) = (0..sent.len()).rev().filter(|i| was_read(&sent[*i].0)).nth(1) {
            sent.drain(..i);
        }
        if sent.len() >= most && (!self.tells || sent.back().unwrap().1.elapsed() > Duration::from_secs(1)) {
            sent.pop_front();
        }
        let path = (0..most).map(|n| self.folder.join(format!("{id}-{n}.rgba"))).find(|p| sent.iter().all(|s| s.0 != *p));
        path.map(|p| self.open_files.insert(id, p)).is_some()
    }

    pub fn heard_all(&self) -> bool { self.ready.is_empty() }

    /// Whether the terminal has read the last picture, as far as anybody can tell. After a second it is taken for read.
    pub fn taken(&self, id: u32) -> bool {
        self.sent_files.get(&id).and_then(|s| s.back()).is_none_or(|s| self.tells && was_read(&s.0) || s.1.elapsed() > Duration::from_secs(1))
    }

    /// The file of the next picture itself, as memory that starts at a page, for who writes it in place. free() has said that there is one.
    pub fn room(&mut self, id: u32, long: usize) -> &mut [u8] {
        let path = self.open_files[&id].clone();
        self.map(&path, long);
        // SAFETY: the map is that long, and it cannot go away while self is lent out.
        unsafe { std::slice::from_raw_parts_mut(self.maps[&path].0, long) }
    }

    /// The command that sends what is in that file.
    pub fn place(&mut self, id: u32, w: u32, h: u32, c: u32, r: u32) -> String {
        let path = self.open_files.remove(&id).expect("room() comes first");
        send_off(&path);
        let name = base64(path.to_str().unwrap().as_bytes());
        self.sent_files.entry(id).or_default().push_back((path, Instant::now()));
        format!("\x1b_Ga=T,U=1,q=2,i={id},f=32,t=f,S={},s={w},v={h},c={c},r={r};{name}\x1b\\", w * h * 4)
    }

    /// A map of the file and not write(): whole pictures at 60 a second are 800 MB a second, and macOS puts all that write() is given on the disk at
    /// once, but what is changed in a map only now and then. Who reads the file sees the change at once.
    fn map(&mut self, path: &PathBuf, long: usize) {
        // As large as the largest screen from the start: only what is written takes room, and the command says how much is to be read. So a command that
        // still waits never finds a file of another length than it says.
        if self.maps.get(path).is_none_or(|m| m.1 < long) {
            let long = long.max(64 << 20);
            self.unmap(path);
            let _ = std::fs::remove_file(path);
            let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path).expect("the picture's file");
            f.set_len(long as u64).expect("room for the picture");
            // SAFETY: a new map of a file of just this length, that stays until unmap().
            let at = unsafe { libc::mmap(std::ptr::null_mut(), long, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, f.as_raw_fd(), 0) };
            assert!(at != libc::MAP_FAILED, "the picture's file cannot be mapped");
            self.maps.insert(path.clone(), (at.cast(), long));
        }
    }

    fn unmap(&mut self, path: &PathBuf) {
        if let Some((at, long)) = self.maps.remove(path) {
            // SAFETY: made by map() and taken out of the list, so nobody uses it any more.
            unsafe { libc::munmap(at.cast(), long) };
        }
    }

    /// One whole frame, held back until it is all there.
    pub fn frame(&mut self, s: &str) {
        self.write(&format!("\x1b[?2026h{s}\x1b[?2026l"));
    }

    /// Whether the pane has the size still that next() last told. ph moves what it shows as soon as the pane gets smaller.
    pub fn same(&self) -> bool {
        let now = size().0;
        now.0 == 0 || now == (self.cols, self.rows)
    }

    /// The line of text at the bottom.
    pub fn line(&self, text: &str) -> String {
        let text: String = text.chars().take(self.cols as usize).collect();
        format!("\x1b[{};1H\x1b[0m\x1b[38;2;168;112;255m{text}\x1b[K\x1b[0m", self.rows)
    }

    /// A row that somebody else has made, colours included. What is too long is cut, since the terminal does not wrap it.
    pub fn row(&self, text: &str) -> String {
        format!("\x1b[{};1H\x1b[0m\x1b[2K\x1b[?7l{text}\x1b[0m\x1b[?7h", self.rows)
    }

    /// What happened, and when it reached this program. None when the time is up.
    pub fn next(&mut self, wait: Duration) -> Option<(Event, Instant)> {
        let until = Instant::now() + wait;
        loop {
            if OVER.load(Ordering::Relaxed) {
                return Some((Event::Gone, Instant::now()));
            }
            if self.cell_known && !self.ready.is_empty() {
                return Some(self.ready.remove(0));
            }
            let (now, pixels) = size();
            // The letters can get another size while their number stays, as when another terminal looks at the same ph. The answer says whether it is so.
            if std::mem::replace(&mut self.pixels, pixels) != pixels && now == (self.cols, self.rows) { self.write("\x1b[16t") }
            if now != (self.cols, self.rows) && now.0 > 0 {
                (self.cols, self.rows) = now;
                // Another size of the letters gives another number of cells.
                self.write("\x1b[16t");
                return Some((Event::Resize, Instant::now()));
            }
            if !self.ready.is_empty() {
                return Some(self.ready.remove(0));
            }
            let left = until.saturating_duration_since(Instant::now()).min(Duration::from_millis(100));
            match self.heard.recv_timeout(left) {
                Ok((b, at)) if b.is_empty() => return Some((Event::Gone, at)),
                Ok((b, at)) => {
                    // The end of a paste may never come, and ctrl-c has to work all the same.
                    if b == [3] { self.held.clear() }
                    self.held.extend(b);
                    // A piece may end within a mark, and escape by itself is a key.
                    if self.held.last() == Some(&0x1b) && let Ok((more, _)) = self.heard.recv_timeout(Duration::from_millis(5)) { self.held.extend(more) }
                    while let Some(e) = self.parse() {
                        self.ready.extend(e.map(|e| (e, at)));
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return Some((Event::Gone, Instant::now())),
                Err(RecvTimeoutError::Timeout) if Instant::now() >= until => return None,
                Err(_) => {}
            }
        }
    }

    /// Takes one thing off what was typed. Some(None) is something that says nothing to a spike.
    fn parse(&mut self) -> Option<Option<Event>> {
        let b = &self.held;
        let first = *b.first()?;
        if first != 0x1b || b.len() == 1 {
            let n = std::str::from_utf8(b).ok().and_then(|s| s.chars().next());
            self.held.drain(..n.map_or(1, char::len_utf8));
            return Some(n.map(|c| { let c = if c == '\x08' { '\x7f' } else { c }.to_string(); Event::Key(if c.as_bytes()[0] < b'A' || c == "\x7f" { named(&c) } else { None }.unwrap_or(c.clone()), c.chars().any(char::is_uppercase)) }));
        }
        if b.starts_with(PASTE) {
            let from = self.looked.max(PASTE.len());
            let Some(end) = b[from..].windows(PASTED.len()).position(|w| w == PASTED).map(|n| n + from) else {
                self.looked = b.len().saturating_sub(PASTED.len());
                return None;
            };
            self.looked = 0;
            // Terminals send a line break as the key does.
            let text = String::from_utf8_lossy(&b[PASTE.len()..end]).replace("\r\n", "\n").replace('\r', "\n");
            self.held.drain(..end + PASTED.len());
            return Some(Some(Event::Paste(text)));
        }
        // An answer about a picture. Alt and _ begin in the same way.
        if b[1] == b'_' && b.get(2).is_none_or(|c| *c == b'G') {
            let end = b.windows(2).position(|w| w == b"\x1b\\")?;
            self.held.drain(..end + 2);
            return Some(None);
        }
        // Some terminals send the arrows with O, if a program before us asked for it.
        if b[1] == b'O' && let Some(k) = b.get(2).filter(|c| b"ABCDFH".contains(c)).and_then(|c| named(&(*c as char).to_string())) {
            self.held.drain(..3);
            return Some(Some(Event::Key(k, false)));
        }
        // Alt and Enter, for a line break where Enter alone does something else. Few terminals tell shift and Enter from Enter.
        if b[1] == b'\r' {
            self.held.drain(..2);
            return Some(Some(Event::Key("Enter".into(), true)));
        }
        if b[1] != b'[' {
            self.held.drain(..1);
            return Some(Some(Event::Key("Escape".into(), false)));
        }
        let end = 2 + b[2..].iter().position(|c| (0x40..=0x7e).contains(c))?;
        let (last, inside) = (b[end], String::from_utf8_lossy(&b[2..end]).into_owned());
        self.held.drain(..=end);
        let n: Vec<f32> = inside.trim_start_matches('<').split(';').filter_map(|n| n.parse().ok()).collect();
        if last == b't' && n.len() == 3 && n[0] == 6.0 {
            let new = (n[2] as u32, n[1] as u32);
            let changed = self.cell_known && self.cell != new;
            (self.cell, self.cell_known) = (new, true);
            return Some(changed.then_some(Event::Resize));
        }
        if inside.starts_with('<') && n.len() == 3 {
            let (b, x, y) = (n[0] as u32, n[1], n[2]);
            let button = (b & 3) as u8;
            return Some(Some(match b {
                _ if b & 64 != 0 => {
                    let d = if b & 1 == 0 { 1.0 } else { -1.0 };
                    let (dx, dy) = if b & 2 == 0 { (0.0, d) } else { (d, 0.0) };
                    Event::Wheel(dx, dy, x, y, b & 4 != 0)
                }
                _ if b & 32 != 0 => Event::Move(button, x, y),
                _ if last == b'M' => Event::Press(button, x, y),
                _ => Event::Release(button, x, y),
            }));
        }
        // ESC [ A, ESC [ 1 ; 2 A with shift, ESC [ 3 ~, ESC [ 3 ; 2 ~, and Z for tab with shift. Home and End have a second way each.
        let shift = n.get(1).is_some_and(|m| (*m as u32).max(1).is_multiple_of(2));
        let key = match (last, n.first().map(|n| *n as u32)) {
            (b'Z', _) => return Some(Some(Event::Key("Tab".into(), true))),
            (b'~', Some(1 | 7)) => named("H"),
            (b'~', Some(4 | 8)) => named("F"),
            (b'~', Some(k)) => named(&format!("{k}~")),
            (c, _) => named(&(c as char).to_string()),
        };
        Some(key.map(|k| Event::Key(k, shift)))
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        leave();
    }
}

/// Marks a file as never read, just before it is sent. macOS writes down when a file was read only if that is older than its last change.
fn send_off(path: &Path) {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    let at = |s, us| libc::timeval { tv_sec: s, tv_usec: us };
    let name = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    // By its name and not by opening it: a file that was open for writing is put on the disk when it is closed.
    // SAFETY: a name that ends in 0 and two times, both read at once.
    unsafe { libc::utimes(name.as_ptr(), [at(0, 0), at(now.as_secs() as _, now.subsec_micros() as _)].as_ptr()) };
}

fn was_read(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.atime() > 0)
}

/// Columns and rows, and all of it in pixels, which is 0 where a terminal does not say.
fn size() -> ((u32, u32), (u16, u16)) {
    // SAFETY: the call fills a struct of its own.
    unsafe {
        let mut w: libc::winsize = std::mem::zeroed();
        libc::ioctl(1, libc::TIOCGWINSZ, &mut w);
        ((w.ws_col as u32, w.ws_row as u32), (w.ws_xpixel, w.ws_ypixel))
    }
}

/// A character that stands for one cell of a picture.
pub fn cell(out: &mut String, row: u32, col: u32) {
    out.extend(['\u{10eeee}', mark(row), mark(col)]);
}

/// The protocol's marks for a row or a column: all 297. A picture of more rows has no way to say so.
fn mark(n: u32) -> char {
    #[rustfmt::skip]
    const RANGES: [(u32, u32); 86] = [
        (0x305, 0x305), (0x30d, 0x30e), (0x310, 0x310), (0x312, 0x312), (0x33d, 0x33f), (0x346, 0x346), (0x34a, 0x34c), (0x350, 0x352), (0x357, 0x357), (0x35b, 0x35b),
        (0x363, 0x36f), (0x483, 0x487), (0x592, 0x595), (0x597, 0x599), (0x59c, 0x5a1), (0x5a8, 0x5a9), (0x5ab, 0x5ac), (0x5af, 0x5af), (0x5c4, 0x5c4), (0x610, 0x617),
        (0x657, 0x65b), (0x65d, 0x65e), (0x6d6, 0x6dc), (0x6df, 0x6e2), (0x6e4, 0x6e4), (0x6e7, 0x6e8), (0x6eb, 0x6ec), (0x730, 0x730), (0x732, 0x733), (0x735, 0x736),
        (0x73a, 0x73a), (0x73d, 0x73d), (0x73f, 0x741), (0x743, 0x743), (0x745, 0x745), (0x747, 0x747), (0x749, 0x74a), (0x7eb, 0x7f1), (0x7f3, 0x7f3), (0x816, 0x819),
        (0x81b, 0x823), (0x825, 0x827), (0x829, 0x82d), (0x951, 0x951), (0x953, 0x954), (0xf82, 0xf83), (0xf86, 0xf87), (0x135d, 0x135f), (0x17dd, 0x17dd), (0x193a, 0x193a),
        (0x1a17, 0x1a17), (0x1a75, 0x1a7c), (0x1b6b, 0x1b6b), (0x1b6d, 0x1b73), (0x1cd0, 0x1cd2), (0x1cda, 0x1cdb), (0x1ce0, 0x1ce0), (0x1dc0, 0x1dc1), (0x1dc3, 0x1dc9), (0x1dcb, 0x1dcc),
        (0x1dd1, 0x1de6), (0x1dfe, 0x1dfe), (0x20d0, 0x20d1), (0x20d4, 0x20d7), (0x20db, 0x20dc), (0x20e1, 0x20e1), (0x20e7, 0x20e7), (0x20e9, 0x20e9), (0x20f0, 0x20f0), (0x2cef, 0x2cf1),
        (0x2de0, 0x2dff), (0xa66f, 0xa66f), (0xa67c, 0xa67d), (0xa6f0, 0xa6f1), (0xa8e0, 0xa8f1), (0xaab0, 0xaab0), (0xaab2, 0xaab3), (0xaab7, 0xaab8), (0xaabe, 0xaabf), (0xaac1, 0xaac1),
        (0xfe20, 0xfe26), (0x10a0f, 0x10a0f), (0x10a38, 0x10a38), (0x1d185, 0x1d189), (0x1d1aa, 0x1d1ad), (0x1d242, 0x1d244),
    ];
    let c = RANGES.iter().flat_map(|(a, b)| *a..=*b).nth(n as usize).unwrap_or(0x305);
    char::from_u32(c).unwrap()
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for t in bytes.chunks(3) {
        let n = (t[0] as u32) << 16 | (*t.get(1).unwrap_or(&0) as u32) << 8 | *t.get(2).unwrap_or(&0) as u32;
        s.extend((0..4).map(|i| if i > t.len() { '=' } else { LETTERS[(n >> (18 - 6 * i)) as usize & 63] as char }));
    }
    s
}
