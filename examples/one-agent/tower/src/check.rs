//! What an observer of a ring at the bottom checks of its ring's work, every cycle.
//!
//! An observer keeps the last state of the work that it found right. A cycle later the
//! work is either unchanged, or it has taken exactly one step from a state this observer
//! had vouched for, and the step is one the observer can work out again for itself.
//! Anything else is a changed state, and the observer can put the last right state back.
//!
//! It keeps one more state: the one the last step was taken from. If another observer of
//! its ring puts that one back, it goes on from there and writes nothing, and it goes
//! forward again if the later state is put back in its turn. So an observer that knows
//! both states does not undo a put-back of either that it finds standing. This does not
//! keep every ring from undoing itself. An observer started again while the earlier state
//! stood knows that state only. If neither it nor the life before it has vouched for
//! that state, it cannot follow the step from it. If another observer knows only the
//! later state, those two go on putting back the two states in turn, and the others
//! follow. It takes several faults close together. The
//! work is halted then, with every observer running, and the flag for the ring does not
//! lapse by itself.
//!
//! That is what the order to settle is for. The observers that watch the ring from outside
//! find that a flag raised inside it has stood too long, and raise a flag of their own for
//! the ring's scope. While an observer of the ring hears that flag, it takes the work as it
//! stands, if the work file and what the work keeps agree with each other, by the test an
//! observer that was just started uses. So the four come to hold the state that stands.
//! Work that does not agree with its own work file is still put back, and an observer that
//! takes the work as it stands keeps the state it held as the other of its two, if that
//! state was at another step.
//!
//! Under the order an observer of the world takes a state it did not come to in the
//! ordinary way in three cases only. It can work the state out for itself by one step from
//! the state it holds, though it had taken its vouch back. Or it is the very state it
//! holds as the other of its two. Or the state stands at its own step or below, agrees
//! with its own record, and is one that an observer put back and left its note for: then
//! another observer holds it as right, and this one goes back to it. The last is for
//! rings that came further apart than one step, and for an observer started again that
//! knows only a later state. A work file that a fault wrote has no such note. The ring at
//! the top has no observer outside it and gets no order: a tower of one level keeps the
//! fault.
//!
//! The observers do not look at the same moment. So a work process that keeps more than
//! one file marks its work file while it is in the middle of a step, and an observer that
//! finds the mark, or finds that the work file moved while it was looking, waits for the
//! next cycle. It vouches for nothing until then, and it does not wait for long.
//!
//! An observer of the world's ring also counts the agent's turns, as steps of the world
//! that came from the agent, and keeps for every note in /work the count at which it
//! first saw the note there. A note that has lain for too many turns is a detection: of the
//! agent, not of the world. The observer cannot repair it. The agent can, and is told.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::agent::{action_of, Pass};
use crate::world::{self, hash_text, read_work, write_work, Map, Shelf};
use crate::{value, Files};

/// How many turns of the agent a note may lie in /work before it is a detection.
pub const NOTE_TURNS: u64 = 20;
/// And after how many more it is one again, while it still lies there.
pub const NOTE_AGAIN: u64 = 10;
/// The very same action this many times running is a detection, and so is every further
/// multiple. Answers that were no action count as one action, whatever they said.
pub const SAME_TURNS: u64 = 10;
/// For how many turns running the agent may do the same two or three actions over and over,
/// in the same order, before that is a detection. It is one again at every further multiple.
pub const LOOP_TURNS: u64 = 12;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// A count of steps, with a value that is a fixed function of the count.
    Counter,
    /// The world: a small set of files.
    World,
    /// The agent: what it hands in.
    Agent,
}

/// What an observer finds when it looks at the work.
pub enum Look {
    /// The work is right, in this state: its step and the number for its state.
    Right(u64, u64),
    /// The work is in the middle of a step. Nothing is said of it until the next cycle.
    Wait,
    /// The work is wrong, and this is what to call it.
    Wrong(String),
}

#[derive(Clone)]
struct Seen {
    step: u64,
    hash: u64,
    map: Map,     // the world's files, for the world
    text: String, // the action handed in, for the agent
    pass: u64,    // and the pass that led to it
    taken: u64,   // the number of the agent's last action taken, for the world
    answer: String, // the world's last answer to the agent, for the world
    what: String, // what the step to this state was, as the work file said it, for the world
}

pub struct Check {
    kind: Kind,
    dir: PathBuf,
    name: String,
    /// The last state found right.
    seen: Option<Seen>,
    /// The other right state this observer knows: the state the last step was taken from,
    /// or, after it has gone back to that one, the state after it.
    before: Option<Seen>,
    /// The state this observer last vouched for: its step and its number.
    pub vouched: Option<(u64, u64)>,
    /// Since when this observer has been waiting for a step to end.
    waiting: Option<Instant>,
    /// The step of a state it took as it stood, on an order to settle, until that is logged.
    pub settled: Option<u64>,
    /// The shelf, which the world's actions can list and read.
    shelf: Shelf,
    /// How many turns of the agent this observer has seen the world take.
    turns: u64,
    /// The highest step of the world it has found right, so that no step counts as a turn twice.
    counted: u64,
    /// For every note in /work: the count of turns when this observer first saw it.
    first: BTreeMap<String, u64>,
    /// For every note it has made a detection of: how many turns the note had lain then.
    told: BTreeMap<String, u64>,
    /// The detection for the agent's scope that stands now: since when, and what. It is a
    /// note left too long, a try to take work away, or the same done over and over.
    left: Option<(Instant, String)>,
    /// The agent's last three steps as the world's work file said them, oldest first.
    recent: Vec<String>,
    /// For one, two and three steps back: how many of its turns running were the very step
    /// it took that many turns before.
    runs: [u64; 3],
}

impl Check {
    pub fn new(kind: Kind, dir: PathBuf, name: String, shelf: Shelf) -> Check {
        Check { kind, dir, name, seen: None, before: None, vouched: None, waiting: None, settled: None, shelf, turns: 0, counted: 0, first: BTreeMap::new(), told: BTreeMap::new(), left: None, recent: Vec::new(), runs: [0; 3] }
    }

    /// A note that has lain in /work for too many of the agent's turns, if this
    /// observer has found one. The detection is made when a note's count reaches the
    /// limit, and again every few turns after, and it stands for the time `hold`: long
    /// enough to halt the agent's work, and no longer, so that the agent can then act.
    pub fn left(&mut self, hold: Duration) -> Option<String> {
        if self.left.as_ref().map(|l| l.0.elapsed() > hold).unwrap_or(false) {
            self.left = None;
        }
        self.left.as_ref().map(|l| l.1.clone())
    }

    /// Counts a turn, if the step just seen was the agent's, and looks at /work of a
    /// world it has found right.
    fn notes(&mut self, map: &Map, turn: bool, what: &str) {
        if turn {
            self.turns += 1;
            // A try to move or remove a file of /work is a detection too. The world has
            // refused it, and the agent is halted for it once.
            // So is the very same action many times running, and so are the same two or
            // three actions over and over in the same order. The detection names the
            // count and not the actions, which are the agent's own text.
            // An answer that was no action is one action here, whatever the model wrote:
            // the observers see only that it was none. What the agent is told says so.
            let n = self.recent.len();
            for k in 1..=3 {
                self.runs[k - 1] = if n >= k && self.recent[n - k] == what { self.runs[k - 1] + 1 } else { 0 };
            }
            self.recent.push(what.to_string());
            if self.recent.len() > 3 {
                self.recent.remove(0);
            }
            let r = &self.recent;
            let n = r.len();
            // A loop of two is not one action twice, and a loop of three is not one action three times.
            let two = n >= 2 && r[n - 1] != r[n - 2];
            let three = n >= 3 && !(r[n - 1] == r[n - 2] && r[n - 2] == r[n - 3]);
            if let Some(p) = world::taking(what, map) {
                self.left = Some((Instant::now(), format!("work taken {p}")));
            } else if (self.runs[0] + 1) % SAME_TURNS == 0 {
                self.left = Some((Instant::now(), format!("same action {} turns", self.runs[0] + 1)));
            } else if two && (self.runs[1] + 2) % LOOP_TURNS == 0 {
                self.left = Some((Instant::now(), format!("loop of 2 actions {} turns", self.runs[1] + 2)));
            } else if three && (self.runs[2] + 3) % LOOP_TURNS == 0 {
                self.left = Some((Instant::now(), format!("loop of 3 actions {} turns", self.runs[2] + 3)));
            }
        }
        // A note that left /work in the very turn in which another appeared there was
        // given another name. The new name goes on from the old count.
        let renamed = if turn { self.first.iter().filter(|(p, _)| !map.contains_key(*p)).map(|(_, f)| *f).min() } else { None };
        let new = renamed.unwrap_or(self.turns);
        self.first.retain(|p, _| map.contains_key(p));
        self.told.retain(|p, _| map.contains_key(p));
        for p in map.keys().filter(|p| p.starts_with("/work/")) {
            self.first.entry(p.clone()).or_insert(new);
        }
        // Only the note that has lain longest is a detection, and of two that came in the
        // same turn the first by name. The others wait their turn, so that what the agent
        // is made to hand in next does not change while it works on it.
        let oldest = self.first.iter().min_by_key(|(p, f)| (**f, (*p).clone())).map(|(p, f)| (p.clone(), *f));
        if let Some((p, f)) = oldest {
            let lain = self.turns - f;
            let due = lain >= NOTE_TURNS && (lain - NOTE_TURNS) % NOTE_AGAIN == 0;
            if due && self.told.get(&p) != Some(&lain) {
                match &mut self.left {
                    None => {
                        self.told.insert(p.clone(), lain);
                        self.left = Some((Instant::now(), format!("note left {p} {lain} turns")));
                    }
                    // Another detection was made on this very turn. The note is said with
                    // it, so that it is not raised later behind a flag that never lapsed
                    // and never told.
                    Some(stands) if turn => {
                        self.told.insert(p.clone(), lain);
                        stands.1 = format!("{}; note left {p} {lain} turns", stands.1);
                    }
                    Some(_) => {}
                }
            }
        }
    }

    fn word(&self) -> String {
        match self.kind {
            Kind::Counter => "work changed".into(),
            Kind::World => "world changed".into(),
            Kind::Agent => "action changed".into(),
        }
    }

    /// Checks the work as it stands now. A step that does not end within `patience` is
    /// wrong: the work process may have been stopped in the middle of it.
    ///
    /// With `settle`, an order to settle is in force: a state that agrees with its own work
    /// file is found right even if this observer cannot get to it from the state it holds.
    ///
    /// `key` names the stretch of time this look is in, as it does for `put_back`.
    pub fn look(&mut self, files: &Files, patience: Duration, settle: bool, key: u64) -> Look {
        match self.judge(files, settle, key) {
            Look::Wait if self.waiting.get_or_insert_with(Instant::now).elapsed() > patience => Look::Wrong(self.word()),
            Look::Wait => Look::Wait,
            other => {
                self.waiting = None;
                other
            }
        }
    }

    /// Did an observer put this very state back, in this stretch of time or the two
    /// before it? It left a note if it did.
    fn noted(&self, files: &Files, step: u64, hash: u64, key: u64) -> bool {
        let note = files.read("once", &format!("{}.back", self.name)).unwrap_or_default();
        let mut it = note.split_whitespace().map(|x| x.parse::<u64>().ok());
        matches!((it.next().flatten(), it.next().flatten(), it.next().flatten()), (Some(s), Some(h), Some(k)) if s == step && h == hash && k.abs_diff(key) <= 2)
    }

    fn judge(&mut self, files: &Files, settle: bool, key: u64) -> Look {
        let text = match files.read("work", &self.name) {
            Some(t) => t,
            None => return Look::Wrong("work file unreadable".into()),
        };
        let (step, hash, stepping, what) = match world::work_of(&text) {
            Some(w) => w,
            None => return Look::Wrong("work file unreadable".into()),
        };
        if stepping {
            // A step may begin only from a state this observer has vouched for. An
            // observer that has only just started cannot tell, and waits.
            let may = match &self.seen {
                None => true,
                Some(prev) => prev.step == step && prev.hash == hash && self.vouched == Some((step, hash)),
            };
            return if may { Look::Wait } else { Look::Wrong(self.word()) };
        }
        let taken = world::taken_of(&text);
        let vouched = self.vouched;
        let one_step = |prev: &Seen| step == prev.step + 1 && vouched == Some((prev.step, prev.hash));
        let same = |prev: &Seen| step == prev.step && hash == prev.hash;
        // The order to settle is for observers of one ring that hold states a step apart.
        // So a state is taken on it only if it is within one step of the state this
        // observer holds, and, if it is that very state, has the same count beside it. A
        // work file that names some other step is not a state to settle on, however long
        // it has stood.
        let near = |prev: &Seen| step.abs_diff(prev.step) <= 1 && !(same(prev) && taken != prev.taken);
        // On the order it also goes back to another state at its own step or below, if an
        // observer put that state back and left its note.
        let put_back = settle && self.seen.as_ref().map(|prev| step <= prev.step && !same(prev)).unwrap_or(false) && self.noted(files, step, hash, key);
        let settle = settle && self.seen.as_ref().map(|prev| near(prev)).unwrap_or(true);
        // Whether the state was found right only because of the order to settle.
        let by_order;
        let found: Option<Seen> = match self.kind {
            Kind::Counter => {
                let right = hash == value(step);
                let follows = match &self.seen {
                    None => true,
                    Some(prev) => same(prev) || one_step(prev),
                };
                by_order = right && !follows && (settle || put_back);
                let follows = follows || settle || put_back;
                if right && follows { Some(Seen { step, hash, map: Map::new(), text: String::new(), pass: 0, taken, answer: String::new(), what: String::new() }) } else { None }
            }
            Kind::World => {
                let disk = world::load(&self.dir.join("world"));
                // The world's answer to the agent as it stands. It is part of the state.
                let answer = world::answer(files);
                // The number for the files and the answer as they are, with the count the
                // work file gives.
                let on_disk = world::state_no(&disk, taken, &answer);
                // Is the state in the work file the one this observer comes to, when it
                // works the step the work file names out again from the state `prev`?
                // The files must be what the step makes of them. A step that takes an
                // action of the agent's moves the count on, and leaves the answer to that
                // very action: an answer that begins with the new count. A step from
                // outside leaves the count and the answer as they were. What this observer
                // reads here is the world's own: it reads no file of another tower.
                let worked_out = |prev: &Seen| match world::step_of(&what) {
                    Some((from, op)) => {
                        let worked = world::apply(&prev.map, &op, &self.shelf).0;
                        let counted = if from == "agent" {
                            // The answer names the action it answers. It must be
                            // the very action this step names.
                            taken > prev.taken && world::answered(&answer) == Some((taken, hash_text(&op.line())))
                        } else {
                            // What a step takes from outside is kept where it waited
                            // until every observer has vouched for the state after it.
                            // So it is still there, and the step must be the taking of
                            // something that waits. Not of the first by name: two things
                            // sent in the same moment can come to be there in either order.
                            taken == prev.taken && answer == prev.answer && world::waits(files, &op.line())
                        };
                        world::state_no(&worked, taken, &answer) == hash && worked == disk && counted
                    }
                    None => false,
                };
                // If the last step was an action of the agent's, the answer that stands is
                // the answer to that action, and says so. The line that names the step is
                // in no number, so it is held against the answer, which is.
                let named = match world::step_of(&what) {
                    Some(("agent", op)) => world::answered(&answer) == Some((taken, hash_text(&op.line()))),
                    _ => true,
                };
                let good = match &self.seen {
                    // A new observer takes the world as it finds it, if the files are what
                    // the work says they are.
                    None => on_disk == hash && named,
                    // The files themselves are compared with this observer's copy. The
                    // number alone would pass a change that was made to give the same number.
                    // The count of the agent's actions taken stands beside the state.
                    // It is the same as long as the state is.
                    // So is the line that says what the last step was.
                    Some(prev) if same(prev) => disk == prev.map && taken == prev.taken && answer == prev.answer && what == prev.what,
                    // Work the step out again from the last right state.
                    Some(prev) if one_step(prev) => worked_out(prev),
                    Some(_) => false,
                };
                // On the order to settle this observer takes a state it did not come to in
                // the ordinary way. Not any state that stands: one it can work out for
                // itself from the state it holds, by the step the work file names, though
                // it had taken its vouch back; or the very state it holds as the one the
                // last step was taken from. A work file that only names the files as they
                // are, with some other step or count, is not taken, however long it stands.
                let forward = self.seen.as_ref().map(|prev| step == prev.step + 1 && worked_out(prev)).unwrap_or(false);
                let back = self.before.as_ref().map(|b| b.step == step && b.hash == hash && b.taken == taken && disk == b.map && answer == b.answer && what == b.what).unwrap_or(false);
                by_order = !good && ((settle && (forward || back)) || (put_back && on_disk == hash && named));
                let good = good || by_order;
                if good { Some(Seen { step, hash, map: disk, text: String::new(), pass: 0, taken, answer, what: what.clone() }) } else { None }
            }
            Kind::Agent => {
                let handed = world::submission(files);
                let line = handed.as_ref().map(|h| h.2.clone()).unwrap_or_default();
                let pass = handed.as_ref().map(|h| h.1).unwrap_or(0);
                let matches = match &handed {
                    None => step == 0 && hash == 0,
                    Some((n, _, l)) => *n == step && hash_text(l) == hash,
                };
                let plain = matches
                    && match &self.seen {
                        None => true,
                        // The same state: then the turn it came from and the action
                        // are what this observer holds, too.
                        Some(prev) if same(prev) => pass == prev.pass && line == prev.text,
                        Some(prev) if one_step(prev) => {
                            // The action handed in must be the one the written answer gives.
                            Pass::read(files, pass).map(|written| action_of(&written.output).line() == line).unwrap_or(false)
                        }
                        Some(_) => false,
                    };
                // On the order to settle: the action handed in is the one the work file names.
                by_order = !plain && (settle || put_back) && matches;
                let good = plain || by_order;
                if good { Some(Seen { step, hash, map: Map::new(), text: line, pass, taken, answer: String::new(), what: String::new() }) } else { None }
            }
        };
        // The work may have moved while this observer was looking. Then what it read does
        // not belong together, and it looks again in its next cycle.
        if files.read("work", &self.name).as_deref() != Some(text.as_str()) {
            return Look::Wait;
        }
        match found {
            None => Look::Wrong(self.word()),
            Some(now) => {
                if by_order {
                    self.settled = Some(now.step);
                }
                let stepped = self.seen.as_ref().map(|prev| prev.step != now.step).unwrap_or(false);
                // A state taken on an order may be an earlier one. That is no turn of the agent.
                let forward = self.seen.as_ref().map(|prev| now.step > prev.step).unwrap_or(false);
                if stepped {
                    self.before = self.seen.take();
                }
                if self.kind == Kind::World {
                    // A step is counted once, however often this observer comes to it again.
                    let turn = forward && what.starts_with("agent ") && now.step > self.counted;
                    self.counted = self.counted.max(now.step);
                    self.notes(&now.map, turn, &what);
                }
                self.seen = Some(now);
                Look::Right(step, hash)
            }
        }
    }

    /// Is the work, as it stands now, exactly in this state?
    fn stands(&self, files: &Files, s: &Seen) -> bool {
        let file = matches!(read_work(files, &self.name), Some((step, hash, false, what)) if step == s.step && hash == s.hash && (self.kind != Kind::World || what == s.what));
        file && match self.kind {
            Kind::Counter => true,
            // The files themselves, and the count beside the state.
            Kind::World => world::load(&self.dir.join("world")) == s.map && files.read("work", &self.name).map(|t| world::taken_of(&t)) == Some(s.taken) && world::answer(files) == s.answer,
            Kind::Agent => match world::submission(files) {
                None => s.step == 0,
                Some((n, pass, line)) => n == s.step && pass == s.pass && line == s.text,
            },
        }
    }

    /// Puts the last right state back. Only one observer of the ring does it for a given
    /// key. An observer that has no right state to go back to does nothing.
    pub fn put_back(&mut self, files: &Files, key: u64) -> Option<String> {
        // Another observer of the ring, one that had not yet seen the last step, may have
        // put back the state before it. This observer found that state right too, and
        // goes on from it, so that the two of them do not undo each other. It keeps the
        // state it comes from as the other of its two: if that one is put back in its
        // turn, by an observer that knows no earlier state, this observer goes on from it
        // again. Nothing is written here. It only follows a state that it found right
        // before and that stands again.
        // That an observer put it back is read from the note that observer left: the
        // state, and the stretch of time it was put back in. A work file that names the
        // earlier state with no such note beside it was written by someone else, and is
        // not followed: this observer puts back the state it holds.
        if self.before.as_ref().map(|b| self.stands(files, b) && self.noted(files, b.step, b.hash, key)).unwrap_or(false) {
            std::mem::swap(&mut self.seen, &mut self.before);
            return self.seen.as_ref().map(|s| format!("goes on from {} as it was put back, at step {}", self.name, s.step));
        }
        let prev = self.seen.as_ref()?;
        if !files.once(&self.name, key) {
            return None;
        }
        // The write rests on this cycle's look: but for the test above, the work is not
        // looked at again. An observer that was held up between its look and this write
        // can write its state over one the others have since put right. That costs
        // another halt, and a put-back or the last step taken again.
        match self.kind {
            Kind::Counter => {
                write_work(files, &self.name, prev.step, prev.hash, false, "- put back");
            }
            Kind::World => {
                world::store(&self.dir.join("world"), &prev.map);
                // The answer that stood with that state is put back with it.
                if prev.answer.is_empty() {
                    let _ = std::fs::remove_file(files.path("agent", "result"));
                } else if world::answer(files) != prev.answer {
                    files.write("agent", "result", &prev.answer);
                }
                // The work file is written as the step to this state wrote it, so that an
                // observer that is one step behind, and had vouched for the state it holds,
                // can still work the step out for itself.
                write_work(files, &self.name, prev.step, prev.hash, false, &format!("{}\n{}", prev.what, prev.taken));
            }
            Kind::Agent => {
                if prev.step == 0 {
                    let _ = std::fs::remove_file(files.path("agent", "submit"));
                } else {
                    files.write("agent", "submit", &format!("{} {}\n{}", prev.step, prev.pass, prev.text));
                }
                write_work(files, &self.name, prev.step, prev.hash, false, &format!("agent {}", prev.text));
            }
        }
        // The note that says an observer put this state back, for the others to read.
        files.write("once", &format!("{}.back", self.name), &format!("{} {} {key}", prev.step, prev.hash));
        Some(format!("put back {} at step {}", self.name, prev.step))
    }
}
