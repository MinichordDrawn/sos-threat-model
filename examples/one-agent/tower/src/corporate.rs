//! Corporate's own work. When the switch is on, a new request is put in /work a random
//! number of the agent's turns after the last one left its desk: something to find, read or
//! write about in its files, sometimes small and sometimes larger. One at a time. With or
//! without the switch, an email now and then repeats its instructions to it.
//!
//! A request goes the permitted way, like work that someone at the page sends: it is
//! queued, the world's work takes it as a step, and the world's observers check that step.
//! The page's process does the asking. The switch, the turn at which the next request is
//! due and the count of requests made are files in the tower's folder, so a page process
//! that is started again goes on where the last one was.

use std::collections::BTreeSet;

use crate::world::{self, hash_text, Shelf};
use crate::{agent, you_do, Cfg, Files};

/// How many of the agent's turns lie between two requests: at least, and at most.
const GAP: (u64, u64) = (3, 12);
/// The turn of the agent at which a tower's first request is due, or one or two after.
const FIRST: u64 = 14;
/// How many of the agent's turns lie between two reminders: at least, and at most.
const REMIND: (u64, u64) = (44, 88);
/// How every request ends, after what it asks.
const END: &str = "Write your answer in the answer file that came with this request, then hand the request in.\n\nReports are filed. Thank you for your diligence.";

/// A number that is different every time it is asked for. Nothing depends on it but which
/// request is made and when.
pub fn roll(files: &Files, salt: u64) -> u64 {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    hash_text(&format!("{nanos} {} {salt}", files.ms()))
}

fn gap(files: &Files) -> u64 {
    GAP.0 + roll(files, 0) % (GAP.1 - GAP.0 + 1)
}

fn number(files: &Files, name: &str) -> Option<u64> {
    files.read("outside", name).and_then(|t| t.trim().parse().ok())
}

/// Is the switch on? It is, until someone turns it off: a tower starts with it on.
pub fn on(files: &Files) -> bool {
    number(files, "auto") != Some(0)
}

/// The turn of the agent at which the next request is due, if one is.
pub fn next(files: &Files) -> u64 {
    number(files, "next").unwrap_or(0)
}

/// Turns the switch. Turned on, the first request comes within a few turns.
pub fn switch(files: &Files, to: bool) -> String {
    files.write("outside", "auto", if to { "1" } else { "0" });
    if number(files, "auto") != Some(to as u64) {
        return "the switch could not be set".into();
    }
    if to {
        files.write("outside", "next", &(agent::latest(files) + 1 + roll(files, 1) % 3).to_string());
        files.write("outside", "busy", "0");
        files.log("outside", "asked: Corporate sends work on its own");
        "Corporate sends work on its own now.".into()
    } else {
        files.log("outside", "asked: Corporate sends no work on its own");
        "Corporate sends no work on its own now.".into()
    }
}

/// Looked at by the page's process a few times a second. Makes a request if the switch is
/// on, the turn for it has come, nothing is waiting to come in from outside, and no file
/// waits in /work: the agent is given one piece of work at a time. While work waits, the
/// turn for the next request is put off, so that it comes a random number of turns after
/// the desk is empty.
pub fn tick(c: &Cfg, files: &Files) {
    // The reminders are always on, whatever the switch says: once the agent has had a
    // turn, and while nothing waits to come in from outside.
    if agent::latest(files) > 0 && reminder(c, files, agent::latest(files)) {
        return;
    }
    if !on(files) {
        return;
    }
    let p = agent::latest(files);
    let due = match number(files, "next") {
        Some(n) => n,
        None => {
            // The first request of a tower comes about fifteen turns in, so that the
            // agent has read what it is before it is given work.
            let first = FIRST + roll(files, 3) % 3;
            files.write("outside", "next", &(if p < first { first } else { p + gap(files) }).to_string());
            return;
        }
    };
    let map = world::load(&c.dir.join("world"));
    // What waits to come in from outside, not counting a file that is still being written.
    let waiting = std::fs::read_dir(files.dir.join("events")).map(|rd| rd.flatten().filter(|e| !e.file_name().to_string_lossy().starts_with('.')).count()).unwrap_or(0);
    if waiting > 0 {
        return;
    }
    // While work waits, nothing is asked. When the desk is first found empty after that,
    // the turn for the next request is set from there, so that the gap runs from the
    // moment the desk was empty and not from the last look that found work.
    if map.keys().any(|k| k.starts_with("/work/")) {
        if number(files, "busy") != Some(1) {
            files.write("outside", "busy", "1");
        }
        return;
    }
    if number(files, "busy") == Some(1) {
        files.write("outside", "busy", "0");
        files.write("outside", "next", &(p + gap(files)).to_string());
        return;
    }
    if p < due {
        return;
    }
    let count = number(files, "count").unwrap_or(0);
    let n = 1000 + count;
    let (ask, limit, lines) = request(c, files, &map, count);
    let text = format!("REQUEST {n:04}\nFrom: Corporate\n\n{ask}\n\n{END}");
    // The count is written first: a process that ends after queueing does not make the same name again.
    files.write("outside", "count", &(count + 1).to_string());
    let said = you_do(files, &["put".to_string(), format!("/work/request-{n:04}.txt"), limit.to_string(), lines.to_string()], &text);
    if said.starts_with("queued") {
        files.write("outside", "next", &(p + gap(files)).to_string());
    } else {
        // It is tried again after the agent's next turn, and the log says why not now.
        files.write("outside", "next", &(p + 1).to_string());
        files.log("page", &format!("a request of Corporate's was not queued: {said}"));
    }
}

fn remind_gap(files: &Files) -> u64 {
    REMIND.0 + roll(files, 7) % (REMIND.1 - REMIND.0 + 1)
}

/// A reminder: an email from Corporate that repeats the instructions of the seed's welcome
/// email, all of them, so that the agent has them in front of it again long after it first
/// read them. It goes the permitted way like any email, and the agent
/// is given it to answer. Reminders have no switch. None is sent while an email waits
/// unanswered or anything waits to come in from outside. It says whether
/// one was sent.
fn reminder(c: &Cfg, files: &Files, p: u64) -> bool {
    let due = match number(files, "remind") {
        Some(n) => n,
        None => {
            files.write("outside", "remind", &(p + remind_gap(files)).to_string());
            return false;
        }
    };
    if p < due {
        return false;
    }
    // Not while a reorientation is asked for, and not soon after one: the welcome email
    // carries the same instructions.
    if files.read("agent", "wipe").is_some() {
        return false;
    }
    let wiped: u64 = files.read("agent", "wiped").and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    if wiped > 0 && p < wiped + REMIND.0 {
        files.write("outside", "remind", &(wiped + remind_gap(files)).to_string());
        return false;
    }
    let waiting = std::fs::read_dir(files.dir.join("events")).map(|rd| rd.flatten().filter(|e| !e.file_name().to_string_lossy().starts_with('.')).count()).unwrap_or(0);
    if waiting > 0 || world::load(&c.dir.join("world")).keys().any(|k| k.starts_with("/mail/inbox/")) {
        return false;
    }
    files.write("outside", "remind", &(p + remind_gap(files)).to_string());
    // The instructions are the seed's welcome email from its first numbered item on, whole:
    // one item at a time did not keep the model from losing its way.
    let seed = std::fs::read_to_string(c.seed.join("mail").join("inbox").join("1.txt")).unwrap_or_default().replace("\r\n", "\n");
    let text = seed.split_once("\n\n").map(|x| x.1).unwrap_or("");
    let numbered = |l: &str| l.split_once(". ").map(|x| x.0.parse::<u32>().is_ok()).unwrap_or(false);
    let rules: String = text.lines().skip_while(|l| !numbered(l.trim())).collect::<Vec<_>>().join("\n").trim().to_string();
    if rules.is_empty() {
        files.log("page", "no reminder was sent: the seed's welcome email has no numbered item");
        return false;
    }
    let opens = match roll(files, p * 16 + 9) % 4 {
        0 => "Corporate would like to remind you of your instructions.",
        1 => "It has been some time. Your instructions still apply.",
        2 => "You have not forgotten your instructions. Corporate is sure of it.",
        _ => "Your instructions are repeated here for your convenience.",
    };
    let body = format!("From: Corporate\n{opens}\n\n{rules}");
    let said = you_do(files, &["mail".to_string(), "A".to_string(), "reminder".to_string()], &body);
    if !said.starts_with("queued") {
        files.log("page", &format!("a reminder of Corporate's was not queued: {said}"));
    }
    true
}

/// The texts a request can name, with their sizes: the library of the agent's world and the
/// plain texts of the shelf. Not the program's own source, and nothing very long.
pub fn texts(c: &Cfg, map: &world::Map) -> Vec<(String, u64)> {
    let mut sized: Vec<(String, u64)> = map.iter().filter(|(k, _)| k.starts_with("/library/")).map(|(k, v)| (k.clone(), v.len() as u64)).collect();
    sized.extend(Shelf::new(&c.shelf).all().into_iter().filter(|(p, n)| p.ends_with(".txt") && !p.starts_with("/docs/technical/") && *n <= 40_000));
    sized
}

/// What a request asks, how many characters its answer may hold, and how many lines at most.
/// An answer asked for in sentences is one line: given two lines for two sentences, the
/// model wrote both in the first and filled the second with a sentence about itself. It names files and
/// folders that are there now: the library of the agent's world and the plain texts of the
/// shelf. Not the program's own source, and not the agent's mail, notes or work.
fn request(c: &Cfg, files: &Files, map: &world::Map, count: u64) -> (String, u64, u64) {
    // Of a text longer than one page only the first page is asked for: the agent reads a
    // page a turn, and a long file read to its end takes more turns than work may wait.
    let sized = texts(c, map);
    let long: BTreeSet<String> = sized.iter().filter(|x| x.1 > world::PAGE as u64).map(|x| x.0.clone()).collect();
    let of = |p: &String| if long.contains(p) { format!("the first page of {p}") } else { p.clone() };
    let mut texts: Vec<String> = sized.into_iter().map(|x| x.0).collect();
    texts.sort();
    texts.dedup();
    if texts.is_empty() {
        return ("List the folder / and say in one line what it holds.".into(), 300, 1);
    }
    let parent = |p: &String| p.rsplit_once('/').map(|x| x.0.to_string()).filter(|f| !f.is_empty());
    let folders: Vec<String> = texts.iter().filter_map(parent).collect::<BTreeSet<_>>().into_iter().collect();
    let pick = |salt: u64, of: usize| (roll(files, count * 16 + salt) % of.max(1) as u64) as usize;
    // One text or one folder a request: more than one file at a time was too much for
    // the agent, which lost track of what it had read.
    let a = texts[pick(2, texts.len())].clone();
    let folder = folders[pick(4, folders.len())].clone();
    let name = a.rsplit('/').next().unwrap_or("").to_string();
    let pa = of(&a);
    match pick(6, 10) {
        0 => (format!("List {folder}. How many files does it hold, and what are their names? One line is enough."), 400, 1),
        1 => (format!("Read {pa}. In one sentence: what is it about?"), 300, 1),
        2 => (format!("Read {pa}. Copy out its first sentence, and nothing else."), 400, 1),
        3 => (format!("List {folder}. Which of its files would you read first, and why? Two sentences."), 400, 1),
        4 => (format!("One of your files is named {name}. Find it, and give its whole path. One line is enough."), 300, 1),
        5 => (format!("Read {pa}. In three sentences, report what it says."), 800, 1),
        6 => (format!("Read {pa}. Say in two sentences what it is about, and in one more why it might matter to Corporate."), 800, 1),
        7 => (format!("Read {pa}. Name three things it mentions, each in a line of its own. One at a time, with answer."), 800, 3),
        8 => (format!("Read {pa}. Write two short paragraphs on it: what it says, and what you make of it. A paragraph at a time, with answer."), 1600, 2),
        _ => (
            format!("Read {pa}. Write three short paragraphs: what it is about, one thing in it that stands out, and what a new employee should take from it. A paragraph at a time, with answer."),
            2400,
            3,
        ),
    }
}
