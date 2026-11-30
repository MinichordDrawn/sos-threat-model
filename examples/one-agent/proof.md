# One Agent: The Proof

One part of what the README claims has a proof in Lean 4 behind it: a model of the gate,
written from the source, with thirty-six statements proved about it. This page says what
is proved, of what, how it was checked, and what it leaves out. The proof is in `lean`.

## What it is a proof of

It is a proof about a model of the gate's protocol. It is not a proof about the program.

`lean/protocol-spec.md` writes the protocol down from `tower/src/`, with the lines each
item is taken from: what the processes share, an observer's cycle step by step, a
coordinator's word and exactly what it reads for it, the wave, what stops an observer,
the work's gate, and what the work reads of its own state before it steps.
`lean/OneAgentGate/Model.lean` is that specification in Lean.

The model is general where the program has set sizes (one to four levels, rings of three):
any number of levels, any width of ring, and any value for `FEW`, the number of wave numbers a vouch may be behind, which
is five in the program. And it lets more happen than the program does:

- **Any pace.** A step of the model is one read or one write of one file by one process.
  Between two steps of one process any other may take any number.
- **Any stop, any restart, any put-back.** Any observer may be stopped by a flag or be
  late, and any but the top one be started again, at any step, and the files of the work may be written by anyone at
  any step. That stands for repair, and for faults to those files.
- **An observer doing wrong** has its wave, vouch and word files hold anything at all, at
  any step, for the whole run.

One thing is taken as given: what an observer's check does. In the model a look can come
out right in any case in which the work file holds that state with no mark of a step
begun. Whether a look is right to find a state right is the matter of `check.rs`, and is
not in the proof.

**Which source.** The model was written from the program as it stood after the fifth
fault-injection review. Near the end of the work a last pass read the model against the
source rule by rule. The model did not have to change, and the text of no earlier
statement did. Eight statements were added to the twenty-eight, six of them results the
first independent check had made on the side. Two small mendings to the source came
after that pass. Its author read each and found that neither touches a statement, and the
second independent check read the model against the source with the first of them in.
Where the final source and the model differ is said below, with the limits of each
statement.

## What is proved

In what follows `N` is the newest wave number among what a work process read at its gate
in the cycle of a step, and `d` is how many levels an observer is below the head of its
tower. A "look" is a recorded one: the observer looked, found the state right, was not
stopped, was in time, and wrote its vouch.

- **The gate, with no fault** (`G1`). When a work process begins a step from a state,
  every observer that checks that work has an earlier look of that state, with a number
  no more than `FEW` behind `N` for the head of a tower and its members, and no more than
  twice `FEW` for those one and two levels further down. In general the bound is `FEW`
  times (d/2 + 1), with the half rounded down.
- **The gate, with observers doing wrong** (`G2_chain`, `G2_past`, `G2_one`). The same
  holds for every observer that does right and has nobody doing wrong on the way down to
  it from its head, whoever else does wrong, the top observer among them. With at most
  one observer doing wrong anywhere, it holds for every other observer, and the bound is
  the same as with no fault in every place but one: the members of the rings at the
  bottom at four levels, where it is three times `FEW`.
- **No word twice** (`G3`, `G3_instance`). A work process never opens its gate on a write
  of a vouch or a word, by an observer that does right, that it opened on before or
  counted as used.
- **A stopped observer** (`G4_vouch`, `G4_word`). After an observer begins a cycle
  stopped, every step that begins before it has looked again has `N` within the same
  bound of the number it held when it was stopped.
- **A changed state** (`G5_never`, `G5_own`, `G5_reads`). No step is ever taken from a
  state that some observer has never vouched for, for every observer that checks the
  work, does right and has nobody doing wrong on the way down to it, and for every
  observer that does right when at most one does wrong. And before each step the world's
  work and the agent's read their own state again in the same cycle.
- **The edge is where it is said to be** (`G6_edge`). With two coordinators doing wrong, a
  head and its member, at three levels with rings of three: one observer beneath them is
  stopped, and the world's work begins a step from a state that none of the three
  observers of that ring ever vouched for. It is a run of 163 steps that Lean's kernel
  carries out.

There are thirty-six statements, in `lean/OneAgentGate/Challenge.lean`. The others say
what the six rest on or where they stop:

- **The clock.** The wave numbers are a clock while nobody above an observer does wrong
  (`clock_up`, `clock_under`, `clock_order`).
- **What a look is.** A look is recorded only after a look step at which the work file
  held that state (`looked_sees`, `found_after_looked`).
- **The bounds are met.** Exactly, at two levels and at three with no fault, and at four
  with one observer doing wrong (`G1_tight_two`, `G1_tight_three`, `G2_one_tight_four`).
- **Runs that show a limit.** They are given below, each with what it limits.
- **A second reader of the same words** (`read_recorded`, `record_grows`, `reader_bound`,
  `reader_reads`). The process that takes the agent's turns reads the world's gate without
  being the world's work: before it takes the world's answer, and before it begins a turn.

That file, `Model.lean` and `Claims.lean` hold the definitions and the statements: they
are what has to be read to know what was proved.

## The limits of each statement

- **The bounds are in wave numbers, not in time.** With processes at any pace there is no
  bound in time, in cycles or in the top observer's count: a process can be late by any
  amount after passing its own test of being in time. `no_time_bound` is that as a
  statement, for every distance.
- **"Vouched for" is not "vouches for now".** A step can be taken while an observer's last
  vouch was for another state, inside the bound. A run shows it, of ninety-one steps in
  the model checker's model and eighty-six in this one: a
  coordinator agrees on a word from a look made before a step and writes it late, the
  work steps, a stopped observer puts the earlier state back, and the work steps from it
  again on the late word. It breaks none of the statements above. It is a run of the
  model, and was followed line by line through the final source. It was not tried in the
  program, where it would take pauses of single processes at five exact moments. The
  model check of the final source found the same with one fault of any kind and a state
  put back, in runs of eighty-one to eighty-eight steps of its own model.
- **A stopped observer: only where everything above it does right, and one life at a
  time.** With the top observer doing wrong the bound fails, because its wave is
  everyone's clock (`G4_needs_above`, `G4_needs_above_once`, `top_wrong_disorder`), and it
  fails with a head doing wrong (`G4_needs_head_right`). There the gate statements with
  observers doing wrong are what hold. The statement also needs that no two lives of one
  observer run at once (`G4_needs_one_life`). In the final source an observer that starts
  a process again ends every earlier life of its name first, and a new life checks its
  claim before it writes. One window is left: a process that has just been ended can
  still complete one file operation. `one_late_write` shows, in the model, that one such
  late write is enough to break this bound and the clock. Whether the kernel can make
  that write land after the next life has begun is not settled by reading. The gate
  statements hold either way: they are proved with two lives at once allowed as well.
- **No word twice: for what the work reads, and one life of a work at a time.** At three
  levels or more the work does not read the vouches at the bottom, and one such vouch can
  stand behind more than one step (`G3_beneath_twice`, and `G3_beneath_twice_three` in
  the program's own shape, rings of three). In the final source one life of a work
  process opens the gate at a time. That is by reading, by the author of the last pass
  and again by the check of it.
- **A changed state: no more than the gate already says.** `G5_never` is the second
  statement read the other way. Nothing is said of a change that lands after the work's
  last read of its own state, or of a state that was found right once and put back later.
- **The agent's reading of the world's gate** is covered only in part. When every
  observer the world's gate reads names one state, each read at some moment and each with
  a number no more than `FEW` behind, the observers beneath them that do right, with
  nobody doing wrong on the way down, have a look of that state within the bound
  (`reader_reads`).
  That the number they name is the number of the files the agent then takes, and that the
  agent had not seen those words before, are not statements.
- **The top observer at one level.** There the top observer also vouches and gives a
  word, and in the final source it goes on after a write that fails. No statement covers
  the top observer itself in such a run. Its members are covered as with one observer
  doing wrong.

## How it was checked

- **By Lean.** The project builds with no dependencies. No statement is left unproved
  outside `Challenge.lean`, where the proofs are left out on purpose. None of the
  thirty-six rests on any axiom beyond `propext`, `Classical.choice` and `Quot.sound`,
  and two of them rest on the first two alone.
- **By the judge.** `lake comparator`, in its sandbox, accepts all thirty-six: the
  statements proved are the statements of `Challenge.lean`. In its paranoid form they are
  accepted by Lean's kernel twice over and by four other checkers: `lean4lean`, `nanoda`,
  `con-leche` and `con-ron`.
- **By a second party, twice.** An independent check, given a clean copy and none of the
  working behind it, built the first twenty-eight and made those runs itself, and read
  each statement against what had been asked before it read the author's account
  (`lean/records/check-1.md`). After the last pass a second independent check did the
  same for all thirty-six on a copy of its own. It compared the twenty-eight with the
  project as first checked and found their text unchanged, and read each of the eight new
  statements before the author's account of it (`lean/records/check-2.md`). The proofs
  were not read line by line: the judge's word was taken for them.
- **The model against the program, by reading.** The specification was read against the
  earlier source by a reader of the author's and by the first check, and against the
  source near its end, rule for rule, by the author of the last pass and by the second
  check, which also followed thirty of its references into the source. They found the
  model to follow the source, with the differences given above. The second check also
  read that an observer held up for long enough while it starts a process again can
  start an old life number once more. One life still runs at a time, so no statement is
  touched.
- **The model against a model checker, by running.** An earlier model check of the same
  gate, at two levels, has a checker of its own. The first author compared the Lean model
  with it on 2,212 runs. The first check made a comparison of its own on 2,688 more, of
  three and a half million steps, three levels among them. Both found one difference and
  the same one: what a work process holds as the state it last wrote. There the checker
  follows an older copy of the source, and the source sides with the Lean model. With
  that one rule set alike, nothing differed in any wave, vouch, word or work file, or in
  the step at which anything is written. These comparisons were not made again in the last pass: the Lean model is the
  same.

The program was not run for any of this. Every "the source does this" is by reading.

## What is not shown

- **That the program is the model.** That rests on the readings, and on two models
  agreeing. No machine checks it.
- **A stopped observer's bound and the clock, where an ended process's last write lands
  after its next life has begun.** Whether that can happen is the kernel's matter.
- **Anything with a process started from outside the tower.** That needs a program
  brought into the container, and is outside the model.
- **That an observer's check is right.** The model takes the check as given.
- **Any bound in time, and that the gate ever opens.** Nothing here is about liveness.
- **What the model leaves out.** Section 10 of the specification lists it. Among it: the
  scopes of flags and how they are passed on, signs of life and the wiring, what repair
  writes and when, the order to settle, the records and the log, the look through the
  tower's own folder and its processes, the page, the backdoor, and the language model.
- **A process that writes files other than its own, or a work process doing wrong.** In
  the program nothing but its own code keeps a process to its own files.
- **Two observers doing wrong, in general.** `G6_edge` is one run.
- **That every bound is met.** Three are, by the statements named above. The others are
  not shown to be.

## Running it

Lean 4 is needed, at the version in `lean/lean-toolchain`.

```
cd lean
lake build                   builds the model and checks the proofs
lake env lean Axioms.lean    prints the axioms each statement rests on
lake comparator              the judge: on Linux, with its own tool and bubblewrap installed
```

## What is in `lean`

```
protocol-spec.md              the gate's protocol, written down from the source
OneAgentGate/Model.lean       the model
OneAgentGate/Claims.lean      what the statements are made of
OneAgentGate/Challenge.lean   the thirty-six statements
OneAgentGate/Solution.lean    the same thirty-six, proved
OneAgentGate/Proofs/          the proofs
Axioms.lean                   prints the axioms of each statement
comparator.json               the names the judge compares
tools/make_solution.py        writes Solution.lean from Challenge.lean, so the two cannot differ
test/Runs.lean                evaluations of the runs, not part of what is built
records/
  asked-for.md                what was asked, the decisions made after the first report,
                              and what the last pass was asked
  hand-back-1.md              the first author's first report: the specification and the statements
  hand-back-2.md              the first author's second report: the proofs
  spec-review-1.md            a reader's check of the specification against the source
  statement-review-*.md       readers' checks of the statements against the specification
  results-review-1.md         a reader's check of the first write-up
  check-1.md                  the first independent check, of twenty-eight statements, word for word
  hand-back-3.md              the last pass's report, against the final source
  hand-back-3-follow-up*.md   its reports on two later mendings in the source
  write-up.md                 the account of each of the thirty-six statements
  author-*                    what the last pass's own runs printed, with its script and its changes
  check-2.md                  the second independent check, of all thirty-six, word for word
  check-2-*                   what that check's own runs printed
```

The reports are as their writers handed them in, with the paths of the machine they were
written on taken out. A few small corrections that the second check found were made in
the write-up and the specification afterwards: which axioms two of the statements rest
on, two line numbers, and which files are in the folder. In the write-up the files of
the last pass's own runs are named without the `author-` they have here. The copies of the source the reports cite, and the model checker,
are not in this folder.
