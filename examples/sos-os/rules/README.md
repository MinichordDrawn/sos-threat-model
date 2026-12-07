# sos-rules

The rules of `protocol.md`, "One period", as pure functions. Every rule is total, reads
only its arguments, and writes nothing: it gives an answer or a decision, and its caller
reads memory, hands the rule what it read and writes what the rule says. The simulator
in `sim` is one such caller and the kernel will be the other, so the two cannot decide
anything differently.

`view` is how a rule sees stored things without knowing how memory is kept: a slot as its
label's bytes and its value's bytes, a `PartRow` that knows one part's size, boot bytes,
`decode` and rule, a `PartView` of a part with both slots of all five instances, and a
`FixedView` of a piece of code or a page table with each member's reference of it. Bytes
are compared as bytes, and a part's view of memory cut wrongly is refused when it is made.
A piece of code or a page table is a large thing, on the machine a whole run of pages, and
a rule is never handed its bytes (`harts.md`, "No reference into the pages"): a `FixedView`
holds a `Compare`, which its caller makes, and the rule asks it whether the thing equals a
member's reference, or two references are equal, and is answered. Each answer is one
comparison of two whole copies, made where they lie; that they are one length is the
caller's to hold.

`looks` holds the four looks, each giving its own answer type for the period, and the
slot a member copies before its second look. A look refuses, when compiled, a table of no
parts. `gate` makes the one `Permit`, the leave to work, by its one function
`permit_or_reason`, which gives the permit or the reason there is none (`edge.md`, "The
send"): `read` reads four answers in observer order, first whether each is not there, of
another period or a finding, then whether each is clear for the coordinator's round, and
the gate adds a round the hart does not hold. A taker spends its permit against what it is
entered with, `Permit::spend`, and a yes is a `Spent`, which only the spending makes and
which cannot be copied; the status's gate with a permit is made only of one, so the send's
status says a permit only where the send spent one (`records/briefs/107`). Nothing is read
from a permit but by spending it, so a taker's round is its `Spent`'s; and the gate works
the two sides out itself, of the slots it is handed, for that round
(`records/briefs/120`, item 2). `work` is the kernel's check
before a step: from the side, the period, the round held, the parts and the period the
stage says it was filled in, whether to enter the step, and if so the slot the result goes
into and its label. It enters no step at the largest round, and none where the stage was
filled in this period already: a stage is filled once in a period. `once` says whether a
look is to be made, from the last copy it writes of its own answer: a look is made once in
a period, so one begun again after it was made whole does nothing. `at_step` is the step's own check when it begins from nothing: every slot of
its side for the round its hart holds must be labelled for that round, or it writes
nothing; the kernel's check asks the same rule. `before_copy` is the kernel's copy's check,
asked afresh from its own permit: the stage must say it was filled in this period, and then
the slot and label are the check before a step's. `vote` gives a hart's vote from
its eight answers, from its reading of them, the round or the reason, and `record` the round
it sets from four votes, from its reading of them in one pass in hart order: so the gate,
the vote, the record and the send cannot read one copy two ways. `status` makes the status
row as a value, a total function of what H0's send read: the period, the permit and what
the two sides were found to be, or the reason, and of the period before the votes'
reading and, where they were not all yes, the second answers'. `row` makes its cells:
whole rows of the screen, of any width the caller names, by a table of fields said once
there, each field a row of the status, a column and a width, every number at a fixed
width and none cut by a row's end; and reads the period back from the first row, for the
tool beside the machine. `parts` makes them rows of the screen at their places. `scan`
says which of a value's rows a send sends, one function of the period's number, the count
of rows and how many a send sends: from the row the period's remainder over the count
gives, going round, each row once (`edge.md`, "The scan"; `records/briefs/121`). `numbers`
reads the
four round numbers together: the round all four hold, the round three or more hold, and
what a hart does with its own number in repair. `repair` decides each copy of repair's
steps 2 to 4, naming the slot, instance or member to copy from, and whether an observer
may be entered.

`program` holds a program's rules (`programs.md`, "The bare ring"; `records/briefs/130`),
built for the host and the machine alike (`records/briefs/133`). `looks` gives the
bare ring's first and second look, each a function of the ring's shape, from the four round
numbers for the program and its value's two labels, and the OS member's answer about the
program, clear for the round its own hart holds for it or the first of its fixed things or
references that differs. `gate` makes a program's `Permit`, a type of its own, only of the
kernel's permit, spent there, and the seven answers about the program, by `read`'s one
reading of them; `vote` gives a hart's vote for it from the kernel's eight answers, the
eleven about the program and what is shown. `record` and `numbers` read a program's votes
and round numbers by the kernel's scope's rules, said once in `record` and `numbers`, each
handed the program's as the kernel's of the same numbers: the rule is not said again. A
round crosses from one scope to the other only by `types`' two functions of a program's
round, `as_kernel` and `of_kernel`.
`once` holds each look about a program to once in a period.

The crate is `no_std`, uses no `unsafe` and depends on `types` only.
