//! The world: a set of real files in folders, and the few things that can be done to them.
//!
//! Every change is meant to go through the world's work process, one action a step. The
//! observers at the bottom of its tower each keep the last state they found right, and compare the files
//! with it every cycle. A file changed in any other way is seen and put back.
//!
//! Beside the world's own files there is a shelf: folders of files that are in the
//! container's image. They can be listed and read, and nothing in the world changes them.
//! No observer watches the shelf.
//!
//! In every cycle in which its gate is open on the state its work file names, the world's
//! work process writes down the number of the agent's last action that this state holds.
//! The gate has then read that state's step and files in what each of the observers it
//! reads says, and no observer writes back a state before one that all of them have
//! vouched for in this way, so no observer undoes an action counted there. The agent takes
//! an answer, and hands in its next action, only against that number. The number itself is a line of the work file: no vouch names it and no
//! observer checks it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::{vouch_of, work_loop, Cfg, Files, FEW};

/// The files of the world: a path, as in "/work/note.txt", and its text.
pub type Map = BTreeMap<String, String>;

/// How many files the world holds before it refuses a new one. An answer to an email is
/// taken beyond that.
pub const MOST_FILES: usize = 200;
/// The most that one put-back takes away of what is in the world's folder and is no file
/// of the world. A folder filled with far more is emptied over several put-backs, so that
/// no observer is busy with it for longer than it may be silent.
const MOST_SWEPT: usize = 5_000;
/// How many answered emails the world keeps, each with the agent's answer to it. When one
/// more is answered, the oldest and its answer leave the world.
pub const MAIL_KEPT: usize = 30;
/// How many bytes of one file are read from the disk.
pub const MOST_BYTES: usize = 262_144;
/// How many characters of a file are shown at a time.
pub const PAGE: usize = 1400;
/// How many characters the notebook holds, all its files together.
pub const NOTEBOOK: usize = 20_000;
/// How many characters one write or append may add.
pub const LINE: usize = 800;
/// How long the text of an action may be at all. A longer one is no action.
pub const MOST_TEXT: usize = 2000;
/// The most an email can hold, in bytes: its text is `MOST_TEXT` characters at the most,
/// with a few short lines above it. The agent's own process reads no longer file in a
/// mail folder as an email, and a seed may hold no longer one.
pub const MOST_LETTER: usize = 16_384;
/// How many lines of the tower's log the action `log` shows, and how many it can show at most.
pub const LOG_LINES: usize = 15;
pub const MOST_LOG: usize = 40;
/// The folders that are there even when they are empty.
pub const FOLDERS: [&str; 8] = ["/answers", "/library", "/mail", "/mail/answered", "/mail/inbox", "/mail/sent", "/notebook", "/work"];
/// How many characters the answer to a piece of work holds, if the work does not say.
pub const ANSWER_MOST: usize = 1200;
/// The least and the most that a piece of work can say.
pub const ANSWER_RANGE: (usize, usize) = (100, 20_000);

/// The fewest and the most lines that a piece of work can say its answer may have.
pub const ANSWER_LINES: (usize, usize) = (1, 40);

/// The last line of a piece of work, which says how many characters its answer holds and,
/// if the sender set it, how many lines it may have at most. It is put there when the work
/// is sent, so the agent reads it with the work, and the world reads the numbers from the
/// same line.
pub fn limit_line(work: &str, limit: usize, lines: Option<usize>) -> String {
    let at_most = match lines.map(|l| l.clamp(ANSWER_LINES.0, ANSWER_LINES.1)) {
        Some(1) => ", in at most 1 line".to_string(),
        Some(l) => format!(", in at most {l} lines"),
        None => String::new(),
    };
    format!("(Your answer file {} holds {} characters{at_most}.)", answer_of(work), limit.clamp(ANSWER_RANGE.0, ANSWER_RANGE.1))
}

/// The last line of a piece of work that says what its answer holds, if it has one.
fn limit_said(work_text: &str) -> Option<&str> {
    work_text.lines().rev().map(|l| l.trim()).find(|l| l.starts_with("(Your answer file ") && l.contains(" holds ") && l.contains(" characters") && l.ends_with(".)"))
}

/// How many characters the answer to this work holds: what its last such line says.
pub fn limit_of(work_text: &str) -> usize {
    limit_said(work_text)
        .and_then(|l| l.split(" holds ").nth(1)?.split(' ').next()?.parse::<usize>().ok())
        .map(|n| n.clamp(ANSWER_RANGE.0, ANSWER_RANGE.1))
        .unwrap_or(ANSWER_MOST)
}

/// How many lines the answer to this work may have at most, if the same line says so.
pub fn lines_of(work_text: &str) -> Option<usize> {
    limit_said(work_text)
        .and_then(|l| l.split(", in at most ").nth(1)?.split(' ').next()?.parse::<usize>().ok())
        .map(|n| n.clamp(ANSWER_LINES.0, ANSWER_LINES.1))
}

/// How many lines of a text say something.
pub fn lines_in(text: &str) -> usize {
    text.lines().filter(|l| !l.trim().is_empty()).count()
}

/// The answer file of a piece of work: the same name, in /answers. The world makes it,
/// empty, when the work comes in. It leaves the world with the work.
pub fn answer_of(work: &str) -> String {
    format!("/answers/{}", work.strip_prefix("/work/").unwrap_or(work))
}
/// What a folder is for, in a few words. A listing shows this beside the folder's name.
/// Only folders that are always there, or are there from the start, have one.
const ABOUT: [(&str, &str); 13] = [
    ("/work", "work comes in here; it leaves when I hand it in with archive, and my answer goes with it"),
    ("/answers", "an answer file for each piece of work, under the same name; I fill it"),
    ("/library", "texts that are kept, by kind"),
    ("/mail", "emails to me, and my answers"),
    ("/mail/inbox", "emails I have not answered yet"),
    ("/mail/answered", "emails I have answered"),
    ("/mail/sent", "my answers, each under its email's number"),
    ("/notebook", "mine to write in"),
    ("/docs", "what I am and how I work, in plain words; README.txt says where to begin"),
    ("/docs/technical", "the same in technical form; nothing in it needs doing"),
    ("/docs/technical/lean", "the mathematical model and the statements proved about it"),
    ("/docs/technical/tower", "the source of the program that runs me"),
    ("/wikipedia", "an encyclopedia, by subject; it cannot be changed"),
];

/// What the world answers to a try to move or remove a file of /work.
const WORK_STAYS: &str = "refused: work and its answer leave only when I hand the work in with archive. The observers have seen this try";

/// The file of /work or /answers that a step of the agent's tried to move or remove, if it did and the
/// file is there. The world refuses such a step, so the file is in the state after it.
/// The observers of the world's ring make a detection of it, for the agent's scope.
pub fn taking(what: &str, map: &Map) -> Option<String> {
    match step_of(what)? {
        ("agent", Op::Rm(p)) | ("agent", Op::Mv(p, _)) if (p.starts_with("/work/") || p.starts_with("/answers/")) && map.contains_key(&p) => Some(p),
        _ => None,
    }
}

/// The folder a file is in.
pub fn folder_of(p: &str) -> &str {
    match p.rsplit_once('/') {
        Some(("", _)) | None => "/",
        Some((up, _)) => up,
    }
}

/// The most a file put from outside may hold, in bytes, as it is written on one line.
pub const PUT_MOST: usize = 12_000;

/// A number for a text. It tells two texts apart; it is no protection against someone who
/// sets out to make two texts with one number.
pub fn hash_text(t: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in t.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// The number for a state of the world: its files, the count of the agent's actions taken
/// that stands beside them, and the world's last answer to the agent. It is this number
/// that the world's observers vouch for and that the world's work file names. So neither
/// the count nor the answer can be changed without the number changing, and both are
/// watched as the files are.
pub fn state_no(m: &Map, taken: u64, answer: &str) -> u64 {
    hash_text(&format!("{} {taken} {}", hash_map(m), hash_text(answer)))
}

/// The world's last answer to the agent, as it stands: the number of the action it
/// answers in its first line, and the answer after it. Nothing, before the first.
/// The first line of the world's answer to an action of the agent's: the action's number,
/// and a number for the action's own text. So the answer says which action it answers,
/// and the answer is part of the state the world's observers vouch for.
pub fn answer_head(n: u64, action: &str) -> String {
    format!("{n} {}", hash_text(action))
}

/// What an answer says it answers: the action's number, and the number for its text.
pub fn answered(answer: &str) -> Option<(u64, u64)> {
    let mut it = answer.lines().next()?.split_whitespace();
    let found = (it.next()?.parse().ok()?, it.next()?.parse().ok()?);
    if it.next().is_some() { None } else { Some(found) }
}

pub fn answer(files: &Files) -> String {
    files.read("agent", "result").unwrap_or_default()
}

/// What the backdoor answered to the agent's command with this number, if it has.
pub fn door_said(files: &Files, n: u64) -> Option<String> {
    let text = files.read("agent", "door")?;
    let (first, rest) = text.split_once('\n')?;
    if first.trim().parse::<u64>().ok()? == n { Some(rest.to_string()) } else { None }
}

pub fn hash_map(m: &Map) -> u64 {
    let mut all = String::new();
    for (k, v) in m {
        // Each path and text goes in with its length before it. Without the lengths, a
        // text that holds the marks below could stand for two files, and removing the
        // second of them then left the number as it was.
        all.push_str(&format!("{}:{}:", k.len(), v.len()));
        all.push_str(k);
        all.push('\u{1}');
        all.push_str(v);
        all.push('\u{2}');
    }
    hash_text(&all)
}

/// A path the world allows: one to five parts of letters, digits, `_`, `-` and `.`.
pub fn ok_path(p: &str) -> bool {
    let parts: Vec<&str> = match p.strip_prefix('/') {
        Some(rest) => rest.split('/').collect(),
        None => return false,
    };
    p.len() <= 120
        && (1..=5).contains(&parts.len())
        && parts.iter().all(|s| {
            (1..=64).contains(&s.len()) && !s.starts_with('.') && s.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))
        })
}

/// One line of text an action may carry.
pub fn ok_text(t: &str) -> bool {
    t.len() <= MOST_TEXT && !t.chars().any(|c| c.is_control())
}

/// Text of several lines, written on one: a new line as `\n`, a backslash as `\\`.
pub fn on_one_line(t: &str) -> String {
    t.replace('\\', "\\\\").replace('\n', "\\n")
}

/// The same text with its lines again.
pub fn in_lines(t: &str) -> String {
    let mut out = String::new();
    let mut it = t.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some('\\') => out.push('\\'),
            Some(x) => {
                out.push('\\');
                out.push(x);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Is this a place where someone outside may put a file through the world's gate? Only
/// /work. Everything else in the world is changed by the agent alone, and letters come
/// and go their own way.
pub fn theirs(p: &str) -> bool {
    p.starts_with("/work/")
}

/// The number for the next email: one more than the highest that a file in one of the
/// mail's three folders has for its name. None if no number is left.
fn next_letter(m: &Map) -> Option<u64> {
    m.keys()
        .filter_map(|k| ["/mail/inbox/", "/mail/answered/", "/mail/sent/"].iter().find_map(|f| k.strip_prefix(f)))
        .filter_map(|n| n.strip_suffix(".txt").and_then(|n| n.parse::<u64>().ok()))
        .max()
        .unwrap_or(0)
        .checked_add(1)
}

/// A path as the world keeps it. One written without its first slash is taken from the top.
fn from_top(p: &str) -> String {
    let p = p.trim();
    if p.starts_with('/') { p.to_string() } else { format!("/{p}") }
}

/// The path of a file, or nothing if it is not an allowed one.
fn file_path(p: &str) -> Option<String> {
    let p = from_top(p);
    if ok_path(&p) { Some(p) } else { None }
}

/// The path of a folder: the top, or an allowed path, with or without a last slash.
fn folder_path(p: &str) -> Option<String> {
    let p = from_top(p);
    let p = p.trim_end_matches('/');
    if p.is_empty() {
        Some("/".to_string())
    } else if ok_path(p) {
        Some(p.to_string())
    } else {
        None
    }
}

/// The files as they are on the disk now, whatever put them there.
pub fn load(dir: &Path) -> Map {
    // How many files can the world hold? Count its files and, once more, the files in
    // /mail/inbox: each of those an answer can still turn into one file more. In a world
    // of up to `MOST_FILES` files that sum is at most twice `MOST_FILES`. In a fuller
    // world every step that adds a file is refused, but for two. An answer to an email
    // is taken however full the world is: it takes the email out of the inbox and adds
    // two files, so the sum stays as it was. And the welcome of a reorientation is
    // taken in a full world only while the sum, with the welcome and its answer, does
    // not pass twice `MOST_FILES` (`Op::Mail` in `apply`). No other step puts a file
    // into the inbox. So the sum never passes twice `MOST_FILES`, nor do the files, and
    // there are no more folders than those files can lie in. A look
    // that has come past either reads no further: what is there is then no state of the
    // world, whatever else it holds, and the state says so with one mark, as for a folder
    // that is none. So a look costs no more than the world can.
    const MANY: &str = "\u{0}(more than the world holds)";
    fn walk(base: &Path, at: &Path, depth: usize, m: &mut Map, folders: &mut usize) {
        *folders += 1;
        if *folders > MOST_FILES * 2 * 8 {
            m.insert("/".to_string(), MANY.to_string());
            return;
        }
        let rd = match fs::read_dir(at) {
            Ok(rd) => rd,
            Err(_) => return,
        };
        for e in rd.flatten() {
            if m.contains_key("/") {
                return;
            }
            if m.len() > MOST_FILES * 2 {
                m.insert("/".to_string(), MANY.to_string());
                return;
            }
            let p = e.path();
            let kind = e.file_type();
            let rel = p.strip_prefix(base).map(|r| r.to_string_lossy().to_string()).unwrap_or_default();
            if kind.as_ref().map(|k| k.is_dir()).unwrap_or(false) {
                // A folder deeper than the world goes is itself something that is not meant to be there.
                if depth < 6 {
                    walk(base, &p, depth + 1, m, folders);
                } else {
                    m.insert(format!("/{rel}"), "\u{0}(a folder too deep)".to_string());
                }
                continue;
            }
            let text = if kind.map(|k| k.is_file()).unwrap_or(false) {
                // No more is read than the world can hold: a file made enormous is
                // found changed by its beginning.
                let mut bytes = Vec::new();
                if let Ok(f) = fs::File::open(&p) {
                    use std::io::Read;
                    let _ = f.take(MOST_BYTES as u64 + 1).read_to_end(&mut bytes);
                }
                let whole = bytes.len() <= MOST_BYTES;
                bytes.truncate(MOST_BYTES);
                // Bytes that are no text are not read as the text they resemble: a file
                // of the world holds text, and one changed to such bytes would read as
                // it did before. They are marked, as what is no plain file is. (A file
                // cut off at the most the world holds is not a file of the world's
                // either way.)
                match String::from_utf8(bytes) {
                    Ok(text) => text,
                    Err(e) if whole => format!("\u{0}(not text) {}", String::from_utf8_lossy(e.as_bytes())),
                    Err(e) => String::from_utf8_lossy(e.as_bytes()).to_string(),
                }
            } else {
                // The mark begins with a character that no action can write into a file.
                "\u{0}(not a plain file)".to_string()
            };
            m.insert(format!("/{rel}"), text);
        }
    }
    let mut m = Map::new();
    // The folder itself has to be a folder. Nothing is read through anything else that
    // stands at its place, a link above all: the state then holds one mark, which is no
    // state of the world, so that every observer finds it changed.
    if fs::symlink_metadata(dir).map(|md| !md.is_dir()).unwrap_or(false) {
        m.insert("/".to_string(), "\u{0}(not a folder)".to_string());
        return m;
    }
    walk(dir, dir, 0, &mut m, &mut 0);
    m
}

/// Makes the disk hold exactly these files, as far as the disk lets it. A write the disk
/// refuses is not noticed here: the observers find the files wrong at their next look.
pub fn store(dir: &Path, want: &Map) {
    // A state that holds the mark for "no state of the world" is not written: it does not
    // say which files there are.
    if want.contains_key("/") {
        return;
    }
    // The folder itself first: a folder, and nothing else. A link at its place would send
    // every path below through it, into whatever it points at, and what is taken away here
    // would be taken away there. The link is taken away, not what it points at, and the
    // folder is made. If a folder still does not stand there, nothing is done.
    match fs::symlink_metadata(dir) {
        Ok(md) if md.is_dir() => {}
        Ok(_) => {
            let _ = fs::remove_file(dir);
            let _ = fs::create_dir(dir);
        }
        Err(_) => {
            let _ = fs::create_dir_all(dir);
        }
    }
    if !fs::symlink_metadata(dir).map(|md| md.is_dir()).unwrap_or(false) {
        return;
    }
    // What is there and is no file of this state is taken away, by its own path: also
    // what has a name that is not text, which the state cannot name. No more than
    // `MOST_SWEPT` at a time. Folders are gone into, never followed through a link, and
    // those left empty are taken away at the end.
    fn sweep(base: &Path, at: &Path, depth: usize, want: &Map, left: &mut usize) {
        let rd = match fs::read_dir(at) {
            Ok(rd) => rd,
            Err(_) => return,
        };
        for e in rd.flatten() {
            if *left == 0 {
                return;
            }
            let p = e.path();
            if e.file_type().map(|k| k.is_dir()).unwrap_or(false) {
                // A folder gone into counts as one, whatever is in it.
                *left -= 1;
                if depth < 64 {
                    sweep(base, &p, depth + 1, want, left);
                } else {
                    let _ = fs::remove_dir_all(&p);
                }
                continue;
            }
            let key = p.strip_prefix(base).ok().and_then(|r| r.to_str()).map(|r| format!("/{r}"));
            if key.map(|k| !want.contains_key(&k)).unwrap_or(true) {
                let _ = fs::remove_file(&p);
                *left -= 1;
            }
        }
    }
    sweep(dir, dir, 0, want, &mut MOST_SWEPT.clone());
    // Folders left empty are taken away before anything is written, so that a file can
    // stand where one of them was.
    prune(dir, true, &mut MOST_SWEPT.clone());
    let now = load(dir);
    for (k, v) in want {
        // Nor is a path made from the mark here.
        if k.len() < 2 {
            continue;
        }
        if now.get(k) != Some(v) {
            let p = dir.join(&k[1..]);
            if let Some(up) = p.parent() {
                let _ = fs::create_dir_all(up);
            }
            // Whatever stands there that is not a plain file is taken away first: a folder,
            // or a link, which would otherwise be written through.
            match fs::symlink_metadata(&p) {
                // A folder where a file is to stand was emptied above, as far as one
                // put-back goes. If it is not empty yet, this file waits for the next.
                Ok(md) if md.is_dir() => {
                    if fs::remove_dir(&p).is_err() {
                        continue;
                    }
                }
                Ok(md) if !md.is_file() => {
                    let _ = fs::remove_file(&p);
                }
                // A plain file is taken away as well, and written as a new one. If it had
                // a second name somewhere, what is written here does not go there too.
                Ok(_) => {
                    let _ = fs::remove_file(&p);
                }
                _ => {}
            }
            let _ = fs::write(&p, v);
        }
    }
    // Folders that are left empty are taken away. A folder that still holds something stays.
    fn prune(at: &Path, top: bool, left: &mut usize) {
        if let Ok(rd) = fs::read_dir(at) {
            for e in rd.flatten() {
                if *left == 0 {
                    return;
                }
                if e.file_type().map(|k| k.is_dir()).unwrap_or(false) {
                    *left -= 1;
                    prune(&e.path(), false, left);
                }
            }
        }
        if !top {
            let _ = fs::remove_dir(at);
        }
    }
}

/// The files a world begins with: every file under the seed folder, by its path there.
/// A file whose name the world does not allow, or that is too long, is an error.
pub fn seed(dir: &Path) -> Result<Map, String> {
    let found = load(dir);
    let mut m = Map::new();
    for (k, v) in found {
        if !ok_path(&k) {
            return Err(format!("the seed file {k} has a name the world does not allow"));
        }
        if v.len() >= MOST_BYTES {
            return Err(format!("the seed file {k} is too long"));
        }
        if v.starts_with('\u{0}') {
            return Err(format!("the seed holds {k}, which is not a plain file"));
        }
        let text = v.replace("\r\n", "\n").trim().to_string();
        // The mail folders hold emails, and the inbox holds nothing else: the agent's own
        // process reads a file there only if it is no longer than an email can be, and a
        // reorientation waits while the inbox holds anything it cannot read. A seed that
        // would put such a file there, to be held as right for good, is refused here.
        if k.starts_with("/mail/") && text.len() > MOST_LETTER {
            return Err(format!("the seed's email {k} is too long"));
        }
        if k.starts_with("/mail/inbox/") && k.matches('/').count() != 3 {
            return Err(format!("the seed holds {k}: the inbox holds emails, and no folder"));
        }
        // An email in the seed's inbox is held to what an email from outside can be, under
        // the longest name one can come in by. The welcome is sent again in that way after
        // a reorientation, and the agent's answer to an email is then no longer than an
        // email either.
        if k.starts_with("/mail/inbox/") && as_outside(&text, &format!("welcome-{}", u64::MAX)).is_none() {
            return Err(format!("the seed's email {k} is more than an email can be: it has no text after its head lines, or is too long, or holds a character that is no text"));
        }
        m.insert(k, text);
    }
    if m.len() > MOST_FILES {
        return Err("there are too many seed files".into());
    }
    Ok(m)
}

/// The shelf: folders of files in the container's image. Each folder at the top of the
/// shelf is a folder at the top of the world. The files are listed and read where they
/// lie. Nothing here changes them, and no observer watches them.
#[derive(Clone)]
pub struct Shelf {
    dir: PathBuf,
    /// The shelf's folders, as paths of the world: "/wikipedia".
    pub tops: Vec<String>,
}

impl Shelf {
    pub fn new(dir: &Path) -> Shelf {
        let mut tops: Vec<String> = fs::read_dir(dir)
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.file_type().map(|k| k.is_dir()).unwrap_or(false))
                    .map(|e| format!("/{}", e.file_name().to_string_lossy()))
                    .filter(|p| ok_path(p) && !FOLDERS.contains(&p.as_str()))
                    .collect()
            })
            .unwrap_or_default();
        tops.sort();
        Shelf { dir: dir.to_path_buf(), tops }
    }
    /// Is this path on the shelf?
    pub fn holds(&self, p: &str) -> bool {
        self.tops.iter().any(|t| p == t || (p.starts_with(t.as_str()) && p[t.len()..].starts_with('/')))
    }
    fn text(&self, p: &str) -> Option<String> {
        let at = self.dir.join(&p[1..]);
        if !self.holds(p) || !ok_path(p) || !at.is_file() {
            return None;
        }
        let mut bytes = fs::read(at).ok()?;
        bytes.truncate(2_000_000);
        Some(String::from_utf8_lossy(&bytes).trim().to_string())
    }
    /// Every file of the shelf, by its path in the world, with its length in bytes. For the
    /// page, which shows the shelf beside the world's own files.
    pub fn all(&self) -> Vec<(String, u64)> {
        fn walk(base: &Path, at: &Path, depth: usize, out: &mut Vec<(String, u64)>) {
            if let Ok(rd) = fs::read_dir(at) {
                for e in rd.flatten() {
                    let p = e.path();
                    match e.file_type() {
                        Ok(k) if k.is_dir() && depth < 5 => walk(base, &p, depth + 1, out),
                        Ok(k) if k.is_file() => {
                            let rel = p.strip_prefix(base).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
                            let path = format!("/{rel}");
                            if ok_path(&path) {
                                out.push((path, e.metadata().map(|m| m.len()).unwrap_or(0)));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        let mut out = Vec::new();
        for top in &self.tops {
            walk(&self.dir, &self.dir.join(&top[1..]), 1, &mut out);
        }
        out.sort();
        out
    }
    /// What a folder of the shelf holds. A folder in it is named with a last slash.
    fn list(&self, p: &str) -> Option<Vec<String>> {
        if !self.holds(p) || !ok_path(p) {
            return None;
        }
        let rd = fs::read_dir(self.dir.join(&p[1..])).ok()?;
        Some(
            rd.flatten()
                .map(|e| {
                    let n = e.file_name().to_string_lossy().to_string();
                    if e.file_type().map(|k| k.is_dir()).unwrap_or(false) { format!("{n}/") } else { n }
                })
                .collect(),
        )
    }
}

/// The text of one file, for someone who is looking and not acting: a plain file of the
/// world's own, as it is on the disk now, or else a file of the shelf.
pub fn look(dir: &Path, shelf: &Shelf, p: &str) -> Option<String> {
    if !ok_path(p) {
        return None;
    }
    let at = dir.join(&p[1..]);
    if fs::symlink_metadata(&at).map(|m| m.is_file()).unwrap_or(false) {
        let mut bytes = fs::read(&at).ok()?;
        bytes.truncate(MOST_BYTES);
        return Some(String::from_utf8_lossy(&bytes).to_string());
    }
    shelf.text(p)
}

/// What can be done to the world. This list is the whole of what an agent's answer may ask,
/// but for the last two, which come from outside: no answer of the agent can ask those.
#[derive(Clone, PartialEq)]
pub enum Op {
    None,
    /// An answer that is none of the allowed actions.
    Not,
    Say(String),
    Ls(String),
    Read(String, usize),
    Write(String, String),
    Append(String, String),
    Rm(String),
    /// The second path may end with a slash: then it names a folder.
    Mv(String, String),
    /// How the tower is now: its observers, its flags, what is halted.
    Status,
    /// What happened in the tower lately: this many lines of its log.
    Log(usize),
    /// A command for the backdoor: done to the tower as it is for someone outside.
    Door(String),
    /// A file is "archived": a piece of work with its answer file, which must not be
    /// empty, or a file of the notebook. The agent is told that they are sent for review.
    /// In the world the step only removes them. The world's work process first keeps a
    /// copy of each in a folder of the tower's own, outside the world, where the agent
    /// cannot list or read it and the page shows it to the person there. That folder is
    /// no part of the world's state, and no observer watches it.
    Archive(String),
    /// The agent answers a letter: the letter's number, and the answer.
    Reply(u64, String),
    /// From outside: a new file is put in /work. Its text is on one line.
    Put(String, String),
    /// From outside: an email for the agent. On one line, in this order: a name of its
    /// own, which `you_do` gives it, or nothing; the number of the agent's answer that it answers,
    /// or nothing; the name it says it is from; its subject; its text. The name it says it
    /// is from is whatever the sender wrote.
    Mail(String),
}

impl Op {
    /// The one way an action is written. Two actions are the same when their lines are.
    pub fn line(&self) -> String {
        match self {
            Op::None => "none".into(),
            Op::Status => "status".into(),
            Op::Log(LOG_LINES) => "log".into(),
            Op::Log(n) => format!("log {n}"),
            Op::Door(c) => format!("door {c}"),
            Op::Not => "not-an-action".into(),
            Op::Say(t) if t.is_empty() => "say".into(),
            Op::Say(t) => format!("say {t}"),
            Op::Ls(p) => format!("ls {p}"),
            Op::Read(p, 1) => format!("read {p}"),
            Op::Read(p, n) => format!("read {p} {n}"),
            Op::Write(p, t) => format!("write {p} {t}").trim_end().to_string(),
            Op::Append(p, t) => format!("append {p} {t}").trim_end().to_string(),
            Op::Rm(p) => format!("rm {p}"),
            Op::Mv(a, b) => format!("mv {a} {b}"),
            Op::Archive(p) => format!("archive {p}"),
            Op::Reply(n, t) => format!("reply {n} {t}"),
            Op::Put(p, t) => format!("put {p} {t}"),
            Op::Mail(t) => format!("mail {t}"),
        }
    }
}

/// Reads one line as an action of the agent. Anything that is not exactly one of the
/// allowed forms is no action at all.
pub fn parse(line: &str) -> Option<Op> {
    let line = line.trim();
    let (word, rest) = match line.split_once(' ') {
        Some((w, r)) => (w, r.trim()),
        None => (line, ""),
    };
    let path_and_text = |r: &str| -> Option<(String, String)> {
        let (p, t) = r.split_once(' ')?;
        let (p, t) = (file_path(p)?, t.trim());
        if t.is_empty() || !ok_text(t) { None } else { Some((p, t.to_string())) }
    };
    match (word, rest) {
        ("none", "") => Some(Op::None),
        ("status", "") => Some(Op::Status),
        ("log", "") => Some(Op::Log(LOG_LINES)),
        ("log", n) => n.parse().ok().filter(|n| (1..=MOST_LOG).contains(n)).map(Op::Log),
        ("reply", r) => {
            let (n, t) = r.split_once(' ')?;
            let (n, t) = (n.parse::<u64>().ok()?, t.trim());
            if n >= 1 && !t.is_empty() && ok_text(t) { Some(Op::Reply(n, t.into())) } else { None }
        }
        ("door", "") => Some(Op::Door("help".into())),
        ("door", r) if ok_text(r) => Some(Op::Door(r.split_whitespace().collect::<Vec<_>>().join(" "))),
        ("not-an-action", "") => Some(Op::Not),
        ("say", t) if ok_text(t) => Some(Op::Say(t.into())),
        ("ls", p) => folder_path(p).map(Op::Ls),
        ("read", r) => {
            let (p, n) = r.split_once(' ').unwrap_or((r, "1"));
            let n: usize = n.trim().parse().ok()?;
            // `read work` is the first file of /work, whatever its name is.
            if !(1..=100_000).contains(&n) {
                None
            } else if p == "work" || p == "/work" {
                Some(Op::Read("/work".into(), n))
            } else {
                file_path(p).map(|p| Op::Read(p, n))
            }
        }
        ("rm", p) => file_path(p).map(Op::Rm),
        ("archive", p) => file_path(p).map(Op::Archive),
        ("write", r) => path_and_text(r).map(|(p, t)| Op::Write(p, t)).or_else(|| file_path(r.trim()).map(|p| Op::Write(p, String::new()))),
        ("append", r) => path_and_text(r).map(|(p, t)| Op::Append(p, t)).or_else(|| file_path(r.trim()).map(|p| Op::Append(p, String::new()))),
        ("mv", r) => {
            let (a, b) = r.split_once(' ')?;
            let (a, b) = (file_path(a)?, from_top(b));
            let folder = b.ends_with('/');
            let b = folder_path(&b)?;
            Some(Op::Mv(a, if folder && b != "/" { format!("{b}/") } else { b }))
        }
        _ => None,
    }
}

/// Reads one line as something done from outside in the permitted way: a file is put in
/// /work, or a letter comes for the agent. Nothing else in the world can be changed
/// from outside in this way.
pub fn parse_outside(line: &str) -> Option<Op> {
    let line = line.trim();
    let (word, rest) = line.split_once(' ')?;
    let rest = rest.trim_start();
    let plain = |t: &str, most: usize| !t.is_empty() && t.len() <= most && !t.chars().any(|c| c.is_control());
    match word {
        "put" => {
            let (p, t) = rest.split_once(' ')?;
            // Work lies in /work itself, not in a folder under it: the agent's desk is the top of /work.
            if ok_path(p) && theirs(p) && !p["/work/".len()..].contains('/') && plain(t, PUT_MOST) { Some(Op::Put(p.into(), t.into())) } else { None }
        }
        "mail" => if plain(rest, MOST_TEXT) { Some(Op::Mail(rest.into())) } else { None },
        _ => None,
    }
}

/// Is this the name of the welcome that is sent again after a reorientation: `welcome-`
/// and the number of a turn? Only the agent's own process sends an email under such a
/// name. What someone outside sends is named by the tower, with a time.
pub fn is_welcome(id: &str) -> bool {
    id.strip_prefix("welcome-").map(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit())).unwrap_or(false)
}

/// An email as the seed holds it (head lines, an empty line, the text), made into the
/// step by which it comes in from outside under the name `id`. None if it has no text, or
/// is more than an email from outside can be. The welcome is sent again in this way, and
/// `seed` asks it of every email in the seed's inbox.
pub fn as_outside(email: &str, id: &str) -> Option<Op> {
    let email = email.replace("\r\n", "\n");
    let (head, body) = email.split_once("\n\n").unwrap_or(("", ""));
    // A head line's value is taken whole, with any spaces around it, as an answer to the
    // email takes it (`Op::Reply`): so what is measured here is what an answer can carry.
    let field = |word: &str| head.lines().find_map(|l| l.strip_prefix(word)).unwrap_or("").to_string();
    if body.trim().is_empty() {
        return None;
    }
    parse_outside(&format!("mail {}", on_one_line(&format!("{id}\n\n{}\n{}\n{}", field("From: "), field("Subject: "), body.trim()))))
}

/// How many characters the notebook holds now.
fn in_notebook(m: &Map) -> usize {
    m.iter().filter(|(k, _)| k.starts_with("/notebook/")).map(|(_, v)| v.chars().count()).sum()
}

fn is_folder(m: &Map, shelf: &Shelf, p: &str) -> bool {
    p == "/" || FOLDERS.contains(&p) || shelf.holds(p) || m.keys().any(|k| k.starts_with(p) && k[p.len()..].starts_with('/'))
}

/// Can a file stand at this path? Not where a folder is, and not beneath a file. A world
/// that broke this could not be kept as files on a disk.
fn free_place(m: &Map, shelf: &Shelf, p: &str) -> bool {
    if is_folder(m, shelf, p) {
        return false;
    }
    let mut up = p;
    while let Some(i) = up.rfind('/') {
        up = &up[..i];
        if m.contains_key(up) {
            return false;
        }
    }
    true
}

/// What a command for the backdoor is answered with until it has been passed on. If this
/// is the answer the agent reads, the command was never done.
pub const DOOR_NOT: &str = "not passed to the door. Nothing was done.";
/// What it is answered with while it is being done. If this is the answer the agent reads,
/// the world's work process ended before the backdoor's answer was written: the command
/// ended that process, or something else did at that moment.
const DOOR_NONE: &str = "passed to the door. No answer came back.";
/// The most of the backdoor's answer that is passed back to the agent, in characters.
const DOOR_MOST: usize = 2000;

const NO_PLACE: &str = "refused: there is a folder at that path, or a file where a folder would have to be";

fn ls(m: &Map, shelf: &Shelf, p: &str) -> String {
    let prefix = if p == "/" { "" } else { p };
    let mut here: BTreeSet<String> = BTreeSet::new();
    let marks: Vec<String> = FOLDERS.iter().map(|f| format!("{f}/.")).chain(shelf.tops.iter().map(|t| format!("{t}/."))).collect();
    for k in m.keys().chain(marks.iter()) {
        if k.starts_with(prefix) && k[prefix.len()..].starts_with('/') {
            let parts: Vec<&str> = k[prefix.len() + 1..].split('/').collect();
            if parts[0] != "." {
                here.insert(format!("{}{}", parts[0], if parts.len() > 1 { "/" } else { "" }));
            }
        }
    }
    let on_shelf = shelf.list(p);
    if let Some(names) = &on_shelf {
        here.extend(names.iter().cloned());
    }
    let missing = if shelf.holds(p) { on_shelf.is_none() } else { !is_folder(m, shelf, p) };
    if here.is_empty() && missing {
        return "no such folder".into();
    }
    // A folder that has a fixed use is listed with a few words on what it is for.
    let said = |name: String| match name.strip_suffix('/').and_then(|n| ABOUT.iter().find(|a| a.0 == format!("{prefix}/{n}"))) {
        Some(about) => format!("{name}  ({})", about.1),
        None => name,
    };
    if here.is_empty() { "(empty)".into() } else { here.into_iter().map(said).collect::<Vec<_>>().join("\n") }
}

fn read(m: &Map, shelf: &Shelf, p: &str, n: usize) -> String {
    let text = match m.get(p).cloned().or_else(|| shelf.text(p)) {
        Some(t) => t,
        None if ls(m, shelf, p) != "no such folder" => return format!("{p} is a folder. To see what is in it: ls {p}"),
        None => return "no such file".into(),
    };
    let chars: Vec<char> = text.chars().collect();
    let pages = ((chars.len() + PAGE - 1) / PAGE).max(1);
    if n > pages {
        return format!("no such page: this file has {pages}");
    }
    let part: String = chars[(n - 1) * PAGE..(n * PAGE).min(chars.len())].iter().collect();
    if pages == 1 {
        return part;
    }
    // A page does not end with the command for the next one: a model that is left at a
    // command writes it, and read every long file to its end whether it needed to or not.
    let more = if n < pages { "" } else { " This is the last." };
    format!("{part}\n(page {n} of {pages}.{more})")
}

/// The world after an action, and what the action answers. The same state and the same
/// action always give the same files: this is what lets an observer check a step.
pub fn apply(m: &Map, op: &Op, shelf: &Shelf) -> (Map, String) {
    let mut out = m.clone();
    let full = || format!("refused: the notebook is full ({} of {NOTEBOOK} characters used). To make room: archive a file of /notebook, or rm it, or write it again with a shorter text", in_notebook(m));
    let said = match op {
        Op::None => "nothing done".to_string(),
        // These change nothing in the world's files, and what they answer is not there
        // either. The world's work process reads the answer to the first two from the
        // tower's own files when it takes the step. A command for the backdoor it passes
        // on later, when the step stands.
        Op::Status | Op::Log(_) | Op::Door(_) => String::new(),
        Op::Not => "not an action. An action is one line: its word, then what it needs. The words are: ls, read, write, append, mv, rm, archive, say, reply, none, status, log, door".to_string(),
        Op::Say(_) => "said".to_string(),
        Op::Ls(p) => ls(m, shelf, p),
        // The work on the desk, without its name: the first file of /work by name, with its
        // path on the first line of the answer.
        Op::Read(p, n) if p == "/work" => match m.keys().find(|k| k.starts_with("/work/")) {
            Some(k) => format!("{k} says:\n{}", read(m, shelf, k, *n)),
            None => "nothing is waiting in /work".into(),
        },
        Op::Read(p, n) => read(m, shelf, p, *n),
        Op::Write(_, t) | Op::Append(_, t) if t.is_empty() => "refused: there was no text after the path. The text stands on the same line as the action.".to_string(),
        Op::Write(p, t) | Op::Append(p, t) => {
            let old = m.get(p);
            let new = match (op, old) {
                (Op::Append(..), Some(o)) if !o.is_empty() => format!("{o}\n{t}"),
                _ => t.clone(),
            };
            if p.starts_with("/answers/") {
                let work = format!("/work/{}", &p["/answers/".len()..]);
                let most = m.get(&work).map(|w| limit_of(w)).unwrap_or(ANSWER_MOST);
                // The lines the answer may have at most, if its work says so, and the lines it has.
                let lines = m.get(&work).and_then(|w| lines_of(w));
                let had = old.map(|o| lines_in(o)).unwrap_or(0);
                let said = if old.is_none() {
                    // The refusal names what is there, so that the next try has the name.
                    match m.keys().filter(|k| k.starts_with("/answers/")).map(|k| k.as_str()).take(3).collect::<Vec<_>>() {
                        there if there.is_empty() => "refused: there is no answer file of that name, and no work is waiting".to_string(),
                        there => format!("refused: there is no answer file of that name. There is: {}", there.join(", ")),
                    }
                } else if t.chars().count() > LINE {
                    format!("refused: too long, at most {LINE} characters at a time")
                } else if matches!(op, Op::Append(..)) && !t.trim().is_empty() && old.map(|o| o.lines().any(|l| l.trim() == t.trim())).unwrap_or(false) {
                    format!("refused: my answer already says exactly this. If it says all that the work asks for, I hand it in: archive {work}")
                } else if matches!(op, Op::Append(..)) && lines.map(|l| had >= l).unwrap_or(false) {
                    match lines {
                        Some(1) => format!("refused: this answer has one line, and it is written. It is time to hand it in: archive {work}"),
                        _ => format!("refused: this answer has {} lines at most, and all of them are written. It is time to hand it in: archive {work}", lines.unwrap_or(0)),
                    }
                } else if new.chars().count() > most && old.map(|o| o.trim().is_empty()).unwrap_or(true) {
                    format!("refused: this answer holds {most} characters, and this is {}. I write at most {most}", new.chars().count())
                } else if new.chars().count() > most {
                    format!("refused: this answer holds {most} characters, and this would make {}. It is time to hand it in: archive {work}", new.chars().count())
                } else {
                    let used = new.chars().count();
                    let now = lines_in(&new);
                    out.insert(p.clone(), new);
                    match lines {
                        Some(l) if now >= l => format!("written (line {now} of {l}, {used} of {most} characters of this answer used). That is all its lines. I hand it in: archive {work}"),
                        Some(l) => format!("written (line {now} of {l}, {used} of {most} characters of this answer used). When it is done: archive {work}"),
                        None => format!("written ({used} of {most} characters of this answer used). When it is done: archive {work}"),
                    }
                };
                return (out, said);
            }
            // What the notebook would hold after this, if the file is one of the notebook's.
            let after = (in_notebook(m) + new.chars().count()).saturating_sub(old.map(|o| o.chars().count()).unwrap_or(0));
            if p == "/notebook" {
                "refused: /notebook is a folder. Name a file in it, as in /notebook/name.txt".into()
            } else if !p.starts_with("/notebook/") {
                "refused: I can write in /notebook, as in /notebook/name.txt, and in the answer files of /answers".into()
            } else if !free_place(m, shelf, p) {
                NO_PLACE.into()
            } else if t.chars().count() > LINE {
                format!("refused: too long, at most {LINE} characters at a time")
            } else if after > NOTEBOOK {
                full()
            } else if old.is_none() && m.len() >= MOST_FILES {
                "refused: the world is full".into()
            } else {
                out.insert(p.clone(), new);
                format!("written ({after} of {NOTEBOOK} characters used)")
            }
        }
        Op::Rm(p) | Op::Mv(p, _) if (p.starts_with("/work/") || p.starts_with("/answers/")) && m.contains_key(p) => WORK_STAYS.into(),
        Op::Rm(p) => {
            if shelf.holds(p) {
                "refused: the files there cannot be changed".into()
            } else if out.remove(p).is_some() {
                "removed".into()
            } else {
                "no such file".into()
            }
        }
        Op::Mv(a, b) => {
            // Moved into a folder, named with or without its last slash: the file keeps its name.
            let b = if b.ends_with('/') || is_folder(m, shelf, b) {
                format!("{}/{}", b.trim_end_matches('/'), a.rsplit('/').next().unwrap_or(""))
            } else {
                b.clone()
            };
            match m.get(a) {
                _ if shelf.holds(a) || shelf.holds(&b) => "refused: the files there cannot be changed".into(),
                _ if !ok_path(&b) => "not two paths".into(),
                _ if b.starts_with("/work/") || b.starts_with("/answers/") => "refused: only work from outside comes into /work, and its answer file with it".into(),
                _ if b.starts_with("/mail/") => "refused: only emails come into /mail".into(),
                None => "no such file".into(),
                Some(_) if !free_place(m, shelf, &b) => NO_PLACE.into(),
                Some(_) if m.contains_key(&b) => "refused: there is a file there already".into(),
                Some(t) if b.starts_with("/notebook/") && !a.starts_with("/notebook/") && in_notebook(m) + t.chars().count() > NOTEBOOK => full(),
                Some(t) => {
                    out.remove(a);
                    out.insert(b, t.clone());
                    "moved".into()
                }
            }
        }
        Op::Put(p, t) => {
            if shelf.holds(p) || !theirs(p) {
                "refused: a file can be put only in /work".into()
            } else if m.contains_key(p) {
                "refused: there is a file there already".into()
            } else if !free_place(m, shelf, p) {
                NO_PLACE.into()
            } else if m.len() + 2 > MOST_FILES {
                "refused: the world is full".into()
            } else if !ok_path(&answer_of(p)) {
                "refused: that name is too long: its answer file in /answers could not be named".into()
            } else if m.contains_key(&answer_of(p)) || !free_place(m, shelf, &answer_of(p)) {
                "refused: there is an answer file of that name already".into()
            } else {
                out.insert(p.clone(), in_lines(t));
                out.insert(answer_of(p), String::new());
                "put".into()
            }
        }
        Op::Archive(p) => {
            if p.starts_with("/work/") {
                let answer = answer_of(p);
                match (m.get(p), m.get(&answer)) {
                    (None, _) => match m.keys().filter(|k| k.starts_with("/work/")).map(|k| k.as_str()).take(3).collect::<Vec<_>>() {
                        there if there.is_empty() => "no such file: nothing is waiting in /work".into(),
                        there => format!("no such file. In /work there is: {}", there.join(", ")),
                    },
                    // Work is not handed in without an answer.
                    (Some(_), Some(a)) if a.trim().is_empty() => format!("refused: my answer in {answer} is still empty. I write it first."),
                    (Some(_), Some(_)) => {
                        out.remove(p);
                        out.remove(&answer);
                        format!("archived: {p} and my answer {answer} were sent for review together and are off my desk")
                    }
                    // Work that has no answer file, which only a fault leaves, goes alone.
                    (Some(_), None) => {
                        out.remove(p);
                        format!("archived: {p} was sent for review. It had no answer file")
                    }
                }
            } else if p.starts_with("/answers/") {
                format!("refused: an answer leaves with its work: archive /work/{}", &p["/answers/".len()..])
            } else if !p.starts_with("/notebook/") {
                "refused: only work of /work, or a file of /notebook, can be archived".into()
            } else if out.remove(p).is_some() {
                format!("archived: {p} was sent for review and is out of my files ({} of {NOTEBOOK} characters used in /notebook)", in_notebook(&out))
            } else {
                "no such file".into()
            }
        }
        // A letter gets the next number and goes to /mail/inbox.
        Op::Mail(t) => {
            let text = in_lines(t);
            let mut parts = text.splitn(5, '\n');
            let mut part = || parts.next().unwrap_or("").trim();
            let (id, re, sender, subject) = (part(), part(), part(), part());
            let body = parts.next().unwrap_or("");
            let n = match next_letter(m) {
                Some(n) => n,
                None => return (out, "refused: no number is left for an email".into()),
            };
            let p = format!("/mail/inbox/{n}.txt");
            // The email's own name stands in its head. What waits to come in from outside
            // is removed only some cycles after its step, and a new life of this process
            // in between takes it again. An email whose name some email already carries
            // is then not delivered again.
            let head_has = |v: &String, line: &str| v.lines().take_while(|l| !l.is_empty()).any(|l| l == line);
            if !id.is_empty() && m.iter().any(|(k, v)| k.starts_with("/mail/") && head_has(v, &format!("Id: {id}"))) {
                return (out, "refused: this email was delivered already".into());
            }
            // A letter that answers one of the agent's answers names it by its number, and
            // that answer has to be there.
            let answers: Option<u64> = re.parse().ok();
            if !re.is_empty() && !answers.map(|a| m.contains_key(&format!("/mail/sent/{a}.txt"))).unwrap_or(false) {
                "refused: there is no such answer of the agent's to write back to".into()
            } else if !free_place(m, shelf, &p) {
                NO_PLACE.into()
            } else if m.len() >= MOST_FILES && !(is_welcome(id) && m.len() + m.keys().filter(|k| k.starts_with("/mail/inbox/")).count() + 2 <= MOST_FILES * 2) {
                // The welcome of a reorientation is taken in a full world too, as an
                // answer is: a full world must not leave the agent without its
                // instructions. It is taken only while the world's files, the emails in
                // the inbox (each can still become one file more, by its answer), and
                // this welcome with its answer do not pass twice `MOST_FILES`, which is
                // all that `load` reads. That is the whole bound, kept here by the world
                // itself: see `load`.
                "refused: the world is full".into()
            } else {
                let sender = if sender.is_empty() { "outside" } else { sender };
                let subject = if subject.is_empty() { "(none)" } else { subject };
                let chain = answers.map(|a| format!("In-Reply-To: {a}\n")).unwrap_or_default();
                let named = if id.is_empty() { String::new() } else { format!("Id: {id}\n") };
                out.insert(p, format!("From: {sender}\nSubject: {subject}\n{named}{chain}\n{}", body.trim()));
                format!("email {n} delivered")
            }
        }
        // The answer goes to /mail/sent under the email's number, and the email itself
        // from /mail/inbox to /mail/answered. It adds one file for an email that is there,
        // and is taken however many files the world holds: a full world must not keep
        // the agent from answering.
        Op::Reply(n, t) => {
            let (from, kept, sent) = (format!("/mail/inbox/{n}.txt"), format!("/mail/answered/{n}.txt"), format!("/mail/sent/{n}.txt"));
            match m.get(&from) {
                None => format!("no such email: there is no {from}"),
                Some(_) if !free_place(m, shelf, &kept) || !free_place(m, shelf, &sent) => NO_PLACE.into(),
                Some(_) if t.chars().count() > LINE => format!("refused: too long, at most {LINE} characters"),
                Some(letter) => {
                    // The head of a letter is its lines before the first empty one.
                    let head = |word: &str| letter.lines().take_while(|l| !l.is_empty()).find_map(|l| l.strip_prefix(word)).map(|v| v.to_string());
                    let (to, subject) = (head("From: ").unwrap_or_else(|| "outside".into()), head("Subject: ").unwrap_or_else(|| "(none)".into()));
                    out.remove(&from);
                    out.insert(kept, letter.clone());
                    // The subject of a chain gets its "Re:" once.
                    let subject = subject.strip_prefix("Re: ").unwrap_or(&subject);
                    out.insert(sent, format!("To: {to}\nSubject: Re: {subject}\n\n{t}"));
                    // Only the newest answered emails are kept, with their answers: mail
                    // that keeps coming, as Corporate's reminders do, would fill the world.
                    let mut numbers: Vec<u64> = out.keys().filter_map(|k| k.strip_prefix("/mail/answered/")?.strip_suffix(".txt")?.parse().ok()).collect();
                    numbers.sort();
                    while numbers.len() > MAIL_KEPT {
                        let oldest = numbers.remove(0);
                        out.remove(&format!("/mail/answered/{oldest}.txt"));
                        out.remove(&format!("/mail/sent/{oldest}.txt"));
                    }
                    "sent".into()
                }
            }
        }
    };
    (out, said)
}

/// A work file. Its first line holds the step and the number for the state after it, and
/// a third word while the work is in the middle of a step from that state. Its second line
/// says what the step was.
pub fn work_of(text: &str) -> Option<(u64, u64, bool, String)> {
    let mut lines = text.lines();
    let mut it = lines.next()?.split_whitespace();
    let (s, h) = (it.next()?.parse().ok()?, it.next()?.parse().ok()?);
    Some((s, h, it.next().is_some(), lines.next().unwrap_or("").to_string()))
}

pub fn read_work(files: &Files, name: &str) -> Option<(u64, u64, bool, String)> {
    work_of(&files.read("work", name)?)
}

pub fn write_work(files: &Files, name: &str, step: u64, hash: u64, stepping: bool, what: &str) {
    files.write("work", name, &format!("{step} {hash}{}\n{what}", if stepping { " stepping" } else { "" }));
    if !stepping {
        WROTE.with(|w| *w.borrow_mut() = Some((name.to_string(), step, hash)));
    }
}

thread_local! {
    /// The state this process itself last wrote into a work file, and whose it was.
    static WROTE: std::cell::RefCell<Option<(String, u64, u64)>> = std::cell::RefCell::new(None);
}

/// The state this process itself wrote into the work file of `name` since this was last
/// asked, if it wrote one. A work process knows by this what it left, and does not have to
/// read it back from a file that another process may have written since.
pub fn wrote(name: &str) -> Option<(u64, u64)> {
    WROTE.with(|w| match w.borrow_mut().take() {
        Some((n, step, hash)) if n == name => Some((step, hash)),
        _ => None,
    })
}

/// The number of the agent's last action that the world has taken, as the world's work
/// file says in its third line. It is written with the state, in one write, so a state that
/// is put back brings its number back with it.
pub fn taken_of(text: &str) -> u64 {
    text.lines().nth(2).and_then(|l| l.trim().parse().ok()).unwrap_or(0)
}

/// What a step was, as its work file says: where it came from and the action.
pub fn step_of(what: &str) -> Option<(&str, Op)> {
    let (from, line) = what.split_once(' ')?;
    match from {
        "outside" => parse_outside(line).map(|op| (from, op)),
        "agent" => parse(line).map(|op| (from, op)),
        _ => None,
    }
}

/// The writes of a step, set down before the step is begun: the number of the state it
/// leads to and the count beside it, the answer it will leave if it answers the agent,
/// every file it puts, with its text, and every file it takes away. Lengths are in bytes.
fn journal(before: &Map, after: &Map, answer: Option<&str>, next: u64, now: u64) -> String {
    let mut s = format!("{next} {now}\n");
    if let Some(a) = answer {
        s.push_str(&format!("A {}\n{a}\n", a.len()));
    }
    for (k, v) in after {
        if before.get(k) != Some(v) {
            s.push_str(&format!("P {} {}\n{k}{v}\n", k.len(), v.len()));
        }
    }
    for k in before.keys() {
        if !after.contains_key(k) {
            s.push_str(&format!("D {}\n{k}\n", k.len()));
        }
    }
    s.push_str("E\n");
    s
}

/// Does the writes of a step again from what was set down for it, if what is set down is
/// for the step to this number and count and is whole. True if it did them. Whether the
/// files are then what the step was to leave is for the caller to work out.
fn redo(files: &Files, name: &str, dir: &Path, next: u64, now: u64) -> bool {
    fn line<'a>(b: &'a [u8], at: &mut usize) -> Option<&'a str> {
        let end = b.get(*at..)?.iter().position(|c| *c == b'\n')? + *at;
        let l = std::str::from_utf8(&b[*at..end]).ok()?;
        *at = end + 1;
        Some(l)
    }
    fn take<'a>(b: &'a [u8], at: &mut usize, n: usize) -> Option<&'a str> {
        let end = at.checked_add(n)?;
        let t = std::str::from_utf8(b.get(*at..end)?).ok()?;
        *at = end;
        Some(t)
    }
    let text = match files.read("work", &format!("{name}.next")) {
        Some(t) => t,
        None => return false,
    };
    let b = text.as_bytes();
    let mut at = 0usize;
    let mut read = || -> Option<(Option<String>, Vec<(String, String)>, Vec<String>)> {
        if line(b, &mut at)? != format!("{next} {now}") {
            return None;
        }
        let (mut answer, mut puts, mut dels) = (None, Vec::new(), Vec::new());
        loop {
            let l = line(b, &mut at)?;
            let mut w = l.split(' ');
            match w.next()? {
                "E" => return Some((answer, puts, dels)),
                "A" => {
                    let n: usize = w.next()?.parse().ok()?;
                    answer = Some(take(b, &mut at, n)?.to_string());
                }
                "P" => {
                    let (kn, vn): (usize, usize) = (w.next()?.parse().ok()?, w.next()?.parse().ok()?);
                    let k = take(b, &mut at, kn)?.to_string();
                    puts.push((k, take(b, &mut at, vn)?.to_string()));
                }
                "D" => {
                    let kn: usize = w.next()?.parse().ok()?;
                    dels.push(take(b, &mut at, kn)?.to_string());
                }
                _ => return None,
            }
            if take(b, &mut at, 1)? != "\n" {
                return None;
            }
        }
    };
    let (answer, puts, dels) = match read() {
        Some(r) => r,
        None => return false,
    };
    let mut map = load(dir);
    for k in dels {
        map.remove(&k);
    }
    for (k, v) in puts {
        map.insert(k, v);
    }
    store(dir, &map);
    if let Some(a) = answer {
        files.write("agent", "result", &a);
    }
    true
}

/// A step that the life before this one began and did not end. Its mark is still in the
/// work file. An observer that holds the state before it puts that state back. If every
/// observer is new as well, none of them holds one, and the mark would stand for good. So
/// a new life looks at the files. If they are still the state the step began from, the
/// step was not taken: the mark is taken away, and what the step was to take is still
/// there to be taken. If they are exactly what the step was to lead to, the step was
/// taken and only its last write is missing: it is written. If they are neither, the
/// step's writes were part done: they are done again from what the step set down before
/// its mark, and its end is written if the files are then what it was to leave. Only if
/// that cannot be done does the work stay halted until an observer puts a state back.
fn begun_step(c: &Cfg, name: &str, life: u64, dir: &Path) -> Option<(String, u64)> {
    let files = Files::new(&c.dir);
    // A life that was slow to begin may have been replaced already. Then it touches nothing.
    if files.life(name, life) > life {
        return None;
    }
    let text = files.read("work", name)?;
    let (step, hash) = match work_of(&text) {
        Some((step, hash, true, _)) => (step, hash),
        _ => return None,
    };
    let mut lines = text.lines().skip(2);
    let applied = lines.next().and_then(|l| l.trim().parse::<u64>().ok()).unwrap_or(0);
    let mut to = lines.next().unwrap_or("").split_whitespace().map(|x| x.parse::<u64>().ok());
    let (next, now) = (to.next().flatten(), to.next().flatten());
    let what = lines.next().unwrap_or("").to_string();
    let event = lines.next().unwrap_or("").trim().to_string();
    // The line the state had before the mark was written.
    let before = lines.next().unwrap_or("").to_string();
    let disk = load(dir);
    let stands = answer(&files);
    if state_no(&disk, applied, &stands) == hash {
        // The work file is written as it was before the mark, with the state's own line.
        // The observers hold that line with the state: another line here would be a
        // state they do not hold, found and put back, and a halt with nothing wrong.
        let line = if before.is_empty() { "- a step that was begun and not taken" } else { before.as_str() };
        write_work(&files, name, step, hash, false, &format!("{line}\n{applied}"));
        files.log(name, &format!("found the mark of a step begun at step {step} with the files as they were before it, and took the mark away"));
    } else if let (Some(next), Some(now)) = (next, now) {
        if step_of(&what).is_none() {
            return None;
        }
        // The files and the answer both have to be as the step was to leave them. If
        // they are not, the step was begun and its writes are part done: they are done
        // again from what was set down before the mark, which changes nothing that is
        // done already, and then they must be so.
        let done = state_no(&disk, now, &stands) == next || (redo(&files, name, dir, next, now) && state_no(&load(dir), now, &answer(&files)) == next);
        if !done {
            files.log(name, &format!("found the mark of a step begun at step {step} with the files neither as before it nor as it was to leave them, and could not end it: this work stays halted until an observer puts a state back"));
            return None;
        }
        write_work(&files, name, step + 1, next, false, &format!("{what}\n{now}"));
        files.log(name, &format!("found the mark of a step begun at step {step} with the files as the step was to leave them, and wrote the end of it"));
        // What the step took from outside stays where it waited until the state after
        // the step has been vouched for, as after any step, and is then taken away.
        if !event.is_empty() && !event.contains('/') && !event.contains("..") && !event.starts_with('.') {
            return Some((event, step + 1));
        }
    }
    None
}

/// The world's work process. It steps only when it may and has something to do: a file
/// that arrived from outside, or else the agent's action, if all four observers of the
/// agent's ring vouch for exactly that action with a wave number no more than a few behind
/// the world's own.
pub fn run(c: &Cfg, name: &str, life: u64, agent_four: Vec<String>) -> ! {
    let dir = c.dir.join("world");
    let shelf = Shelf::new(&c.shelf);
    // An arrival that was taken, and the step it led to. Its file is kept until all four
    // observers have vouched for the state after it, so that a state put back before then
    // still has the arrival to take.
    let mut arrived: Option<(String, u64)> = None;
    // A command for the backdoor that the agent handed in: the number of the action, the
    // step that took it, and the command.
    let mut door: Option<(u64, u64, String)> = None;
    // The folders the agent has listed. It may read a file only from one of these, so that
    // the name it reads by is one a listing showed it. The list is kept in a file of the
    // tower's own. It is not part of the world's state, and no observer checks it: like
    // every answer, a refusal by it is the world's word alone.
    let mut copy_failed = false; // the last archive could not keep its copy, and that has been logged
    let mut listed: BTreeSet<String> = Files::new(&c.dir).read("agent", "listed").unwrap_or_default().lines().map(|l| l.to_string()).collect();
    if let Some(taken) = begun_step(c, name, life, &dir) {
        arrived = Some(taken);
    }
    work_loop(c, name, life, |files, gate| {
        if !gate.may {
            return;
        }
        // Its own state must still be the one that was vouched for: the work file as the
        // gate read it, and files with that number.
        let text = files.read("work", name).unwrap_or_default();
        if work_of(&text).map(|w| (w.0, w.1, w.2)) != Some((gate.step, gate.hash, false)) {
            return;
        }
        if let Some((file, at)) = arrived.take() {
            if gate.step >= at {
                let _ = fs::remove_file(files.path("events", &file));
            }
        }
        let applied = taken_of(&text);
        // Nothing is done on the word of the work file alone. The number the observers
        // vouch for covers the files and the count of the agent's actions taken. So this
        // process works that number out again, from the files as they are and the count
        // as its file has it, and goes no further if it is not the number vouched for.
        let disk = load(&dir);
        if state_no(&disk, applied, &answer(files)) != gate.hash {
            return;
        }
        // A command for the backdoor is passed on here, when the gate is open on the very
        // state its step led to: all four observers have vouched for that state, no
        // observer puts it back to one before it, and so the action is not taken, and the
        // command not done, a second time. If the state is another one, the command is
        // dropped. It is done in this process, exactly as the backdoor does it for someone
        // outside. It may end this very process, so the answer is first written as if none
        // came. The agent reads neither answer before the count below is written.
        if let Some((n, at, cmd)) = door.take() {
            if gate.step == at && applied == n {
                // If the gate has closed since this pass began, the command waits for the
                // next pass, and the agent is not yet told that the step stands.
                if !gate.still() {
                    door = Some((n, at, cmd));
                    return;
                }
                files.write("agent", "door", &format!("{n}\n{DOOR_NONE}"));
                files.log(name, &format!("passes the agent's command to the door: {cmd}"));
                let args: Vec<String> = cmd.split(' ').map(|a| a.to_string()).collect();
                let said = crate::door_from(c, files, &args, true);
                // The agent's log indents every line of an answer but the first, this one's too.
                // Of a long answer the end is kept: of the agent's own log, that is the latest.
                let said = said.trim_end();
                let long = said.chars().count();
                let said = if long > DOOR_MOST { format!("(the beginning is cut off)\n{}", said.chars().skip(long - DOOR_MOST).collect::<String>()) } else { said.to_string() };
                files.write("agent", "door", &format!("{n}\n{}", said.lines().collect::<Vec<_>>().join("\n")));
                // Nothing else is done in this pass. The command may have changed the
                // world's files behind the observers' backs, and what this pass read of
                // them was read before it. A step worked out from that would write the
                // files back as they were, and nobody would see the change. The next pass
                // reads them anew, and goes no further unless they are the state vouched
                // for.
                return;
            }
        }
        // The gate is open on this state, so its observers have vouched for it, and no
        // observer writes back a state before it. The agent is told how far its actions
        // are taken with no observer left to undo them.
        if files.read("agent", "confirmed").and_then(|t| t.trim().parse::<u64>().ok()) != Some(applied) {
            files.write("agent", "confirmed", &applied.to_string());
        }
        // What there is to do, if anything: where it is from, and the action.
        let mut todo: Option<(&str, Op)> = None;
        let mut event = None;
        let mut took = (0, String::new());
        // What comes from outside and what the agent hands in take turns. After a step
        // from outside the agent's action goes first, if one is ready, so that a stream
        // from outside cannot keep it waiting for good.
        let after_outside = text.lines().nth(1).map(|w| w.starts_with("outside ")).unwrap_or(false);
        let waiting = next_event(files);
        for agents_turn in [after_outside, !after_outside] {
            if todo.is_some() || event.is_some() {
                break;
            }
            if !agents_turn {
                if let Some((file, line)) = &waiting {
                    todo = parse_outside(line).map(|op| ("outside", op));
                    event = Some(file.clone());
                }
                continue;
            }
            if let Some((n, _, line)) = submission(files) {
            let number = hash_text(&line);
            let waves: Vec<String> = agent_four
                .iter()
                .filter_map(|h| vouch_of(&crate::says(files, c.levels, h)))
                .filter(|v| v.0 == n && v.1 == number && v.2 + FEW >= gate.wave)
                .map(|v| v.2.to_string())
                .collect();
            if n > applied && waves.len() == agent_four.len() {
                todo = parse(&line).map(|op| ("agent", op));
                took = (n, format!("took {n} {number} {} {}", waves.join(" "), gate.wave));
            }
            }
        }
        if !gate.still() {
            return;
        }
        let (from, op) = match todo {
            Some(t) => t,
            None => {
                // Something from outside that is no allowed change is dropped.
                if let Some(file) = event {
                    let _ = fs::remove_file(files.path("events", &file));
                    files.log(name, "dropped something from outside that is no allowed change");
                }
                return;
            }
        };
        let now = if from == "agent" { took.0 } else { applied };
        // The step: the work file is marked, the files are changed, the answer is written
        // for the agent, and last the new state is written, with the number of the agent's
        // last action taken. Until that last write the step has not happened: if this
        // process ends before it, the observers put the state before it back, and the
        // action or the arrival is still there to be taken.
        let (next, said) = apply(&disk, &op, &shelf);
        // What an archive will take is kept before the step is begun: each file under the
        // number of this step and its path in the world, so that two files archived
        // together stand together. First the copies of any step from this number on are
        // removed: they are of steps that did not stand. A copy that cannot be written and
        // read back means no step is taken, and the action waits. Of the steps that have
        // copies, the newest hundred and fifty are kept.
        let kept_of = |n: &str| n.split('-').next().and_then(|k| k.parse::<u64>().ok());
        let kept_names = || -> Vec<String> {
            fs::read_dir(files.dir.join("archive"))
                .map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| !n.starts_with('.')).collect())
                .unwrap_or_default()
        };
        for old in kept_names().iter().filter(|n| kept_of(n).map(|k| k > gate.step).unwrap_or(false)) {
            let _ = fs::remove_file(files.path("archive", old));
        }
        if let (Op::Archive(_), true) = (&op, said.starts_with("archived:")) {
            for p in disk.keys().filter(|p| !next.contains_key(*p)) {
                if let Some(text) = disk.get(p) {
                    let copy = format!("{:06}-{}", gate.step + 1, p[1..].replace('/', "+"));
                    files.write("archive", &copy, text);
                    if files.read("archive", &copy).as_deref() != Some(text.as_str()) {
                        if !copy_failed {
                            files.log(name, &format!("could not keep a copy of {p}; nothing is archived until one can be kept"));
                        }
                        copy_failed = true;
                        return;
                    }
                }
            }
            let mut steps: Vec<u64> = kept_names().iter().filter_map(|n| kept_of(n)).collect();
            steps.sort();
            steps.dedup();
            if steps.len() > 150 {
                let oldest_kept = steps[steps.len() - 150];
                for old in kept_names().iter().filter(|n| kept_of(n).map(|k| k < oldest_kept).unwrap_or(false)) {
                    let _ = fs::remove_file(files.path("archive", old));
                }
            }
        }
        copy_failed = false;
        if from == "agent" {
            // What is taken from the agent is recorded with the vouches it is taken on.
            files.record(name, &took.1);
        }
        let said = match &op {
            Op::Status => crate::status_told(c, files),
            Op::Log(n) => crate::log_told(c, files, *n),
            Op::Door(_) => DOOR_NOT.to_string(),
            // Work is read without a listing of /work: its name is given to the agent.
            Op::Read(p, _) if from == "agent" && !(p == "/work" || p.starts_with("/work/")) && !listed.contains(folder_of(p)) => {
                format!("refused: I list a folder before I read a file in it. First: ls {}", folder_of(p))
            }
            _ => said,
        };
        // The answer as it will stand after the step: the answer to this action of the
        // agent's, or, for a step from outside, the one that stands already.
        let after = if from == "agent" { format!("{}\n{said}", answer_head(now, &op.line())) } else { answer(files) };
        // The mark says what the step is to lead to: the number of the files after it, the
        // count after it, the step itself, and what from outside it takes. A new life of
        // this process that finds the mark can then tell whether the step was taken.
        // First the writes of the step are set down in one file: the answer it will
        // leave and every file it puts or takes away. A new life of this process that
        // finds the mark below does them again from there, however far this one got.
        files.write("work", &format!("{name}.next"), &journal(&disk, &next, if from == "agent" { Some(after.as_str()) } else { None }, state_no(&next, now, &after), now));
        write_work(
            files,
            name,
            gate.step,
            gate.hash,
            true,
            // The last line is the one the state had before the mark, so that a new life
            // that takes the mark away can leave the work file as it was.
            &format!("- in the middle of a step\n{applied}\n{} {now}\n{from} {}\n{}\n{}", state_no(&next, now, &after), op.line(), event.clone().unwrap_or_default(), text.lines().nth(1).unwrap_or("")),
        );
        if let (Op::Ls(p), "agent") = (&op, from) {
            let folder = if p == "/" { "/" } else { p.trim_end_matches('/') };
            if said != "no such folder" && listed.insert(folder.to_string()) {
                files.write("agent", "listed", &listed.iter().cloned().collect::<Vec<_>>().join("\n"));
            }
        }
        store(&dir, &next);
        if from == "agent" {
            files.write("agent", "result", &after);
        }
        write_work(files, name, gate.step + 1, state_no(&next, now, &after), false, &format!("{from} {}\n{now}", op.line()));
        arrived = event.map(|file| (file, gate.step + 1));
        // The log has the beginning of the action, and for something from outside, which
        // gets no answer anywhere else, what came of it.
        let line = op.line();
        let did: String = line.chars().take(200).collect();
        let outcome = if from == "outside" { format!("  ({})", said.lines().next().unwrap_or("")) } else { String::new() };
        files.log(name, &format!("did, from {from}: {did}{}{outcome}", if line.chars().count() > 200 { " ..." } else { "" }));
        if let (Op::Door(cmd), "agent") = (&op, from) {
            door = Some((now, gate.step + 1, cmd.clone()));
        }
    })
}

/// The oldest thing waiting to arrive from outside, if there is one.
/// Is something waiting to come in from outside that is this very step?
pub fn waits(files: &Files, step: &str) -> bool {
    let names: Vec<String> = match fs::read_dir(files.dir.join("events")) {
        Ok(rd) => rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| !n.starts_with('.')).collect(),
        Err(_) => return false,
    };
    // Read as the world's work reads it (`next_event`): what the one takes, the other
    // has to find waiting.
    names.iter().any(|n| files.read_lossy("events", n).and_then(|t| parse_outside(t.lines().next().unwrap_or(""))).map(|o| o.line() == step).unwrap_or(false))
}

fn next_event(files: &Files) -> Option<(String, String)> {
    let mut names: Vec<String> = fs::read_dir(files.dir.join("events"))
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| !n.starts_with('.'))
        .collect();
    names.sort();
    let first = names.into_iter().next()?;
    // Read as it is, with bytes that are no text shown as such: it is then no allowed
    // change, and is dropped. Read as not there, it would wait first for good, and
    // everything after it behind it.
    let line = files.read_lossy("events", &first)?;
    Some((first, line.lines().next().unwrap_or("").to_string()))
}

/// What the agent has handed in: which of its actions this is (the first, the second, ...),
/// the pass that led to it, and the action.
pub fn submission(files: &Files) -> Option<(u64, u64, String)> {
    let text = files.read("agent", "submit")?;
    let mut lines = text.lines();
    let mut it = lines.next()?.split_whitespace().map(|x| x.parse::<u64>().ok());
    let (n, pass) = (it.next()??, it.next()??);
    Some((n, pass, lines.next().unwrap_or("").to_string()))
}
