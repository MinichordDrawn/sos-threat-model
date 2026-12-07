# SOS OS: the checks

The particulars behind "The checks" in `README.md`: what each check was, how it was made, and
what it found. `simulator.md` has the fault runs whole, and `against/README.md` the tool
beside the machine.

## The fault runs in the simulator

The simulator runs the same rules and steps as the kernel, over a plain array of bytes laid
out by the same table. A run boots, runs no clean period, one or two, puts in one fault, and
runs eight periods more with no other fault. Then the end key is typed, so that a run whose
system came back also ends by `exit`. What is typed in every period is drawn from the run's
seed, and in one run of eight it can choose `exit` before the eight periods are up: such a run
is judged by the whole periods it has, and where they are too few to see the system come back,
that rule is not judged.

**The system alone** is the kernel's scope with its one value: the counter, what was typed,
whether the end was chosen, and what is shown. A run is judged by five rules: nothing false
is recorded; no round is recorded past a reading that was not clear; the system comes back
within eight periods; what is sent is what the send read; and a run ends right after a send
that asks the end, and nowhere else. A hart that stops, and a changed byte of a hart's own
kernel code or page table, end in no work by design, and are judged by that instead of by
coming back.

A kind that fits in about a minute is run whole, and a larger one is drawn from at random for
about a minute, which the program measures at each run. In the run reported, run whole: a
step doing wrong, an entry that ends early, a hart that stops. Drawn: a stored thing changed,
about 130 million in all; the coordinator doing wrong, about 50 million ways; a member doing
wrong, about a thousand million; a byte of a hart's own kernel code or page table; and a
hart slow for a period, about 260 thousand, which is at the edge of fitting.

**The system with a program** has a counter beside the kernel's scope, in a bare ring. Sixteen
kinds, the program's things among them, each run whole where it fits and drawn from
otherwise, about half an hour in all on the server. Run whole: every label of the program's
value, every byte of the copy its step writes in, every byte of its step's code and page
table, the program's step doing wrong, its entries ending early, the kernel's entries ending
early, and a hart that stops. The rest were drawn from, the kernel's step doing wrong among
them. The kernel's scope is judged by the five rules, and the program by its
own claims: it writes only its own; the kernel's scope records what it would record with no
program there, byte for byte and period for period, and sends the same rows but for what the
screen shows and says of the program; its work is done only on a clear look; a
change to its code is found before the piece is entered, and nothing else stops; and it comes
back.

The machine's program is bonk. The simulator's runs keep the counter, which has the same ring
and the same claims.

## The kernel held to the simulator

A program on an ordinary computer runs the built kernel in the emulator and the simulator
beside it. It stops the emulated machine in every period, reads every stored thing from
outside through the emulator, and holds it to the simulator's state at the end of the same
period, name by name, the program's things among them. It holds every row the machine sent
to what the simulator sent, whole and in order. Given a seed and a count, it draws faults of
a stored thing changed from the simulator's own list and runs each in an emulator of its
own. It adds nothing to the kernel: the kernel held is the one `cargo kernel` runs.

On the server, on the code as it stands: clean runs of each build, and a hundred faults at
the cautious preset. Every stored thing was held after every period it read.

It also has a mode that measures a period: it holds the machine at each hart's every edge and
every entry's end, and gives the longest each kind of work took and how late each timer
fired. The lengths of the slices are made from that, as `clock/README.md` says.

## Runs on the server

The runs in "How fast it runs": thirteen periods each, typed by a script that chooses bonk,
plays it, leaves it and chooses `exit`. In every one the run ended by `exit`, and no byte was
sent that was not a row of the screen, and no row that was wrong. At the `fast` preset the
first period a hart ran recorded nothing in 296 runs of 300, and no later period was lost.
In one of those runs bonk's round stood still for one period, the first after it was chosen,
while the system's own round was recorded: 1,799 of 1,800 times it moved. At the `cautious`
preset no period was lost in either build, and bonk's round moved every time.

## Fresh readers of the code

The code was written test first, a part at a time, and nearly every part was then read by a
fresh reader who had seen none of the builder's reasoning. A reader read the code, ran it, put
faults in by hand, and broke a copy of the code on purpose in ways of its own choosing, to see
whether the tests would notice. What a reader found was put right in the work that followed.

The readers of programs and bonk:

| What was read | What the reader found | Breaks caught |
| --- | --- | --- |
| Two scopes in the simulator | Nothing false. The judge held less than the claims in places, and was made to hold more of them | 18 of 25 |
| A program's pages on the machine | Nothing false in the layout | 20 of 20 |
| A program run on the machine | Nothing false, with three faults on the machine and every new edge between slices held by hand | 18 of 20 |
| The menu | Nothing false. The page said more than the code in one place, and was put right | 18 of 20 |
| The lower screen, and bonk | Nothing false, on the machine and against a bonk of the reader's own | 16 of 20 |
| The lengths of the slices | Nothing false in the lengths or the code | 18 of 20 |
| The `fast` preset's change | Every length and test right, and one sentence the tables contradict, corrected | 8 of 8 |

That is 133 breaks, of which the tests caught 116. A test that fails for each of the other 17
was added after. The tool's mode that measures a period was not read on its own; the reader of
the lengths used it.

For the four harts the readers held every row of the protocol's table of faults to the running
machine, one fault a run, and worked out every one-byte change of a last-level page-table
entry of the four kernels from the machine's memory: none names another hart's block or any
kernel's page table. For the keyboard and the screen no reader found anything false shown or recorded while every
hart executed rightly. One found that a hart other than H0, made to execute wrongly, can send
bytes that are no row, which the design says nothing watches.

## Readers of the design

Each design page was checked by readers who had seen none of the reasoning, and each draft
answers the one before.

- **`design.md`**, in its seventh draft. The first two readers each found a fault the draft
  recorded as true. A later reader found a change that let one slow hart leave the harts apart
  for good, and it was taken out.
- **`protocol.md`**, in its eighth draft, after seven checks.
- **`spaces.md`**, after five. The fourth found that a member's second look begun again
  inside its slice could get a round recorded with two copies of five wrong; "Once in a
  period" closed it.
- **`harts.md`**, in its sixth draft, after five.
- **`edge.md`**, after four. None found a case in which something false is recorded. The
  second found one in which bytes are sent that H0 did not write, from one changed byte of
  H0's own kernel's page table, which the page puts outside its claims.
- **`programs.md`**, after three readers of its drafts.

## The kit's passes

The first two passes of this repository's kit, the ring map and the evaluation, were run on
the fifth draft of `design.md`. They scored four gaps in one scope. Three came from a round
recorded on three votes of four and from harts going forward two and two. Both are gone: a
record needs every hart's yes, and no hart goes forward but by its own count of four yes
votes, or to join three. The fourth is a hart whose own kernel does wrong, which is outside
the claim and bounded as `protocol.md` says.

## The tests

Every change passes four commands, `standards.md` has them: the formatter, the linter over
the workspace, every test, and the linter over the code built for the machine. The kernel is
then run in the emulator in both its builds, by hand. Tests start no emulator. The code has no
dependencies outside the repository.
