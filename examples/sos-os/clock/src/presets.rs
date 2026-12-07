//! The presets: each a name for lengths that were measured, one table, said once.
//! `records/briefs/103`, decided 2: a preset is a name, the lengths of each of the two
//! builds, and beside them, in words, the machine they were measured on. `harts.md`, "How it
//! is built, in order", step 11; `records/briefs/87`, `125`, `145` and `147`.
//!
//! [`CAUTIOUS`] is the lengths measured on the first host, by the rule, and the one a build
//! takes when nothing else is asked; a number asked for is a period of the cautious shape,
//! scaled (`scale`). [`FAST`] is the optimised build's lengths that were measured to hold on
//! a second, faster host, where the first period a hart runs may record nothing. No length
//! is a guess: what is guessed is a margin, the cautious rule's doubling and the three over
//! two of the fast preset's program's second look.
//! Adding a preset is one entry of [`PRESETS`]: the reading, the refusal's sentence and the
//! tests take every name from the table.

use crate::lengths::Lengths;

/// The lengths of each kind of slice in each of the two builds: what a preset names, and
/// what a build is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Builds {
    /// The optimised build's, the one `cargo kernel` runs.
    pub optimised: Lengths,
    /// The unoptimised build's, the one `cargo kernel-dev` runs.
    pub unoptimised: Lengths,
}

/// A name for lengths that were measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    /// Its name, as `SOS_PERIOD` asks for it. No name begins with a digit, so none is read
    /// as a number.
    pub name: &'static str,
    /// Its lengths, in each build.
    pub lengths: Builds,
}

// How each length of the cautious preset is set, the rule (`records/briefs/87`, decided 3
// and 4, and `145`, decided 1 and 2): the longest that kind's entries were seen to take on
// any hart, from the edge's reading to the entry's end, in any period, a hart's first among
// them; to which is added the latest a trap was seen, its edge's reading past its slice's
// start; that sum doubled; and rounded up to a whole ten thousand counts, a thousandth of a
// second. The doubling is a guess, not a measure. The latest trap is taken kind-wise: the
// latest of every row of that kind in the measure's table, H0's and the members', both
// halves, in the periods the length is made from, not only of the row the longest entry is
// in.
//
// Three measures on the first host gave figures, each by this rule. Brief 87's, sixty runs
// of each build, gave the kernel's kinds, with the latest trap seen in any slice. Brief
// 125's, thirty runs of each build by breakpoints, gave the in slice, H0's drain, and the
// out slice, H0's send, when a send made six calls. Brief 145's, `against`'s mode `measure`,
// thirty runs of twelve periods of each build, gave every kind, the program's three among
// them, with the menu, the program and its lower screen in the period. A length is the
// rule taken of each measure apart, the largest of them: where an earlier measure gives
// more, its length stays, and nothing gets shorter (decided 2). An earlier measure's
// longest entry is not added to a later measure's latest trap (`records/briefs/147`,
// decided 5).
//
// The program's first look is two halves on a member's hart, the OS member's look and then
// the program member's, each in its own half: its length is twice the rule's of the longer
// half, with the kind's latest trap, which is no less than the rule's of H0's whole
// (decided 3).
//
// Each figure below is the longest entry and its kind's latest trap, in counts, of the
// measure named; `crate::tests` says each length a second time and holds it to them.

/// The cautious preset: the lengths measured on the emulator on a Windows PC doing nothing
/// else, the first host, an AMD Ryzen 7 5800X (`records/briefs/87`, `125` and `145`). The
/// one a build takes where `SOS_PERIOD` is unset.
pub const CAUTIOUS: Preset = Preset {
    name: "cautious",
    lengths: Builds {
        // A period is 4,500,000 counts, 0.45 s.
        optimised: Lengths {
            // The drain, brief 145's 37,178 and 21,043: 2 x 58,221 = 116,442. Brief 125's,
            // 32,330 and 21,493, gave 110,000.
            input: 120_000,
            // Brief 87's 246,002 and 25,885: 543,774. Brief 145's, 210,285 and 24,053,
            // give 470,000.
            first_look: 550_000,
            // Twice the longer half's, brief 145's 72,970 and 21,779, the first half's trap:
            // 2 x 190,000.
            program_first_look: 380_000,
            // Brief 145's 151,229 and 22,473: 347,404. Brief 87's gave 310,000.
            work: 350_000,
            // Brief 145's 68,589 and 22,352: 181,882.
            program_work: 190_000,
            // The send, brief 125's 142,747 and 20,313: 326,120. Brief 145's, 100,639 and
            // 20,781, a send of up to thirteen rows, give 250,000.
            out: 330_000,
            // Brief 87's 32,051 and 25,885: 115,872; brief 145's, 35,383 and 22,344, H0's
            // trap, give the same.
            second_look: 120_000,
            // Brief 145's 40,734 and 21,963: 125,394.
            program_second_look: 130_000,
            // Brief 145's 123,032 and 21,696, the kernel's vote and then the program's:
            // 289,456. Brief 87's gave 170,000.
            vote: 290_000,
            // Brief 145's 33,355 and 21,678, the kernel's and then the program's: 110,066.
            // Brief 87's gave 90,000.
            record: 120_000,
            // Brief 145's 210,562 and 26,704, a member's hart, the kernel's and then the
            // program's: 474,532. Brief 87's gave 390,000.
            repair: 480_000,
        },
        // A period is 13,130,000 counts, 1.313 s. Brief 145's figures were measured at
        // 4,000 milliseconds, so that no entry was cut; every kind's rule there gives more
        // than brief 87's and 125's.
        unoptimised: Lengths {
            // The drain, 204,416 and 23,449: 455,730. Brief 125's gave 280,000.
            input: 460_000,
            // 606,549 and 22,392: 1,257,882. Brief 87's gave 880,000.
            first_look: 1_260_000,
            // Twice the longer half's, 263,324 and 22,101, the first half's trap:
            // 2 x 580,000.
            program_first_look: 1_160_000,
            // 714,130 and 25,193: 1,478,646. Brief 87's gave 790,000.
            work: 1_480_000,
            // 335,783 and 21,995: 715,556.
            program_work: 720_000,
            // The send, 315,806 and 22,336: 676,284. Brief 125's gave 440,000.
            out: 680_000,
            // 134,876 and 25,189: 320,130. Brief 87's gave 250,000.
            second_look: 330_000,
            // 179,621 and 23,627: 406,496.
            program_second_look: 410_000,
            // 643,920 and 22,120: 1,332,080. Brief 87's gave 350,000.
            vote: 1_340_000,
            // 182,577 and 22,098: 409,350. Brief 87's gave 150,000.
            record: 410_000,
            // 583,113 and 22,525: 1,211,276. Brief 87's gave 770,000.
            repair: 1_220_000,
        },
    },
};

/// The fast preset: the optimised build's lengths that were measured to hold on the
/// emulator on a second host doing nothing else, an AMD Ryzen 7 7700X under Linux
/// (`records/briefs/147`, decided 1 and 2). They are no rule's: three hundred runs of
/// thirteen periods there, Bonk shown and played, lost the first period a hart ran in 294
/// and no other, and Bonk's round never stood still; the crate's README has the measure.
/// A period is 1,429,000 counts, about seven periods a second.
///
/// Where they come from is history. The kernel's scope's kinds are the cautious shape of
/// `records/briefs/87` and `125` at a hundred milliseconds; the program's first look and
/// work were set as long as the first look and the work; the out slice was that shape's
/// times thirteen over six. The program's second look was raised from 37,000, which had the
/// least room over its figure of the kinds held over theirs, to three over two of its longest
/// entry and latest trap in the second host's periods after a hart's first, 24,260 and 9,926:
/// 51,279, rounded up to 52,000. Brief 145's rule
/// of those later periods, three over two of each kind, did worse there: at lengths that do
/// not hold a hart's first period the first periods are lost, with that rule's shorter
/// lengths more of them were, and Bonk's first step was lost with them in some runs. That
/// was not looked into further.
///
/// Each length but the repair's is no less than its kind's longest entry and latest trap,
/// kind-wise, in the second host's later periods (`crate::tests` holds it). The repair's is
/// less: 120,000 against 138,650 and 9,120, the longest of 3,000 entries, and it held.
///
/// **The first period a hart runs may record nothing on it**: the emulator runs each piece
/// of code more slowly the first time, and these lengths do not allow for that, as the
/// cautious lengths do. A period that records nothing shows nothing false, and the next goes
/// on from the same round.
///
/// Its unoptimised lengths are the cautious ones. Nothing shorter was measured for that
/// build.
pub const FAST: Preset = Preset {
    name: "fast",
    lengths: Builds {
        // As measured to hold; beside each, the second host's figure of the periods after a
        // hart's first that it is held over: the longest entry and its kind's latest trap.
        optimised: Lengths {
            // The drain, 5,161 and 7,321.
            input: 33_000,
            // 71,388 and 7,367.
            first_look: 169_000,
            // As long as the first look; the longer half, 23,697 and 8,867.
            program_first_look: 169_000,
            // 15,916 and 7,699.
            work: 95_000,
            // As long as the work; 49,941 and 7,066.
            program_work: 95_000,
            // The send, 41,608 and 6,987.
            out: 220_000,
            // 14,394 and 8,977.
            second_look: 37_000,
            // Raised: 24,260 and 9,926, H0's trap, times three over two, 51,279.
            program_second_look: 52_000,
            // 11,898 and 7,186.
            vote: 52_000,
            // 10,097 and 7,447.
            record: 27_000,
            // Less than its figure, 138,650 and 9,120, and it held.
            repair: 120_000,
        },
        unoptimised: CAUTIOUS.lengths.unoptimised,
    },
};

/// Every preset, by name: the one table. A new preset, measured on another machine, is one
/// entry more, with the machine it was measured on said beside it.
pub const PRESETS: [Preset; 2] = [CAUTIOUS, FAST];
