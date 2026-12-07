# sos-console

A console in the terminal on the simulator's machine. You step through a period entry by
entry, change any byte of memory by hand, and watch which observer finds it, how the harts
vote, whether a round is recorded, and what repair writes back.

## Starting it

From the top of the repository:

    cargo console

It opens with two lines and a prompt that names the period and the entry that runs next:

    period 1, first look c>

`help` lists the commands. An empty line runs the next entry. `quit`, or the end of
input, ends it. Lines can be piped in, and each is then printed after its prompt, so a
piped session reads as if typed.

## The commands

| Command | What it does |
| --- | --- |
| `help`, `h` | The commands, one line each. |
| `show`, `s` | The state: the period and the entry next; the four round numbers; both slots of all five instances, each with its label and value; the first and second answers, by observer and by the hart whose copy it is; the votes; which fixed things and references differ from boot; the harts stopped. |
| `next`, `n` | Runs the next entry whole: the entry and its hart, how it ended, what the rule said, and each write with who wrote, where, and the bytes before and after. |
| `next N` | The same, with the entry ended after `N` of its writes. |
| `phase` | Runs to the end of the phase, one line for each entry. |
| `period`, `p` | Runs to the end of the period and shows it in brief. |
| `run N` | `N` periods, one line each, at most 1000. |
| `names TEXT` | Every name whose form holds `TEXT`, with where it lies, its length and its writer. `names` alone lists them all. |
| `peek NAME` | The bytes at a name, and what they decode to. |
| `poke NAME I VALUE` | Sets byte `I` of the name to `VALUE`, in hex, by hand. |
| `poke OFFSET VALUE` | The same, by the byte's place in the whole map. |
| `stop HART` | From now on that hart's entries are not run. |
| `reset` | Boots again, with nothing stopped, the same system: alone, or with the program. |
| `program` | Boots again, with the counter, a program with a bare ring, beside the kernel's scope. |
| `quit`, `q` | Ends. |

A line that is not a command gets one line saying why, and changes nothing.

## Names

Every stored thing has one short name, the same wherever it is shown and what you type.

| Thing | Name |
| --- | --- |
| a slot's label, a slot's bytes | `counter.A.0.label`, `counter.m1.1.bytes` |
| a hart's round number | `round.h2` |
| an observer's first or second answer, the copy for one hart | `first.c.h0`, `second.m0.h3` |
| a hart's vote, the copy for one hart | `vote.h1.h2` |
| a member's reference of a fixed thing | `ref.m0.5` |
| a piece of code or a page table | `fixed.5` |
| a doing's stage | `stage.counter.A` |

The harts are `h0` to `h3`. The observers are `c`, the coordinator on `h0`, and the
members `m0`, `m1` and `m2` on `h1`, `h2` and `h3`. The instances are the sides `A` and `B`
and the members' copies `m0`, `m1` and `m2`. The slot for round `r` is slot `r mod 2`.
`names fixed` says whose each piece of code and page table is.

## What it shows

A value is shown decoded where there is a decoder: a label as its round and the period it
was made in, the counter as its value, an answer or a vote as its period and what it says.
Bytes that do not decode are shown as hex and marked so; `00 x16` is sixteen zero bytes,
and `a5 x16` is the pattern a doing's stage is filled with. Findings are named as the
types name them, such as `PartDiffers(counter, A)`.

A period in brief has a line for whether a round was recorded and by which harts, then a
row for each phase. Rows that say the same are one row, so a clean period is eight lines,
the send's beside the doings in the work, and a faulty one shows who differs. Run entry by
entry, the send says the rows it handed out, each by its row of the screen, `row 01` at
the top, and its cells. A round counts as recorded, as `protocol.md` judges a
run, when three or more harts hold it at the end of the record phase and fewer did at its
start.

An observer, a step or a member's step 4 whose code or page table is not what two or more
of the references hold is not entered, as on the machine: `next` and a period in brief
say "not entered" and why, a doing so stopped says its stage was filled and its step not
entered, and `run` names who was not entered that period. Try `poke fixed.0 0 5a` and a
period: the coordinator answers nothing at either look.

## A walk to try first

Boot and run a clean period. Every look is clear, all four harts vote yes, round 1 is
recorded and repair writes nothing:

    period
    period 1: round 1 recorded by h0 h1 h2 h3

Round 1 is held, so side A's slot for the round is slot 1. Change one byte of it:

    poke counter.A.1.bytes 0 ff
    by hand: counter.A.1.bytes, byte 0, at 106: 01 -> ff

Run a period. All four observers find it at the first look, no doing gets a permit, every
vote is no, no round is recorded, and in repair `h0`, which writes side A, copies the slot
back from the other four:

    period
    period 2: no round recorded
      first look   c: found PartDiffers(counter, B)
                   m0 m1 m2: found PartDiffers(counter, A)
      ...
      repair       h0: wrote counter.A.1.bytes, now value 1

Run another. Nothing is found and round 2 is recorded:

    period
    period 3: round 2 recorded by h0 h1 h2 h3

Now stop a hart and run a few periods. Its entries are not run, so its observer's answers
and its vote are missing. Without them no hart has a permit and no doing is done, the other
observers find the result missing at the second look, every vote is no, and no round is
recorded from then on:

    stop h2
    run 3
    period 4: no round recorded; found by c m0 m2; not run: h2; repair wrote nothing
    period 5: no round recorded; found by c m0 m2; not run: h2; repair wrote nothing
    period 6: no round recorded; found by c m0 m2; not run: h2; repair wrote nothing

`reset` boots again with nothing stopped.

## With a program

`program` boots the system with the counter beside the kernel's scope (`programs.md`;
`records/briefs/130`) and types a space for period 1, which chooses the counter from the
menu shown at boot, so it is shown from round 1 and steps from period 2
(`records/briefs/138`). The kernel's entries run as before, and each of the program's runs
whole right after the kernel's entry it follows in a period with a program, unless its
hart is stopped: `next` says each on a line of its own beginning `then`. A period in brief
ends with whether a round of the program was recorded and what its ring's two looks and the
OS members answered, each with who said it; `run` adds whether the program recorded; and
`show` ends with the program's round numbers, its value in the slot for H0's round, and its
ring's answers, the OS members' and the votes for it, H0's copies. A program's things are
not among the names `peek` and `poke` take: the next step's.

## How it is built

The crate depends on `types`, `rules`, `parts` and `sim`, and decides nothing. It runs
entries on the simulator's `Machine` and shows what the machine gave back and what memory
holds, decoded with the decoders of `types`. Whether a round was recorded is read from the
round numbers around the record phase with the rules' own count of three or more harts.
The one way it writes memory is `Machine::put_by_hand`, for your hand.

A command is a typed value read from a line, and one function takes the console's state
and a command and gives back the text, so every command is tested without a terminal.
The program only reads lines, calls it, and prints. Running a look or a doing as told, and
the run of every single fault, are not here yet; the commands have room for them.
