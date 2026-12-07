//! What memory holds, in words: the state, a name's bytes, the names, and what a hand did.
//! `protocol.md`, "Everything that is stored" and "Slots and labels": every stored thing,
//! read by its name.
//!
//! Everything here is read from memory and decoded by `said`. Copies of an answer or a
//! vote that hold the same bytes are shown once, with the harts whose copies they are, so
//! a state with nothing wrong is short and a copy that differs stands out.

use crate::byte::Byte;
use crate::console::Console;
use crate::text::Text;
use crate::{forms, said};
use sos_parts::fixed::{Fixed, Kind, Owner};
use sos_parts::map::{Name, Writer};
use sos_parts::tables::Row;
use sos_sim::{Machine, Phase};
use sos_types::{Hart, Instance, Seat, SlotId};

/// The width a name's form is padded to, where names are listed one under another: the
/// longest form, `counter.m1.0.label`, and one more.
const FORM: usize = 19;

/// The state, for `show`: the period and the entry next; the four round numbers; both
/// slots of every instance; the answers and the votes; what fixed things and references
/// differ from boot; the harts stopped.
pub fn state(console: &Console) -> Text {
    let machine = console.machine();
    let mut text = Text::new();
    let next = console.next_entry().map_or_else(
        || "no entry: the place in the period is past the schedule".to_string(),
        |(period, entry)| {
            let hart = forms::hart(entry.hart());
            format!("period {}, {} on {hart}", period.get(), forms::entry(entry))
        },
    );
    text.line(format!(
        "clock at period {}; next: {next}",
        machine.now().get()
    ));
    let rounds: Vec<String> = Hart::ALL
        .into_iter()
        .map(|hart| format!("{} {}", forms::hart(hart), read(machine, Name::Round(hart))))
        .collect();
    text.line(format!("round numbers: {}", rounds.join(", ")));
    text.line("slots (the slot for round r is slot r mod 2):");
    for row in Row::all() {
        for instance in Instance::ALL {
            slots(&mut text, machine, row, instance);
        }
    }
    text.line("first answers, by observer, then the harts whose copies say it:");
    for by in Seat::ALL {
        copies(&mut text, machine, &forms::seat(by), |copy| Name::First {
            by,
            copy,
        });
    }
    text.line("second answers, by observer, then the harts whose copies say it:");
    for by in Seat::ALL {
        copies(&mut text, machine, &forms::seat(by), |copy| Name::Second {
            by,
            copy,
        });
    }
    text.line("votes, by hart, then the harts whose copies say it:");
    for by in Hart::ALL {
        copies(&mut text, machine, &forms::hart(by), |copy| Name::Vote {
            by,
            copy,
        });
    }
    match Machine::boot() {
        Ok(boot) => {
            let fixed = Name::all().filter(|name| matches!(name, Name::Fixed(_)));
            text.line(differ("fixed things", machine, &boot, fixed));
            let references = Name::all().filter(|name| matches!(name, Name::Reference { .. }));
            text.line(differ("references", machine, &boot, references));
        }
        Err(fault) => text.line(format!(
            "fixed things and references: no boot to hold them to: {}",
            crate::report::fault(fault)
        )),
    }
    let stopped: Vec<String> = Hart::ALL
        .into_iter()
        .filter(|hart| console.is_stopped(*hart))
        .map(forms::hart)
        .collect();
    let stopped = if stopped.is_empty() {
        "none".to_string()
    } else {
        stopped.join(" ")
    };
    text.line(format!("harts stopped: {stopped}"));
    crate::program::state(&mut text, machine);
    text
}

/// Both slots of one instance of `row`'s part: each slot's label and bytes.
fn slots(text: &mut Text, machine: &Machine, row: Row, instance: Instance) {
    let whose = format!("{}.{}", forms::part(row), forms::instance(instance));
    for slot in SlotId::ALL {
        let head = if slot == SlotId::Zero {
            whose.as_str()
        } else {
            ""
        };
        let label = read(
            machine,
            Name::Label {
                row,
                instance,
                slot,
            },
        );
        let bytes = read(
            machine,
            Name::Bytes {
                row,
                instance,
                slot,
            },
        );
        text.line(format!(
            "  {head:<12}{}: {label}; {bytes}",
            forms::slot(slot)
        ));
    }
}

/// The four copies of one answer or vote, `of` naming each hart's copy: copies with the
/// same bytes on one line, with the harts whose copies they are.
fn copies(text: &mut Text, machine: &Machine, by: &str, of: impl Fn(Hart) -> Name) {
    let mut groups: Vec<Alike<'_>> = Vec::new();
    for copy in Hart::ALL {
        let name = of(copy);
        let bytes = machine.read(name);
        match groups.iter_mut().find(|group| group.bytes == bytes) {
            Some(group) => group.harts.push(forms::hart(copy)),
            None => groups.push(Alike {
                harts: vec![forms::hart(copy)],
                bytes,
                name,
            }),
        }
    }
    let mut head = by;
    for alike in groups {
        let said = read(machine, alike.name);
        text.line(format!("  {head:<4}{}: {said}", alike.harts.join(" ")));
        head = "";
    }
}

/// Copies that hold the same bytes: the harts whose copies they are, the bytes, and the
/// name of the first of them.
struct Alike<'m> {
    harts: Vec<String>,
    bytes: Option<&'m [u8]>,
    name: Name,
}

/// How many of `names` hold bytes other than at boot, and which.
fn differ(
    what: &str,
    machine: &Machine,
    boot: &Machine,
    names: impl Iterator<Item = Name>,
) -> String {
    let mut count = 0_usize;
    let mut differ: Vec<String> = Vec::new();
    for name in names {
        count = count.saturating_add(1);
        if machine.read(name) != boot.read(name) {
            differ.push(forms::name(name));
        }
    }
    if differ.is_empty() {
        format!("{what}: all {count} as at boot")
    } else {
        let many = differ.len();
        format!(
            "{what}: {many} of {count} differ from boot: {}",
            differ.join(" ")
        )
    }
}

/// What the bytes at `name` say, or that they could not be read.
fn read(machine: &Machine, name: Name) -> String {
    machine.read(name).map_or_else(
        || "could not be read".to_string(),
        |bytes| said::bytes(name, bytes),
    )
}

/// Every name whose form holds `part`, for `names`: where each lies, its length and its
/// writer, and for a fixed thing whose it is.
pub fn names(part: &str) -> Text {
    let mut text = Text::new();
    let mut any = false;
    for name in Name::all().filter(|name| forms::name(*name).contains(part)) {
        text.line(lies(name));
        any = true;
    }
    if !any {
        text.line(format!("no name holds '{part}'"));
    }
    text
}

/// Where a name lies, its length and its writer, on one line.
fn lies(name: Name) -> String {
    let place = name.place();
    let mut line = format!(
        "{:<FORM$} at {}, {} bytes, {}",
        forms::name(name),
        place.offset(),
        place.length(),
        writers(name)
    );
    if let Name::Fixed(fixed) = name {
        line = format!("{line}; {}", whose(fixed));
    }
    line
}

/// The writer of `name`: one, or the writer in work and the writer in repair where those
/// differ, as for a piece of code or a page table.
fn writers(name: Name) -> String {
    let work = forms::writer(writer(name, Phase::Work));
    let repair = forms::writer(writer(name, Phase::Repair));
    if work == repair {
        format!("writer {work}")
    } else {
        format!("writer {work} in work, {repair} in repair")
    }
}

/// The one writer of `name` in `phase`, as the map in `parts` gives it. The one place the
/// console asks for a writer.
fn writer(name: Name, phase: Phase) -> Writer {
    name.writer(phase)
}

/// Whose a piece of code or a page table is, in words.
fn whose(fixed: Fixed) -> String {
    let kind = match fixed.kind() {
        Kind::Code => "the code",
        Kind::PageTable => "the page table",
    };
    let owner = match fixed.owner() {
        Owner::Observer(seat) => forms::seat(seat),
        Owner::Doing(doing) => forms::entry(sos_sim::Entry::Doing(doing)),
        Owner::Kernel(hart) => format!("{}'s kernel", forms::hart(hart)),
    };
    format!("{kind} of {owner}")
}

/// A name's bytes and what they say, for `peek`.
pub fn peek(machine: &Machine, name: Name) -> Text {
    let mut text = Text::new();
    text.line(lies(name));
    match machine.read(name) {
        Some(bytes) => {
            let spaced: Vec<String> = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
            text.line(format!("  bytes: {}", spaced.join(" ")));
            text.line(format!("  says:  {}", said::bytes(name, bytes)));
        }
        None => text.line("  could not be read"),
    }
    text
}

/// What a hand did, for `poke`: the byte before and after, read back, and what the name's
/// bytes now say.
pub fn poked(machine: &Machine, byte: Byte, before: u8) -> Text {
    let mut text = Text::new();
    let name = byte.name();
    let form = forms::name(name);
    let after = machine
        .read(name)
        .and_then(|bytes| bytes.get(byte.index()))
        .map_or_else(
            || "could not be read".to_string(),
            |after| format!("{after:02x}"),
        );
    text.line(format!(
        "by hand: {form}, byte {}, at {}: {before:02x} -> {after}",
        byte.index(),
        byte.offset()
    ));
    text.line(format!("  {form} now says: {}", read(machine, name)));
    text
}

/// That a name's bytes could not be read, so nothing was changed.
pub fn unread(name: Name) -> Text {
    let mut text = Text::new();
    text.line(format!(
        "{} could not be read, so nothing was changed",
        forms::name(name)
    ));
    text
}

/// That the machine refused a change, so nothing was changed.
pub fn refused(fault: sos_sim::Fault) -> Text {
    let mut text = Text::new();
    text.line(format!(
        "The machine refused, so nothing was changed: {}.",
        crate::report::fault(fault)
    ));
    text
}

/// That a hart is stopped.
pub fn stopped(hart: Hart) -> Text {
    let mut text = Text::new();
    text.line(format!(
        "{} is stopped: none of its entries is run from now on",
        forms::hart(hart)
    ));
    text
}

/// That the machine booted again.
pub fn booted(machine: &Machine) -> Text {
    let mut text = Text::new();
    text.line(format!(
        "booted again: period {}, nothing stopped",
        machine.now().get()
    ));
    text
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use crate::command::Command;
    use crate::console::{Console, Reply};
    use crate::report::tests::joined;

    fn shown(console: &mut Console, line: &str) -> Vec<String> {
        match console.enter(line) {
            Reply::Show(text) => joined(&text),
            Reply::End => unreachable!(),
        }
    }

    #[test]
    fn show_at_boot_has_the_rounds_at_0_slot_0_for_round_0_with_the_counter_at_0_and_slot_1_empty()
    {
        let mut console = Console::boot().unwrap();
        let lines = shown(&mut console, "show");
        let want = [
            "clock at period 0; next: period 1, drain h0 on h0",
            "round numbers: h0 0, h1 0, h2 0, h3 0",
            "slots (the slot for round r is slot r mod 2):",
            "  counter.A   0: round 0, made in period 0; value 0",
            "              1: empty; 00 x72 (not a value)",
            "  counter.B   0: round 0, made in period 0; value 0",
            "              1: empty; 00 x72 (not a value)",
            "  counter.m0  0: round 0, made in period 0; value 0",
            "              1: empty; 00 x72 (not a value)",
            "  counter.m1  0: round 0, made in period 0; value 0",
            "              1: empty; 00 x72 (not a value)",
            "  counter.m2  0: round 0, made in period 0; value 0",
            "              1: empty; 00 x72 (not a value)",
            "first answers, by observer, then the harts whose copies say it:",
            "  c   h0 h1 h2 h3: 00 x18 (does not decode)",
            "  m0  h0 h1 h2 h3: 00 x18 (does not decode)",
            "  m1  h0 h1 h2 h3: 00 x18 (does not decode)",
            "  m2  h0 h1 h2 h3: 00 x18 (does not decode)",
            "second answers, by observer, then the harts whose copies say it:",
            "  c   h0 h1 h2 h3: 00 x18 (does not decode)",
            "  m0  h0 h1 h2 h3: 00 x18 (does not decode)",
            "  m1  h0 h1 h2 h3: 00 x18 (does not decode)",
            "  m2  h0 h1 h2 h3: 00 x18 (does not decode)",
            "votes, by hart, then the harts whose copies say it:",
            "  h0  h0 h1 h2 h3: 00 x18 (does not decode)",
            "  h1  h0 h1 h2 h3: 00 x18 (does not decode)",
            "  h2  h0 h1 h2 h3: 00 x18 (does not decode)",
            "  h3  h0 h1 h2 h3: 00 x18 (does not decode)",
            "fixed things: all 20 as at boot",
            "references: all 60 as at boot",
            "harts stopped: none",
        ];
        assert_eq!(lines, want);
    }

    #[test]
    fn show_says_which_copies_say_what_which_fixed_things_differ_and_who_is_stopped() {
        let mut console = Console::boot().unwrap();
        console.apply(Command::Period);
        shown(&mut console, "poke first.m1.h2 1 00");
        shown(&mut console, "poke fixed.13 0 ff");
        shown(&mut console, "poke ref.m2.4 7 00");
        shown(&mut console, "poke ref.m0.4 7 00");
        shown(&mut console, "stop h1");
        let lines = shown(&mut console, "show");
        assert_eq!(
            lines[0],
            "clock at period 1; next: period 2, drain h0 on h0"
        );
        assert_eq!(lines[1], "round numbers: h0 1, h1 1, h2 1, h3 1");
        assert_eq!(
            lines[3],
            "  counter.A   0: round 0, made in period 0; value 0"
        );
        assert_eq!(
            lines[4],
            "              1: round 1, made in period 1; value 1"
        );
        let m1 = lines
            .iter()
            .position(|line| line.starts_with("  m1  "))
            .unwrap();
        assert_eq!(lines[m1], "  m1  h0 h1 h3: period 1, clear for round 0");
        assert!(lines[m1 + 1].starts_with("      h2: "), "{}", lines[m1 + 1]);
        assert!(
            lines[m1 + 1].ends_with(" (does not decode)"),
            "{}",
            lines[m1 + 1]
        );
        let tail = &lines[lines.len() - 3..];
        assert_eq!(
            tail,
            [
                "fixed things: 1 of 20 differ from boot: fixed.13",
                "references: 2 of 60 differ from boot: ref.m0.4 ref.m2.4",
                "harts stopped: h1",
            ]
        );
    }

    #[test]
    fn names_peek_and_poke_say_where_a_name_lies_its_length_its_writer_and_its_bytes() {
        let mut console = Console::boot().unwrap();
        let lines = shown(&mut console, "names counter.A");
        assert_eq!(
            lines,
            [
                "counter.A.0.label   at 0, 17 bytes, writer h0",
                "counter.A.0.bytes   at 17, 72 bytes, writer h0",
                "counter.A.1.label   at 89, 17 bytes, writer h0",
                "counter.A.1.bytes   at 106, 72 bytes, writer h0",
                "stage.counter.A.period at 2426, 8 bytes, writer h0",
                "stage.counter.A     at 2434, 72 bytes, writer h0",
            ]
        );
        let lines = shown(&mut console, "names fixed.1");
        assert_eq!(
            lines[0],
            "fixed.1             at 2274, 8 bytes, writer nobody in work, h0 in repair; \
             the page table of c"
        );
        assert_eq!(lines.len(), 11, "fixed.1 and fixed.10 to fixed.19");
        assert_eq!(shown(&mut console, "names zzz"), ["no name holds 'zzz'"]);
        assert_eq!(shown(&mut console, "names").len(), 159);
        let lines = shown(&mut console, "peek counter.m1.0.bytes");
        assert_eq!(
            lines,
            [
                "counter.m1.0.bytes  at 551, 72 bytes, writer m1",
                "  bytes: 00 00 00 00 00 00 00 00 ff ff ff ff ff ff ff ff 00 00 00 00 00 00 00 00 \
                 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 \
                 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 00 00 00 00 00 00 00",
                "  says:  value 0",
            ]
        );
        let lines = shown(&mut console, "poke 551 07");
        assert_eq!(
            lines,
            [
                "by hand: counter.m1.0.bytes, byte 0, at 551: 00 -> 07",
                "  counter.m1.0.bytes now says: 0700000000000000ffffffffffffffff0000000000000000\
                 000000000000000000000000000000000000000000000000 \
                 000000000000000000000000000000000100000000000000 (not a value)",
            ]
        );
        let lines = shown(&mut console, "stop h3");
        assert_eq!(
            lines,
            ["h3 is stopped: none of its entries is run from now on"]
        );
        let lines = shown(&mut console, "reset");
        assert_eq!(lines, ["booted again: period 0, nothing stopped"]);
    }
}
