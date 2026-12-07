//! The measure's table (`records/briefs/144`, decided 3): for each kind of slice, on H0 and
//! on a member's hart apart, and for a slice of two halves each half, the longest entry and
//! the latest trap in the first period a hart ran and after it, apart, with how many entries
//! each figure is of; how many were cut by the next edge, and of H0's drain and send how
//! many were not begun; the length the rule gives beside the build's. And of the out slice,
//! each count of rows a send wrote with how many sends wrote it and the longest of them.
//!
//! The form is fixed: its lines are every kind of slice the period has, in the period's
//! order, every hart that runs something in it and every part it runs, from `period`'s
//! one function of a slice and a hart, whatever a run gave; a line a run gave nothing for
//! says so. Every length is the clock's, of the build measured.
//!
//! The rule is the clock's README's, of its cautious preset: the longest entry
//! seen, in any period, a hart's first among them, and the latest trap seen, added, doubled
//! and rounded up to ten thousand counts. The longest and the latest are of the entries that
//! ended by themselves, at the hart's wait or the end; one cut or not begun is counted apart.
//! Here the rule is of each line apart, with the line's own latest trap; the clock's README
//! takes the latest trap kind-wise, the latest of every line of that kind, so a line's rule
//! may be less than its kind's length by the README.

use super::{length, parts_run, Ended, Entry, Part};
use sos_clock::{Clock, Slice};
use sos_period::SliceFor;
use sos_types::Hart;

/// What the rule rounds a length up to: ten thousand counts.
pub const ROUND: u64 = 10_000;

/// Who a line is of: H0, or the members' harts together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    /// H0.
    H0,
    /// H1, H2 and H3.
    Members,
}

impl Who {
    /// Both, in order.
    pub const ALL: [Who; 2] = [Who::H0, Who::Members];

    /// Whether `hart` is of it.
    pub fn has(self, hart: Hart) -> bool {
        (hart == Hart::H0) == (self == Who::H0)
    }
}

/// The longest entry, the latest trap and how many entries they are of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Figures {
    /// The longest entry, in counts.
    pub longest: Option<u64>,
    /// The latest trap, in counts past its part's start.
    pub latest: Option<u64>,
    /// How many entries.
    pub entries: u64,
}

/// One line of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    /// The kind of slice: the first slice of the period of that kind.
    pub slice: Slice,
    /// Whose.
    pub who: Who,
    /// Which part.
    pub part: Part,
    /// In the first period a hart ran.
    pub first: Figures,
    /// After it.
    pub after: Figures,
    /// How many were cut by the next edge.
    pub cut: u64,
    /// How many were not begun.
    pub not_begun: u64,
    /// The length the rule gives, where an entry ended by itself.
    pub rule: Option<u64>,
    /// The length the build has.
    pub build: u64,
}

/// One count of rows of the out slice's table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sends {
    /// How many rows.
    pub rows: u64,
    /// How many sends wrote that many.
    pub sends: u64,
    /// The longest of them, from its trap to its wait or the end.
    pub longest: u64,
    /// The longest from its trap to its last row's write.
    pub to_last_row: Option<u64>,
}

/// The table's lines, of `runs`, each the entries of one run, by `clock`: for each kind of
/// slice in the period's order, its first slice standing for it, each of H0 and the members
/// that runs something in a slice of that kind, and each part it runs.
pub fn lines(clock: &Clock, runs: &[&[Entry]]) -> Vec<Line> {
    let mut kinds: Vec<Slice> = Vec::new();
    for slice in Slice::every() {
        if !kinds.iter().any(|one| kind(*one) == kind(slice)) {
            kinds.push(slice);
        }
    }
    let mut lines = Vec::new();
    for slice in kinds {
        for who in Who::ALL {
            for part in Part::ALL {
                let runs_it = Slice::every()
                    .filter(|one| kind(*one) == kind(slice))
                    .any(|one| {
                        Hart::ALL
                            .into_iter()
                            .filter(|hart| who.has(*hart))
                            .any(|hart| parts_run(one, hart).contains(&part))
                    });
                if runs_it {
                    lines.push(line(clock, runs, slice, who, part));
                }
            }
        }
    }
    lines
}

/// The line of the kind of `slice`, `who`'s, its part `part`, of `runs`.
fn line(clock: &Clock, runs: &[&[Entry]], slice: Slice, who: Who, part: Part) -> Line {
    let mut line = Line {
        slice,
        who,
        part,
        first: Figures::default(),
        after: Figures::default(),
        cut: 0,
        not_begun: 0,
        rule: None,
        build: length(clock, slice, part),
    };
    let its = runs.iter().flat_map(|run| run.iter()).filter(|entry| {
        kind(entry.slice) == kind(slice) && who.has(entry.hart) && entry.part == part
    });
    for entry in its {
        match entry.ended {
            Ended::Cut => line.cut = line.cut.saturating_add(1),
            Ended::NotBegun => line.not_begun = line.not_begun.saturating_add(1),
            Ended::Waited | Ended::TheEnd => {
                let figures = if entry.first {
                    &mut line.first
                } else {
                    &mut line.after
                };
                figures.longest = Some(
                    figures
                        .longest
                        .map_or(entry.took, |one| one.max(entry.took)),
                );
                figures.latest = Some(figures.latest.map_or(entry.late, |one| one.max(entry.late)));
                figures.entries = figures.entries.saturating_add(1);
            }
        }
    }
    let most = |a: Option<u64>, b: Option<u64>| a.max(b);
    line.rule = most(line.first.longest, line.after.longest).map(|longest| {
        rule(
            longest,
            most(line.first.latest, line.after.latest).unwrap_or(0),
        )
    });
    line
}

/// The out slice's table: each count of rows a send that ended by itself wrote, in order,
/// of `runs`.
pub fn sends(runs: &[&[Entry]]) -> Vec<Sends> {
    let mut all: Vec<Sends> = Vec::new();
    let sent = runs.iter().flat_map(|run| run.iter()).filter(|entry| {
        entry.slice.is() == SliceFor::Out && matches!(entry.ended, Ended::Waited | Ended::TheEnd)
    });
    for entry in sent {
        match all.iter_mut().find(|one| one.rows == entry.rows) {
            Some(one) => {
                one.sends = one.sends.saturating_add(1);
                one.longest = one.longest.max(entry.took);
                one.to_last_row = one.to_last_row.max(entry.to_last_row);
            }
            None => all.push(Sends {
                rows: entry.rows,
                sends: 1,
                longest: entry.took,
                to_last_row: entry.to_last_row,
            }),
        }
    }
    all.sort_by_key(|one| one.rows);
    all
}

/// The length the rule gives of the longest entry `longest` and the latest trap `latest`:
/// added, doubled and rounded up to [`ROUND`].
pub fn rule(longest: u64, latest: u64) -> u64 {
    longest
        .saturating_add(latest)
        .saturating_mul(2)
        .div_ceil(ROUND)
        .saturating_mul(ROUND)
}

/// The table's head: its columns, and the line under them.
pub const HEAD: &str = "| Slice | Hart | Part | First: longest | First: latest | First: entries \
| After: longest | After: latest | After: entries | Cut | Not begun | Rule | Build |\n\
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |";

/// The out slice's table's head.
pub const SENDS_HEAD: &str = "| Rows | Sends | Longest send | Longest to its last row |\n\
| --- | --- | --- | --- |";

/// The table of `lines`, with its head, a line each.
pub fn text(lines: &[Line]) -> String {
    let mut table = HEAD.to_string();
    for line in lines {
        let who = match line.who {
            Who::H0 => "H0",
            Who::Members => "H1-H3",
        };
        let part = match line.part {
            Part::Whole => "whole",
            Part::FirstHalf => "first half",
            Part::SecondHalf => "second half",
        };
        let cells = [
            kind(line.slice).to_string(),
            who.to_string(),
            part.to_string(),
            maybe(line.first.longest),
            maybe(line.first.latest),
            counts(line.first.entries),
            maybe(line.after.longest),
            maybe(line.after.latest),
            counts(line.after.entries),
            counts(line.cut),
            counts(line.not_begun),
            maybe(line.rule),
            counts(line.build),
        ];
        table.push_str(&format!("\n| {} |", cells.join(" | ")));
    }
    table
}

/// The out slice's table of `sends`, with its head, a line each.
pub fn sends_text(sends: &[Sends]) -> String {
    let mut table = SENDS_HEAD.to_string();
    for one in sends {
        table.push_str(&format!(
            "\n| {} | {} | {} | {} |",
            one.rows,
            counts(one.sends),
            counts(one.longest),
            maybe(one.to_last_row)
        ));
    }
    table
}

/// A count in figures, or a dash where there is none.
fn maybe(count: Option<u64>) -> String {
    count.map_or_else(|| "-".to_string(), counts)
}

/// A count in figures, with a comma between each three from the right.
pub fn counts(count: u64) -> String {
    let digits = count.to_string();
    let mut said = String::with_capacity(digits.len().saturating_mul(2));
    let len = digits.len();
    for (at, digit) in digits.chars().enumerate() {
        let left = len.saturating_sub(at);
        if at > 0 && left.checked_rem(3) == Some(0) {
            said.push(',');
        }
        said.push(digit);
    }
    said
}

/// The name of the kind of slice `slice` is, as the clock's README names it.
pub fn kind(slice: Slice) -> &'static str {
    match slice.is() {
        SliceFor::In => "in",
        SliceFor::FirstLook => "first look",
        SliceFor::ProgramFirstLook => "program's first look",
        SliceFor::Work(_) => "work",
        SliceFor::ProgramWork => "program's work",
        SliceFor::Out => "out",
        SliceFor::SecondLook => "second look",
        SliceFor::ProgramSecondLook => "program's second look",
        SliceFor::Vote => "vote, kernel's then program's",
        SliceFor::Record => "record, kernel's then program's",
        SliceFor::Repair(_) => "repair, kernel's then program's",
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use crate::measure::Ended;
    use sos_clock::THIS_BUILD;

    /// The first slice of a period that is for `is`.
    fn slice(is: fn(SliceFor) -> bool) -> Slice {
        Slice::every().find(|slice| is(slice.is())).unwrap()
    }

    /// An entry of `hart` in `slice`'s `part`, of its first period or not, that took `took`
    /// after a trap `late` late, ended as `ended`.
    fn entry(
        hart: Hart,
        slice: Slice,
        part: Part,
        first: bool,
        late: u64,
        took: u64,
        ended: Ended,
    ) -> Entry {
        Entry {
            hart,
            period: if first { 2 } else { 3 },
            slice,
            part,
            late,
            took,
            ended,
            rows: 0,
            to_last_row: None,
            first,
        }
    }

    #[test]
    fn a_count_is_said_with_a_comma_between_each_three() {
        assert_eq!(counts(0), "0");
        assert_eq!(counts(999), "999");
        assert_eq!(counts(1_000), "1,000");
        assert_eq!(counts(142_747), "142,747");
        assert_eq!(counts(4_610_000), "4,610,000");
    }

    /// The table is its head and a line for each, every line of thirteen cells; a figure
    /// that is not is a dash. The out slice's table is its head and a line for each count.
    #[test]
    fn the_table_is_its_head_and_a_line_of_thirteen_cells_each() {
        let vote = slice(|is| is == SliceFor::Vote);
        let run = [entry(
            Hart::H1,
            vote,
            Part::Whole,
            false,
            9_000,
            50_000,
            Ended::Waited,
        )];
        let lines = lines(&THIS_BUILD, &[&run]);
        let table = text(&lines);
        let rows: Vec<&str> = table.lines().collect();
        assert_eq!(rows.len(), lines.len() + 2);
        assert_eq!(rows[..2].join("\n"), HEAD);
        for row in &rows {
            assert_eq!(row.matches('|').count(), 14, "{row}");
        }
        let members = lines
            .iter()
            .position(|line| line.slice == vote && line.who == Who::Members)
            .unwrap();
        assert_eq!(
            rows[members + 2],
            format!(
                "| vote, kernel's then program's | H1-H3 | whole | - | - | 0 | 50,000 | 9,000 | 1 \
                 | 0 | 0 | 120,000 | {} |",
                counts(length(&THIS_BUILD, vote, Part::Whole))
            )
        );
        let sent = [Sends {
            rows: 9,
            sends: 2,
            longest: 45_000,
            to_last_row: Some(41_000),
        }];
        assert_eq!(
            sends_text(&sent),
            format!("{SENDS_HEAD}\n| 9 | 2 | 45,000 | 41,000 |")
        );
    }

    #[test]
    fn the_rule_adds_doubles_and_rounds_up_to_ten_thousand() {
        assert_eq!(rule(142_747, 20_313), 330_000);
        assert_eq!(rule(32_330, 21_493), 110_000);
        assert_eq!(rule(4_000, 1_000), 10_000);
        assert_eq!(rule(0, 0), 0);
        assert_eq!(rule(5_000, 0), 10_000);
        assert_eq!(rule(5_001, 0), 20_000);
    }

    /// The form is fixed: every kind of slice, in the period's order, once, with a line for
    /// each of H0 and the members that runs something in it, and each part they run; a run
    /// that gave nothing has every line, with no figures.
    #[test]
    fn the_table_has_a_line_for_each_kind_whose_and_part_whatever_the_run_gave() {
        let lines = lines(&THIS_BUILD, &[&[]]);
        let mut want = Vec::new();
        let mut kinds: Vec<&str> = Vec::new();
        for slice in Slice::every() {
            if kinds.contains(&kind(slice)) {
                continue;
            }
            kinds.push(kind(slice));
            for who in Who::ALL {
                for part in Part::ALL {
                    let runs = Slice::every()
                        .filter(|one| kind(*one) == kind(slice))
                        .any(|one| {
                            Hart::ALL
                                .into_iter()
                                .filter(|hart| who.has(*hart))
                                .any(|hart| parts_run(one, hart).contains(&part))
                        });
                    if runs {
                        want.push((kind(slice), who, part));
                    }
                }
            }
        }
        let got: Vec<(&str, Who, Part)> = lines
            .iter()
            .map(|line| (kind(line.slice), line.who, line.part))
            .collect();
        assert_eq!(got, want);
        assert_eq!(kinds.len(), 11);
        assert!(got.contains(&("program's first look", Who::Members, Part::FirstHalf)));
        assert!(got.contains(&("program's first look", Who::Members, Part::SecondHalf)));
        assert!(got.contains(&("program's first look", Who::H0, Part::Whole)));
        assert!(!got
            .iter()
            .any(|(kind, who, _)| *kind == "in" && *who == Who::Members));
        for line in &lines {
            assert_eq!(line.first, Figures::default());
            assert_eq!(line.after, Figures::default());
            assert_eq!(line.rule, None);
            assert_eq!(line.build, length(&THIS_BUILD, line.slice, line.part));
        }
    }

    /// Each line's figures are of its entries: the longest and the latest of those that
    /// ended by themselves, in the first period and after it apart, over every run; those
    /// cut or not begun counted apart; and the rule of the longest and latest of both.
    #[test]
    fn a_line_s_figures_are_its_entries_first_and_after_apart_and_the_rule_of_both() {
        let vote = slice(|is| is == SliceFor::Vote);
        let first_run = [
            entry(
                Hart::H1,
                vote,
                Part::Whole,
                true,
                9_000,
                50_000,
                Ended::Waited,
            ),
            entry(
                Hart::H2,
                vote,
                Part::Whole,
                false,
                12_000,
                11_000,
                Ended::Waited,
            ),
            entry(
                Hart::H3,
                vote,
                Part::Whole,
                false,
                30_000,
                99_000,
                Ended::Cut,
            ),
            entry(
                Hart::H0,
                vote,
                Part::Whole,
                false,
                4_000,
                7_000,
                Ended::Waited,
            ),
        ];
        let second_run = [entry(
            Hart::H3,
            vote,
            Part::Whole,
            false,
            2_000,
            13_000,
            Ended::Waited,
        )];
        let lines = lines(&THIS_BUILD, &[&first_run, &second_run]);
        let members = lines
            .iter()
            .find(|line| line.slice == vote && line.who == Who::Members)
            .unwrap();
        assert_eq!(
            members.first,
            Figures {
                longest: Some(50_000),
                latest: Some(9_000),
                entries: 1
            }
        );
        assert_eq!(
            members.after,
            Figures {
                longest: Some(13_000),
                latest: Some(12_000),
                entries: 2
            }
        );
        assert_eq!((members.cut, members.not_begun), (1, 0));
        assert_eq!(members.rule, Some(rule(50_000, 12_000)));
        let h0 = lines
            .iter()
            .find(|line| line.slice == vote && line.who == Who::H0)
            .unwrap();
        assert_eq!(h0.after.entries, 1);
        assert_eq!(h0.first.entries, 0);
        assert_eq!(h0.rule, Some(rule(7_000, 4_000)));
    }

    /// The rule's latest trap is the later of both periods' wherever it was seen: where the
    /// first period's trap is the later, the rule takes it, not the later periods'.
    #[test]
    fn the_rule_s_latest_trap_is_the_first_period_s_where_that_is_the_later() {
        let vote = slice(|is| is == SliceFor::Vote);
        let run = [
            entry(
                Hart::H1,
                vote,
                Part::Whole,
                true,
                21_000,
                10_000,
                Ended::Waited,
            ),
            entry(
                Hart::H2,
                vote,
                Part::Whole,
                false,
                6_000,
                40_000,
                Ended::Waited,
            ),
        ];
        let lines = lines(&THIS_BUILD, &[&run]);
        let members = lines
            .iter()
            .find(|line| line.slice == vote && line.who == Who::Members)
            .unwrap();
        assert_eq!(members.first.latest, Some(21_000));
        assert_eq!(members.after.latest, Some(6_000));
        assert_eq!(members.rule, Some(rule(40_000, 21_000)));
        assert_ne!(rule(40_000, 21_000), rule(40_000, 6_000));
    }

    /// The out slice's table: each count of rows a send wrote, in order, with how many sends
    /// wrote it, the longest, and the longest to its last row; a send not begun wrote none
    /// and is not among them.
    #[test]
    fn the_sends_are_counted_by_their_rows_with_the_longest_of_each() {
        let out = slice(|is| is == SliceFor::Out);
        let send = |rows, took, last, ended| Entry {
            rows,
            to_last_row: last,
            ..entry(Hart::H0, out, Part::Whole, false, 1_000, took, ended)
        };
        let run = [
            send(9, 40_000, Some(38_000), Ended::Waited),
            send(12, 70_000, Some(69_000), Ended::Waited),
            send(9, 45_000, Some(41_000), Ended::Waited),
            send(10, 52_000, Some(50_500), Ended::TheEnd),
            send(0, 900, None, Ended::NotBegun),
        ];
        assert_eq!(
            sends(&[&run]),
            [
                Sends {
                    rows: 9,
                    sends: 2,
                    longest: 45_000,
                    to_last_row: Some(41_000)
                },
                Sends {
                    rows: 10,
                    sends: 1,
                    longest: 52_000,
                    to_last_row: Some(50_500)
                },
                Sends {
                    rows: 12,
                    sends: 1,
                    longest: 70_000,
                    to_last_row: Some(69_000)
                },
            ]
        );
    }
}
