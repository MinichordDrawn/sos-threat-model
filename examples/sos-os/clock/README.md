# sos-clock

Where a reading of the machine's counter is in time: the period, the slice of the period,
and the reading at which that slice ends. `protocol.md`, "One period", and `spaces.md`,
"Entering user mode": an observer takes the period from the counter by the same function
the kernel uses, so the function is here, once, for both.

A period is cut into `SLICES` slices: one for each of `period`'s slices, in their order
(`harts.md`, "One period, on four harts", as `edge.md` changes it): in, the first look, the
program's first look, the work of each row of the step table, the program's work, out, the
second look, the program's second look, the vote, the record, and each hart's repair. With
one row, one program and four harts that is fourteen, worked out by `period` from its lists
and written nowhere (`records/briefs/135`). Each kind of slice has a length of its own, `Lengths`
(`src/lengths.rs`), and a period is as long as its slices together (`records/briefs/87`).
A `Clock` is the table worked out from them when the crate is built: where each slice
starts in the period. There is one for each build, `OPTIMISED` and `UNOPTIMISED`, and
`THIS_BUILD` is the one a build runs by, which the build alone chooses, by whether its debug
assertions are on: the optimised kernels and their user programs, built by the profiles
`release` and `user`, have none; the unoptimised, built by `dev` and `user-dev`, have them.
So a kernel and the programs it enters take their time from one clock. The five free
functions `at`, `start_of`, `start_after`, `past_start` and `in_first_half` are
`THIS_BUILD`'s; `against`, which holds either build's kernel from the host, asks the clock
of the build it holds.

## The period, an argument of the build

Which lengths the two clocks have is an argument of the build (`records/briefs/103`): the
variable `SOS_PERIOD`, which the crate reads where it is compiled, by `option_env!`, and no
crate's code reads anywhere else. It is a preset's name, or a whole number of milliseconds;
unset, it is the preset `cautious`. `src/lib.rs` reads it, once: `SET` is what it was set
to, or nothing where it was unset; `SAID` is the text, by `src/asked.rs`'s `said`, the
cautious preset's name where it was unset; and `ASKED` is each build's lengths, which
`asked.rs`'s `read` makes of the text, or refuses it, and a refusal's sentence says what
was asked, why it is no period and what is allowed. Boot's build says `SET` where it
refuses an image of another clock, so unset is said as unset. `said` and `read` are
`const fn`s, and the three are constants, so a text that
asks for no period does not compile, and the compiler prints the sentence:

    error[E0080]: evaluation panicked: SOS_PERIOD is "297ms", a number with something after
    it. It may be unset, which is the preset cautious; or a preset's name: cautious fast;
    or a whole number of milliseconds from 4 to 1844674407370955.

Refused are: empty; zero; a name that is no preset's; a number with anything after it; a
number so small that a kind's length in a build would be no counts (below 4: at 3 the
unoptimised build's second look, 330,000 counts of 13,130,000, the shortest kind for its
period, would be scaled to 753 counts, and the optimised build's in, second look and record,
120,000 of 4,500,000, to 800, each rounded down to none); one too large for the counter
(above 1,844,674,407,370,955). Nothing is clamped and nothing falls back.
The compiler tells Cargo it read the variable, so a change of it compiles the clock again,
and every program that holds it. The crate has no build script: one would change how Cargo
names the crate's compiled code, and with it the bytes of every kernel, which with the
variable unset are the bytes they were.

The presets are one table, `PRESETS` (`src/presets.rs`): a name and each build's lengths,
with the machine they were measured on said beside them. There are two, and no length of
either is a guess; what is guessed is a margin: the cautious rule's doubling, and the
three over two of the fast preset's program's second look.

`CAUTIOUS` is the first host's lengths, by the rule: each kind's longest entry and its
latest trap, added, doubled and rounded up to ten thousand counts, a hart's first period
among the periods measured. The rule is taken of each measure of the kind on that host
apart, and the length is the largest of them, so nothing measured before got shorter
(`records/briefs/145`, decided 1 and 2): an earlier measure's longest entry is not added to
a later measure's latest trap (`records/briefs/147`, decided 5). The latest trap
is taken kind-wise: the latest of every row of that kind in the measure's table, H0's and
the members', both halves, not only of the row the longest entry is in. The program's first
look, two halves on a member's hart, is twice the rule's of the longer half. In counts:

| Kind | Optimised | Unoptimised |
| --- | --- | --- |
| in | 120,000 | 460,000 |
| first look | 550,000 | 1,260,000 |
| program's first look | 380,000 | 1,160,000 |
| work | 350,000 | 1,480,000 |
| program's work | 190,000 | 720,000 |
| out | 330,000 | 680,000 |
| second look | 120,000 | 330,000 |
| program's second look | 130,000 | 410,000 |
| vote | 290,000 | 1,340,000 |
| record | 120,000 | 410,000 |
| repair, each hart's | 480,000 | 1,220,000 |
| a period | 4,500,000, 0.45 s | 13,130,000, 1.313 s |

In the optimised build the first look and the out slice keep the lengths of earlier
measures, which give more than this one; the second look's is the same by both; every other
length, and every length of the unoptimised build, is the last measure's.

`FAST` is the optimised build's lengths that were measured to hold on the second host, an
AMD Ryzen 7 7700X under Ubuntu 24.04 on QEMU 11.1.0, doing nothing else
(`records/briefs/147`, decided 1 and 2). They are no rule's. Its lengths are 33,000 for the
in slice, 169,000 the first look, 169,000 the program's first look, 95,000 the work, 95,000
the program's work, 220,000 the out slice, 37,000 the second look, 52,000 the program's
second look, 52,000 the vote, 27,000 the record and 120,000 each repair: a period of
1,429,000 counts, about seven periods a second. Its unoptimised lengths are the cautious
ones. **The first period a hart runs may record nothing on it**, since the emulator runs
code more slowly the first time and these lengths do not allow for it: nothing false is
shown, and the next period goes on from the same round.

The measure it rests on: the optimised kernel on the second host, each run of thirteen
periods typed by a script, the menu's first choice taken so that bonk is shown, a key of a
paddle, the end key, which brings the menu back, and `exit`. A period is lost where it
records nothing; bonk's round stands still where it does not move from one period to the
next while bonk is shown, six such pairs in a run that shows bonk for seven periods. The lengths in thousands of counts, in the
order in, first look, program's first look, work, program's work, out, second look,
program's second look, vote, record, repair:

| Trial | Lengths | Period | Runs | Periods lost | bonk's round stood still |
| --- | --- | --- | --- | --- | --- |
| Brief 145's rule, three over two | 25, 119, 98, 36, 86, 98, 36, 52, 29, 27, 222 | 1,494,000 | 300 | the first two in 300; the third too in 8; the tenth in 1 | in 16 pairs of 1,785 |
| The same rule, doubled | 25, 158, 132, 48, 115, 98, 47, 69, 39, 36, 296 | 1,951,000 | 100 | the first in 100; the second too in 94 | in none of 600 |
| The cautious shape at a quarter, no kind under three over two | 30, 137, 98, 87, 86, 98, 36, 52, 72, 30, 222 | 1,614,000 | 100 | the first in 100 | in 23 pairs of 600 |
| The lengths it had | 33, 169, 169, 95, 95, 220, 37, 37, 52, 27, 120 | 1,414,000 | 100 | the first in 96 | in none of 600 |
| The lengths it had, again | the same | 1,414,000 | 300 | the first in 292 | in 1 pair of 1,800 |
| **The lengths it had, the program's second look raised** | **33, 169, 169, 95, 95, 220, 37, 52, 52, 27, 120** | **1,429,000** | **300** | **the first in 294, and no other** | **in none of 1,800** |

The last row is the preset. A period that records nothing shows nothing false. Brief 145
made the fast lengths by a rule from the second host's periods after a hart's first, the
first row: it did worse. At lengths that do not hold a hart's first period, the first
periods are lost; with the rule's shorter lengths more of them were, and bonk's first step
was lost with them in some runs. That was not looked into further.

Where the preset's lengths come from is history. The kernel's scope's kinds are the
cautious shape of briefs 87 and 125 at a hundred milliseconds; the program's first look and
work were set as long as the first look and the work; the out slice was that shape's, times
thirteen over six. The program's second look is three over two of its longest entry and
latest trap in the second host's periods after a hart's first, 24,260 and 9,926, H0's trap,
51,279, rounded up to 52,000: at 37,000 it had the least room over its figure of the kinds
that are held over theirs.
Every length but the repair's is no less than its kind's longest entry and latest trap,
kind-wise, in those later periods (the second host's optimised table below). The repair's
is less: 120,000 against 138,650 and 9,120, the longest of 3,000 entries, and it held.
Tests hold the lengths, that each but the repair's is no less than its figure, and that no
fast length is longer than the cautious one of its kind.

A number scales the cautious shape (`src/scale.rs`): each kind's length is that build's
cautious length times the asked period over the cautious period, rounded down to a whole
thousand counts, so the period, their sum, is never longer than asked. Each build's
cautious period, asked for in whole milliseconds, 450 and 1,313, gives that build its
cautious lengths, which a test holds. The least number allowed is 4, since the shortest
kinds for their period are now a larger share of it than the unoptimised record was.

Each program built for the machine carries the lengths of its clock as eleven symbols of its
own, absolute numbers in no section, named `sos_clock_` and the kind (`src/carried.rs`,
`CARRIED`): the macro `carry!` makes them, which `sos-machine` calls for boot and the four
kernels and the user programs' machine half for the six, and each program's link asks for
them by name. Boot's build reads each image's from its file and refuses one not its own;
boot's link holds its own to the same; the tool beside the machine reads boot's. `carried`
reads a file's symbols back into `Lengths`.

## Where a reading lies

A reading is a `Reading`, the type a program's read of the counter makes, by its one maker,
`Reading::from_counter`, and the clock takes no bare number (`records/briefs/71`, decided 3).
`at` gives a reading's `When`: its period, by one division by the period's length, which a
`NonZeroU64` holds never zero; its `Slice`, looked up in the table by one walk of its fourteen
starts, not divided out; and where that slice ends, an `EdgeAt`, which the clock makes only
from a reading, or as never. A `Slice` is made only there, or by `Slice::every`, which walks
a period's slices in order with no reading made up, so its number and what it is for always
agree: `Slice::get` gives its number, `Slice::is` what it is for, `period`'s `SliceFor`, and
`Slice::runs` what a hart runs in it, by `period`'s one function of the slice and the hart.
A clock's `start` and `end` give where a slice starts and ends in its period. `start_of`
gives where a period starts, and `start_after` where the period after a reading's starts,
which is what a hart's kernel, after its first line, sets the timer to.
`When::slices_before` gives how many whole slices the counter passed before a reading's
slice began, and `past_start` how many counts a reading is past its slice's start: how late
an edge was, for whoever measures it. `in_first_half` says whether a reading lies in the
first half of its slice, past the slice's start by less than half its length: H0's send,
which is not ended at its edge, begins only there (`edge.md`, "A period, with the edge"),
and the program's step copies the kernel's things only there. A `When` carries its slice's
`middle` too, the first reading past the first half: where a member's hart, in the
program's first look, sets its timer to end the OS member's look and begin the program
member's (`records/briefs/135`). No
kernel keeps a count of its edges. Nothing is stored and nothing is counted: the same
reading always gives the same answer, and no reading overflows.

The table is worked out by a `const fn`, `Clock::of`, from `Lengths::at_place`, the crate's
one saying of which kind lies at which place, by where a place lies from either end of the
period, since `period`'s own list is no `const fn`. A test holds it to `period`'s own order:
at every place, of lengths whose kinds all differ, it gives the length of the field that
names the kind `period` gives there, so two kinds swapped do not pass. Every count of a whole
period lies in one slice and none in two or in none. Lengths with a slice of no counts, or
a period past the counter, make no clock, and the build's constants do not build from them.

## The cautious lengths, measured

The first measure of them, brief 87's. It still gives the optimised build's first look, 550,000 counts, and its second
look, 120,000, which the last measure gives too; every other length it gave is now longer.
It is kept as the history it is.

Measured on the emulator by a variant of the kernels that keeps each edge's reading and
prints it with the reading at the end of the entry it began; a trap's lateness is the
edge's reading past its slice's start (`records/briefs/87-handback.md`). Sixty runs of each
build, on a machine doing nothing else: thirty before the clock changed, when a period was a
second cut into ten equal slices, and thirty on the first lengths. The longest entry of each
kind on any hart, in counts, in a hart's first period and after it:

| Kind | Optimised, first | Optimised, after | Unoptimised, first | Unoptimised, after |
| --- | --- | --- | --- | --- |
| first look | 246,002 | 94,650 | 399,942 | 138,122 |
| work | 125,335 | 45,258 | 353,516 | 108,725 |
| second look | 32,051 | 18,413 | 84,896 | 52,577 |
| vote | 55,637 | 11,813 | 137,184 | 26,180 |
| record | 15,292 | 3,636 | 35,964 | 16,322 |
| repair, a member's hart | 165,639 | 90,399 | 346,750 | 185,279 |
| repair, H0 | 40,464 | 15,127 | 116,962 | 68,049 |
| line | 8,731 | 4,266 | 35,364 | 10,193 |
| latest trap after its edge | 22,514 | 25,885 | 36,536 | 26,539 |

The optimised work after the first period, 45,258, was seen in the runs on the first
lengths, whose first period's work was cut in every run; in steady periods it took 13,176 at
most. The line's slice measured above is gone (`records/briefs/94`).

A trap was taken about 8,000 to 9,000 counts after its edge in the middle. Each length is
the longest entry seen, in any period, a hart's first among them, with the latest trap seen
in any period added, doubled, and rounded up to ten thousand counts: the doubling is a guess.
Decided 3 of the brief took every kind but the first look from the periods after a hart's
first; those lengths, a period of 1,850,000 counts, lost the optimised build's first period
in all of thirty runs, its work cut in every one, so the margin was raised to the first
period's figures for every kind.

## The in and out slices, measured (brief 125)

This measure still gives the optimised build's out slice, 330,000 counts; the last measure
gives more for the other three. It is kept as the history it is.

The in slice, first in every period, is H0's drain, and the out slice, before the second
look, H0's send, which made six calls of the firmware when it was measured, and a seventh,
the leaving, where it asks the end. Each was as long as the vote's, a
guess, until both were measured (`records/briefs/125`): by breakpoints through the
emulator's debug stub, `SOS_PERIOD` unset, from H0's trap in the slice to the piece's last
write, thirty runs of each build on the first host, the PC the lengths above were measured
on, an AMD Ryzen 7 5800X under Windows 11, doing nothing else; and a hundred on a second, an
AMD Ryzen 7 7700X under Ubuntu 24.04; both on QEMU 11.1.0. In counts:

| Piece, build | First host: longest | latest trap | Length | Second host: longest | latest trap | The rule there |
| --- | --- | --- | --- | --- | --- | --- |
| send, optimised | 142,747 | 20,313 | 330,000 | 57,597 | 7,836 | 140,000 |
| send, unoptimised | 195,705 | 22,102 | 440,000 | 174,399 | 8,034 | 370,000 |
| drain, optimised | 32,330 | 21,493 | 110,000 | 26,479 | 6,414 | 70,000 |
| drain, unoptimised | 115,565 | 20,522 | 280,000 | 85,579 | 12,405 | 200,000 |

The lengths are the first host's, by the rule of the others: the longest entry and the
latest trap, added, doubled and rounded up to ten thousand counts. So each piece, begun in
the first half of its slice, as `edge.md`'s "A period, with the edge" asks, was measured to
fit in the half left. The second host's figures are a second machine's measure, said beside
them: on them the rule would give less. On the first host a run's first send took 73,972 to
77,958 counts in the optimised build, and one later send of 180 took 142,747, as one of 150
took 157,727 in an earlier measure there; every other later send took under 43,000. On the
second a first send took 46,865 to 52,222, and the longest of 600 was 57,597. The out slice
was then longer than the vote's, and the in slice shorter.

Those sends made six calls. With the lower screen a send made thirteen at most
(`records/briefs/141`), so the out slice was a guess until the last measure: each preset's
length above times thirteen over six, rounded up to ten thousand counts, 720,000 in the
optimised build and 960,000 in the unoptimised for the cautious preset, and 220,000 for the
fast preset's optimised build. That guess is gone from the cautious preset: the last
measure's longest send, of up to thirteen rows, fits the optimised build's 330,000 by the
rule, and gives the unoptimised build 680,000. The fast preset keeps 220,000, no longer a
guess but measured to hold (`records/briefs/147`).

With the line's slice taken out and the in and out slices put in as measured, a period was
3,240,000 counts in the optimised build and 6,220,000 in the unoptimised. With the
program's three slices guessed, each as long as the kernel's kind of its phase
(`records/briefs/135`), it was 4,220,000 and 8,140,000; with the out slice's guess,
4,610,000 and 8,660,000. The fast preset was then the cautious shape of the kernel's kinds
at a hundred milliseconds, scaled, with the same guesses, a period of 1,414,000.

## The lengths measured with the program (brief 145)

The cautious preset's lengths are now this measure's, but for the three the sections above
still give; the fast preset's are those measured to hold, above, which this measure's
second host's figures are held beside. It was made by `against`'s mode `measure` (`against/README.md`): a run of the
kernel and the tool beside it, the emulator stopped by its debug stub at each hart's every
edge and every entry's end, so each entry of each kind is timed on each hart, from the
edge's reading to its end, and each trap's lateness, the edge's reading past its slice's
start, is kept, a hart's first period apart from the periods after it. Each run is twelve
periods and ends by `exit` chosen from the menu, so the menu, the program shown and its
lower screen, and bonk, are in the periods measured. Two hosts, each doing nothing else, on
QEMU 11.1.0: the first host, an AMD Ryzen 7 5800X under Windows 11, the PC every cautious
length was measured on, thirty runs of each build; the second, an AMD Ryzen 7 7700X under
Ubuntu 24.04, a hundred runs of each. The optimised build was measured at
`SOS_PERIOD=1000`, and the unoptimised at 4000 on the first host and 2000 on the second, so
that no entry was cut: in every table below none was cut and none not begun.

In counts, the longest entry and the latest trap of each row, in a hart's first period and
in the periods after it. A member's hart is any of H1 to H3; the program's first look on a
member's hart is two halves; the vote, the record and the repair each hold the kernel's
entry and then the program's.

The first host, optimised:

| Kind | Hart | First: longest | First: latest | After: longest | After: latest |
| --- | --- | --- | --- | --- | --- |
| in | H0 | 37,178 | 20,519 | 9,875 | 21,043 |
| first look | H0 | 109,641 | 17,494 | 20,148 | 21,283 |
| first look | member's | 210,285 | 18,882 | 109,548 | 24,053 |
| program's first look | H0 | 65,070 | 20,530 | 26,860 | 20,982 |
| program's first look, first half | member's | 44,515 | 19,188 | 39,038 | 21,779 |
| program's first look, second half | member's | 72,970 | 21,398 | 36,873 | 21,376 |
| work | H0 | 144,424 | 17,825 | 23,547 | 22,473 |
| work | member's | 151,229 | 19,254 | 23,412 | 22,473 |
| program's work | member's | 22,480 | 21,998 | 68,589 | 22,352 |
| out | H0 | 100,639 | 19,839 | 62,179 | 20,781 |
| second look | H0 | 19,121 | 20,875 | 19,965 | 22,344 |
| second look | member's | 35,383 | 20,875 | 23,687 | 21,786 |
| program's second look | H0 | 25,202 | 20,201 | 29,128 | 20,964 |
| program's second look | member's | 30,686 | 20,201 | 40,734 | 21,963 |
| vote | H0 | 65,303 | 20,129 | 17,304 | 20,625 |
| vote | member's | 123,032 | 20,129 | 18,040 | 21,696 |
| record | H0 | 22,463 | 16,166 | 12,909 | 21,597 |
| record | member's | 33,355 | 17,963 | 13,953 | 21,678 |
| repair | H0 | 55,902 | 19,253 | 32,874 | 21,543 |
| repair | member's | 210,562 | 26,704 | 208,421 | 22,375 |

The first host, unoptimised:

| Kind | Hart | First: longest | First: latest | After: longest | After: latest |
| --- | --- | --- | --- | --- | --- |
| in | H0 | 204,416 | 23,449 | 17,616 | 21,078 |
| first look | H0 | 367,707 | 19,459 | 141,895 | 20,518 |
| first look | member's | 606,549 | 19,644 | 242,701 | 22,392 |
| program's first look | H0 | 243,745 | 15,205 | 146,038 | 21,490 |
| program's first look, first half | member's | 157,920 | 16,633 | 104,340 | 22,101 |
| program's first look, second half | member's | 263,324 | 20,212 | 174,104 | 20,766 |
| work | H0 | 683,925 | 19,494 | 163,501 | 25,193 |
| work | member's | 714,130 | 20,131 | 164,201 | 25,193 |
| program's work | member's | 68,008 | 11,955 | 335,783 | 21,995 |
| out | H0 | 315,806 | 22,336 | 146,387 | 21,229 |
| second look | H0 | 94,525 | 18,708 | 99,179 | 25,189 |
| second look | member's | 134,876 | 20,949 | 108,979 | 25,189 |
| program's second look | H0 | 173,018 | 20,798 | 161,807 | 23,627 |
| program's second look | member's | 179,621 | 20,798 | 169,051 | 23,627 |
| vote | H0 | 372,327 | 17,099 | 161,878 | 21,965 |
| vote | member's | 643,920 | 17,099 | 168,773 | 22,120 |
| record | H0 | 154,494 | 19,814 | 126,634 | 20,232 |
| record | member's | 182,577 | 19,814 | 135,937 | 22,098 |
| repair | H0 | 263,955 | 20,136 | 267,997 | 21,648 |
| repair | member's | 583,113 | 21,678 | 525,595 | 22,525 |

The second host, optimised:

| Kind | Hart | First: longest | First: latest | After: longest | After: latest |
| --- | --- | --- | --- | --- | --- |
| in | H0 | 28,557 | 13,618 | 5,161 | 7,321 |
| first look | H0 | 109,485 | 5,301 | 14,027 | 6,494 |
| first look | member's | 194,976 | 6,046 | 71,388 | 7,367 |
| program's first look | H0 | 52,203 | 6,549 | 17,406 | 8,867 |
| program's first look, first half | member's | 37,511 | 6,988 | 23,697 | 8,867 |
| program's first look, second half | member's | 67,201 | 6,393 | 23,341 | 6,888 |
| work | H0 | 148,777 | 6,611 | 15,916 | 7,699 |
| work | member's | 159,768 | 6,620 | 15,007 | 7,699 |
| program's work | member's | 16,168 | 5,423 | 49,941 | 7,066 |
| out | H0 | 79,999 | 6,104 | 41,608 | 6,987 |
| second look | H0 | 17,494 | 7,497 | 12,764 | 7,994 |
| second look | member's | 31,096 | 8,215 | 14,394 | 8,977 |
| program's second look | H0 | 20,764 | 5,988 | 20,033 | 9,926 |
| program's second look | member's | 28,925 | 5,988 | 24,260 | 7,693 |
| vote | H0 | 67,448 | 5,403 | 11,377 | 7,186 |
| vote | member's | 107,450 | 5,403 | 11,898 | 7,186 |
| record | H0 | 21,115 | 5,724 | 9,000 | 6,745 |
| record | member's | 25,953 | 5,724 | 10,097 | 7,447 |
| repair | H0 | 40,971 | 6,648 | 18,766 | 6,769 |
| repair | member's | 143,373 | 9,303 | 138,650 | 9,120 |

The second host, unoptimised:

| Kind | Hart | First: longest | First: latest | After: longest | After: latest |
| --- | --- | --- | --- | --- | --- |
| in | H0 | 124,310 | 6,685 | 13,752 | 8,200 |
| first look | H0 | 240,823 | 6,432 | 82,607 | 7,657 |
| first look | member's | 328,669 | 6,657 | 117,504 | 7,657 |
| program's first look | H0 | 152,841 | 7,016 | 97,734 | 8,396 |
| program's first look, first half | member's | 94,290 | 7,347 | 72,398 | 8,169 |
| program's first look, second half | member's | 157,426 | 6,963 | 125,953 | 10,693 |
| work | H0 | 288,695 | 6,445 | 107,631 | 8,155 |
| work | member's | 300,979 | 6,445 | 109,081 | 8,323 |
| program's work | member's | 41,967 | 7,250 | 180,164 | 8,470 |
| out | H0 | 196,578 | 7,605 | 95,087 | 7,961 |
| second look | H0 | 69,018 | 8,018 | 64,395 | 8,676 |
| second look | member's | 101,215 | 8,018 | 65,036 | 8,676 |
| program's second look | H0 | 128,555 | 6,733 | 122,427 | 6,505 |
| program's second look | member's | 128,555 | 6,525 | 123,127 | 6,645 |
| vote | H0 | 232,446 | 7,502 | 98,613 | 7,017 |
| vote | member's | 338,493 | 7,502 | 102,026 | 7,475 |
| record | H0 | 104,088 | 7,177 | 80,343 | 7,402 |
| record | member's | 121,439 | 7,177 | 83,779 | 8,170 |
| repair | H0 | 191,495 | 6,567 | 147,426 | 6,384 |
| repair | member's | 355,915 | 9,806 | 315,394 | 9,839 |

How each cautious length is worked out from them. A cautious length is the first host's:
the longest entry of the kind's rows in both periods, and the latest trap taken kind-wise,
the latest of every row of that kind, H0's and the members', both halves, both periods;
added, doubled and rounded up to ten thousand counts; and where an earlier measure above
gives more by the rule taken of it apart, that. The program's first look is twice the second half's longest on a member's hart,
the longer half, with the kind's latest trap, which is more than H0's whole. So the
optimised work is 2 x (151,229 + 22,473), rounded up, 350,000, and the unoptimised program's
first look 2 x 2 x (263,324 + 22,101), the latter the first half's trap, each rounded up,
1,160,000. Brief 145's rule for the fast preset, now history, took the second host's
optimised build's periods after a hart's first alone: the kind's longest entry and its
latest trap, taken kind-wise in those periods, added, times three over two and rounded up
to a whole thousand; the in and out slices doubled instead; and the program's first look
twice its first half's, the longer half there. So its work was 3/2 x (15,916 + 7,699),
rounded up, 36,000, and its out slice 2 x (41,608 + 6,987), rounded up, 98,000: the first
trial of the fast preset's measure above, which did worse than the lengths it had. Of the
rule only the program's second look stays, 3/2 x (24,260 + 9,926), the latter H0's trap,
rounded up, 52,000. The second host's unoptimised figures are a second machine's measure of
that build, said beside the first's: no preset is made from them.

This build's first period is far slower than it was when the lengths of brief 87 were
measured: each hart now runs the program's pieces too, each for the first time, so the
unoptimised lengths grew most. A first entry took longer at the longer period it was
measured at, so the figures are no smaller than a build at these lengths would give. The
unoptimised build's boot, about 16,500,000 to 17,250,000 counts when it was last measured
(`boot/README.md`), outlasts its first period at these lengths and ends inside the second,
so the first period it runs is the third.

## The crate

The crate is `no_std`, with no heap and no `unsafe`; the assembly that makes the carried
symbols is compiled in the programs' own crates, whose lints allow it. It depends on `types`
for a period's type and on `period` for its slices and what each hart runs in each. It was
the kernel's module `time` until the user programs needed it too.
