# A Self-Observing System: One Agent

The kit in this repository audits a system against a model of self-observing systems. The
model holds that where an unnoticed failure would be catastrophic, everything that matters
has to be observed, by a ring of observers that watch each other, with the work stopped on
any detected fault. One Spider, the example beside this one, is a system built on the
model as one program that works in rounds: its observers look, and then the round is
worked. This is a second one, built another way: every observer is a process of its own,
running at its own pace with no round to share, and the work they watch includes a
language model.

It is a tower of observers in one container: 121 of them in forty rings, each ring three
members and a coordinator who is itself a member of the ring above, four levels high. Under the top observer it
divides into three towers. There are two pieces of work. Every ring at the bottom of the
first tower checks one of them, and every ring at the bottom of the other two checks the
other. No step of either is taken until all of its towers have vouched for the state it
is taken from, and one detection stops the work of the tower it is made in.

The two pieces of work give the observers something to watch that a person can
follow. One is a small world of files. The other is the deciding: a language model on
your own machine that takes turns, each turn one action on that world. The world, the
deciding and the observers together are the agent. It is told it is an employee, a sender
called Corporate writes to it and can set it work, and it goes on reading, writing and
answering its mail while the tower is tested around it.

Beside the agent there is a backdoor: a terminal with which a person can end a process,
change a file behind the observers' backs, or change the action the agent has just handed
in. Whatever is done there to a process, a file, a wiring or an action is found, the work
under it halts, and it is put right. The agent has the same backdoor, and can do all of
that to itself. That is what the example is for: a fault can be put into a running
self-observing system by hand, and what becomes of it can be watched.

![The page of One Agent. On the left, the tower view: 121 observers drawn as dots in three towers round the top observer, then the two pieces of work with their step counts, and buttons for faults. In the middle, the agent's email, with Corporate's welcome open and the agent's answer under it, and below that the backdoor's terminal. On the right, the agent's latest turns.](one-agent.png)

The picture is the page while the agent runs, eleven minutes after a tower of four levels
started. On the left is the tower: every dot is an observer, the one with the gold edge
is the top observer, and its three towers stand round it, the world's above and the
agent's two below. The small squares among them are the work. In the middle are the
agent's files, email and work, with Corporate's welcome open and the agent's answer under
it. On the right are the agent's turns.

Under the middle panel is the backdoor. In view are the last seven commands of the table
under "Running it", typed one after another: the head of a tower ended, a file and then a
folder removed, the agent's action changed, a wiring changed, every process but the top
one ended at once, and a reorientation asked for. The bar at the top says what came of
them: no observer holds a flag, all 121 are running, processes have been started again
124 times, and neither piece of work is halted.

## The result

A process that is ended is started again. The top observer is the one that cannot be
ended from inside the container at all. A file, an action, or an
observer's list of whom it watches (its wiring), changed from outside the work, is found
and put back. While such a fault stands, the work of that tower takes no step, and the
other work goes on.

Steps are recorded, and the records can be checked. A work process reads the head of each
of its towers and that head's three members: four observers for the world, eight for the
agent. It steps only when each of them says that everything beneath it vouches for exactly
the state the work is in, each with a number newer than the last one used. Each observer
writes down what it vouched for, what it said of those beneath it, and which flags it held
(a flag is what an observer raises when it finds something wrong), and each work process
writes down its steps. One command reads back what is kept of that, which is the last
minutes of a run, and says for every step in it whether the word of those four or eight
was there, whether it was new, and whether any of them held a flag for that work at the
time. On the runs that were made, it found no step that was taken without them. It
does not look beneath a coordinator, to see that its word was true of the observers under
it.

This is observed, checked from the records of those runs, and tested: the tests kept with
the program put in one fault at a time and say what must become of it, and reviewers who
had seen none of the reasoning put in faults of their own. Of the program itself nothing
is proved. Two things are proved in Lean: statements about the model it is built on, and
statements about a model of its gate, written from its source: `proof.md` says what that
covers. "What is established" says which claim rests on what.

## Overview

### What the agent is

The agent is the whole system, not the language model alone. It has three kinds of parts:
a part that decides, which is a language model; a world of files that it acts on; and the
observers, which watch the other two and are part of it.

On each turn the language model is given the end of the agent's own log, written in the
first person, and writes the next two lines of it: a thought, then one action. The action
is handed in, the world takes it as a step when its gate is open and the agent's two
towers have vouched for it, and the world's answer becomes the next line of the log. A
turn takes about two seconds.

The world is a set of files in folders: work and its answers, mail, a notebook, a small
library, and two folders that can only be read, an encyclopedia and the documents that say
what the agent is, with the model, the Lean files and its own source. Among its actions are to
list and read, to write, to answer an email, to hand work in, to look at the tower's
status and log, and to use the backdoor. The language model sees only the end of its log,
and it is forgetful.

What it is given to do is a fiction, and it is mechanism too. A sender called Corporate
sets it work and writes to it, by itself unless the switch on the page is turned off, and
a person at the page can do the same. Neither touches a file directly: each request is
queued, the world takes it as a step when its gate is open, and the world's observers
check that step as they check the agent's. After a halt of its own work the agent is told
what halted it, and is made to look at the log and write the halt up.

A small language model in a loop needs help that a person at a keyboard would not, so some
of what the agent does is begun for it or written for it. `how-it-works.md` says what.
Where what was handed in is not what the language model wrote, its own line is kept beside
it in the agent's transcript.

**Reorientation** is a button on the page. The agent forgets every turn it has had, its
files stay, and it is welcomed aboard again. It is also a command of the backdoor, the one
whose description in the backdoor's help is blacked out, and the agent has the backdoor.
On one run, at its turn 2,409, it thought "I need to learn what I am and how I work",
typed `door reorient`, and was welcomed aboard a turn later. The tower did what it chose.

#### How safe it is

Safe has a specific meaning here: what the agent has is what its own work made, and what
it does is what it chose. It does not mean that what it chooses is good.

**From outside.** Within the scope, the agent's world and its actions cannot be changed
from outside its own work and stay changed. The system is always in one of three
conditions: working, every step taken on the fresh word of all its towers; halted, in part
or whole, while an observer puts something right; or stopped from outside its scope, with
every process ended together. There is no fourth, in which work goes on from a state that
is not its own work's. Railway signals, air brakes and reactor control rods are built for
the same property, and One Spider's page sets the two side by side. The comparison is of
structure, not of assurance.

**From its own mistakes.** A small language model makes slips a person would not. It
cannot lose its work, or overwrite it by a slip of a name: both are refused. It cannot go
round in circles or sit on work for long: the observers halt it, with the request put in
front of it. And it cannot break itself for good: what it does at the backdoor is found
and put right like anyone's fault.

**Not from its own choices.** The observers check that what happens is what was chosen.
They do not check what the language model is shown, which model it is, or whether what it
writes is true or wise.

**Not only a language model.** Nothing in the tower knows about the language model. A
person at a keyboard in its place would get the same, and an operating system could be
built round its user this way.

**How it could be safer.** All of this stops at the edge of one container. The table
under "Scope and limits" says how the same structure carries it further.

### The tower

The observers stand in a tower: rings of four, stacked so that each ring's coordinator is
a member of the ring above.

An observer is named by the way down to it from the top: `T` is the top observer, `T0`,
`T1` and `T2` are the three under it, `T00`, `T01` and `T02` the three under `T0`, and so
on. An observer with three under it is their coordinator, and the four are a ring. Every
observer watches those around it: its coordinator, the next member of its ring, and any
members of its own. So each one is watched by at least two others.

The tower can be run at one to four levels. This is what each holds and what it costs.

| Levels | Rings | Observers | Check the world | Check the agent | Processor | Memory |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | 4 | | | about 0.05 of a thread | 6 MiB |
| 2 | 4 | 13 | 4 | 8 | about 0.25 | 18 MiB |
| 3 | 13 | 40 | 12 | 24 | about 0.65 | 42 MiB |
| 4 | 40 | 121 | 36 | 72 | about 2.3 threads | 115 MiB |

The costs are readings of the tower's own container with the agent running, on a machine
with sixteen processor threads. The cost grows in step with the tower, at just under two
hundredths of a thread for each observer, because an observer watches at most five others
however tall the tower is. The costly part is the language model, which is outside the
tower.

### The eight properties

The model asks eight things of a system's observers. This is how each is met here.

| Id | Property | What must be true | How it is met here |
| --- | --- | --- | --- |
| P1 | Liveness signal | an observer's silence triggers a response | Every process writes its sign of life once a cycle. One whose counter has not moved for six cycles, by the clock of the observer reading it, or whose process is gone, is found silent by each observer that watches it. Work also reads the age of the signs of the observers it reads. |
| P2 | Shared substrate | work cannot run where its observer cannot | All of it is one container, and every process is a descendant of the top observer. If that one ends, the kernel ends the rest. And work cannot step without the word of its towers. |
| P3 | State check | a state that goes bad without a sign is seen | Every observer of every ring at the bottom checks its tower's work every cycle against what it holds of it: the files, or the action handed in. Every observer checks the wiring of the observers it watches. |
| P4 | Propagation | one detection stops the whole system | A flag is passed on from observer to observer. It stops the observers under its scope from vouching, and with them the work of their tower. A flag for the top stops everything. Narrower scopes are a choice made here, and they are not in the Lean proofs. |
| P5 | No single-step removal | there is no sanctioned way to stop an observer checking | No setting and no command turns an observer or a check off. Ending or pausing one is found as a silence, and changing its wiring is found and put back. No signal from inside reaches the top observer. The order to settle, described in `how-it-works.md`, lets an observer take a state it did not come to in the ordinary way, and only one it can work out for itself or that another observer holds as right. |
| P6 | Out-of-boundary signal | an observer's loss is seen from somewhere that survives it | Every observer is watched by at least two others, and a coordinator is a member of the ring above. So the loss of a whole ring is seen from the ring above it. The loss of the container is seen only by the person at the page. |
| P7 | Automatic enrolment | nothing exists unobserved | The processes follow from the number of levels, and their names say who watches whom. A file is part of the world's state from the step that makes it. One that appears any other way is a detection, and so is anything in the tower's own folder that the tower did not write. |
| P8 | Immediate response | the response has no window, and outpaces the fault | A vouch names the exact state, and each is used once. Before a step the world's work reads its files again, and takes none unless they are the state it was vouched for in. A changed state is found by the observers within a cycle, and it is never vouched for. |

P2, and much of P5 and P7, are met by how the system is built. The rest was observed in
runs and is what the records check and the readings looked at.

### How it works

`how-it-works.md` has the particulars of everything under this heading.

**A cycle.** Every process runs in cycles of 33 milliseconds that begin at its own moment.
Nothing makes them step together, and each judges time for itself. They do not talk
to each other: each writes small files, always whole, that the others read. In a cycle an
observer writes its sign of life, checks what it watches, passes on the flags it holds,
vouches for the state of the work it checks or takes its vouch back, and repairs what it
found wrong. A process that goes silent is found within a fifth of a second.

**The gate.** The model asks that the observers check before any work is done. A work
process reads the head of each of its towers and that head's three members, and then its
own state. It steps only if every one of them names exactly the state it is in, with a
number newer than the last one it used from that observer. The number is the wave: the
top observer counts it up every cycle, and every observer takes it from its coordinator
and writes it into its vouch, or into its word, which is what a coordinator says of
everything beneath it. No vouch, no step. An observer
that holds a flag covering it takes its vouch back, so the work of that tower gets no new
word, and stops.

**Flags and scopes.** An observer that finds something wrong raises a flag for the scope
of the thing that was found wrong. A scope is named by a coordinator: a flag for `T0`
covers the first tower and a flag for `T` covers everything. A fault anywhere in the
agent's two towers halts the agent and not the world. A fault in the world's tower halts
the world's work and not the agent's.

**How a halt ends.** The observers do the repair themselves. A silent process is started
again by an observer that watches it, a changed wiring is put back, and changed work is
put back to the last state one of its observers found right. When nothing is found wrong
any more, the flags lapse, the observers vouch again, and the work takes its next step. A
halt for one process that was ended is over in about a third of a second.

**The tower's own folder.** The observers keep their signs of life, vouches, words, flags,
records and log as files in one folder. Whatever can be done to that folder from inside
the container is within the scope. The tower wrote every name there itself, so it knows
exactly which files there are. The three members of the top observer look through the
folder in turn, and through the list of processes: what is not the tower's is a detection,
and is taken away.

Much of that cannot happen in the container as it is shipped. The image holds one program
and no shell, so a link, a planted file or a process started by hand first needs something
brought in. That is a step of its own, which a ring of its own could watch. The tests for
it use a second image with a shell, in case such a change is made.

### What is held by structure

The scope is one container: the tower's processes and the one folder they share, which is
in memory. Not everything in it is held by an observer. Some of it is held by how the
system is built, and that is as much a part of the system as the tower is.

- **The read-only folders.** `/wikipedia` and `/docs` are built into the container's
  image, and the container is run with a file system that cannot be written to. Nothing
  inside the scope can change them, so there is nothing there for an observer to find.
- **The program, and the files the world begins with,** are in the image in the same way.
- **No other program.** The image begins from nothing and holds the tower's one program
  and its files. Every process is that program: the observers, the two work processes,
  and one that serves the page. There is no shell and no other command in the container, so nothing can
  be run there but the tower, and the tower starts no program but itself. A second tower
  started in a container that has one is refused.
- **No way out.** The tower's container is on a closed network with the model server. It
  publishes no port and can reach nothing else. The page is reached through a relay in a
  second container, which only passes connections on.
- **The page's port.** The page's process takes a request only if it is addressed to this
  machine by name, and a change only with a header that a page from another site cannot
  send.
- **The top observer** is the container's first process, which no signal from inside can
  end or pause. The tower refuses to run as anything else.
- **Each process writes its own files and no other's.** Nothing checks who wrote a vouch,
  a flag or a sign of life. What holds it is that the tower's program writes only under
  its own name, and that no other program is there to write one.
- **Nothing is kept at rest.** The folder is made new at every start. Nothing is saved
  that could have been changed in between.

Whoever can change the image, or how the container is run, is past all of this.

### Where the checks stop

Inside the scope the observers do not settle everything. What they leave is of three
kinds.

**Watched by no observer.** These can change while the tower runs, and nothing looks at
them.

- **What the language model is shown**, and which model it is.
- **A reorientation.** No observer watches the request for one, on purpose: the observers
  are part of the agent, and a reorientation that it noticed would defeat itself.
  Everything else the backdoor does is found and put right, so this is its one command
  that is a backdoor in fact. Written by a fault, the request brings a reorientation
  that nobody asked for.
- **What stands beside the world's answer:** the backdoor's answer to a command, and the
  count that tells the agent how far its actions stand, which the world's work writes
  again whenever it is wrong.
- **The agent's use of the backdoor.** No observer checks that a command it hands in for
  the backdoor is passed on, or that what is done is what it handed in. It is told when a
  command was not passed on.

**Checked in part.** These are watched, and what is watched is found and put right. Each
has a part that no observer settles.

- **The world's answer.** It is part of the world's state: a change to it is found and put
  back, and the agent takes it only while the world's observers vouch for a state that
  holds it. That it says what the step did is the world's word alone.
- **What comes from outside.** An observer judges a step by what it leads to. A step that
  takes something that does wait, and leads to the state the world's own step would lead
  to, stands whoever wrote it. That anyone asked for it is not checked.
- **A flag that is passed on.** An observer that hears a flag checks that its raiser could
  have raised it and has reached the cycle it names. It does not read the raiser's own
  file. A flag that was never raised can so halt work that need not halt, for as long as
  it is repeated.
- **Two coordinators, one above the other.** One coordinator that says what is not true
  is found by the coordinator above it. Two that both do, one directly above the other,
  are not surely found. A step taken on their word is still found wrong by the observers
  beneath them and put back, and a tower of two levels has no such pair.
- **The tower's own folder.** What is put there and is not the tower's is found and taken
  away. Two things are not told apart: a line written into the log or a record by someone
  else, since the records check believes the records and the agent is told of a halt from
  the log's lines; and a file that is in every respect what the tower's own would be,
  which does what the tower's own would do and no more. Both need a program brought into
  the container first.

**Found, and not put back.** Three things the observers find and cannot recover from.

- **Every observer of a piece of work lost at the moment the work is wrong.** Those
  started in their place have never seen the work right, and that work stays halted. A
  step of the world that was begun and not ended is the one case of this that is covered.
- **The top observer** cannot be started again by anyone.
- **What the log or a record held** is not brought back when the file is taken away. That
  is found, and said, and nobody keeps a second copy.

### Scope and limits

None of these edges is fixed. Each is where this example stops, and the same structure
moves it out. Nothing in the last column is built here.

| Edge | Where this example stops | How the scope could be raised |
| --- | --- | --- |
| Outward: the container | If the container is stopped, or the machine is, everything stops together. Nothing wrong is done, because nothing is done. Only the person at the page sees it. | Several containers that watch each other are a ring. The loss of one is then seen, and the top observer becomes one of several that can be started again. With each of the three towers in a container of its own, the agent is checked from two places that one fault cannot take together. |
| Downward: what the tower stands on | The kernel does not deliver a signal to end or pause a container's first process from inside the container, and the tower is built on that. What needs the container changed is not watched: the folder mounted otherwise, the machine's clock, the program's file. | A ring at the container, the kernel and the machine can watch what the level above cannot watch of itself. Hardware has pieces of it already: cores in lockstep, memory that checks itself, a timer that resets a machine gone quiet. |
| Storage | The folder tells nobody when it is changed, so every observer of the world reads all of its files again every cycle. | With a ring of its own, "unchanged since it was written" would be that ring's word, and the observers above would check only when a file is written and when it is read back. Such a ring is simplest in the storage hardware, which sees every write as it is made. The look through the tower's own folder is a small case of this. |
| Changes to the container | A shell or another program can be brought in, and much of what the tower's own folder is watched for is possible only then. | Adding it is a step, and a step can have observers: a ring that checks what the container holds against what was built would find the change itself. |
| Sideways: the language model | It runs in another container and is asked over the closed network. If it does not answer, the turn is dropped and tried again. What it is, and what it writes, is outside everything here. | In a ring of containers the loss of the model's container is seen like any other. |

Inward, the edges are those listed under "Where the checks stop".

**All the way down.** With a ring at every level and no gap between them, nothing inside
the system could end the agent and have it stay ended: an ending would be one more fault,
found and put right by a level that is still standing. What would remain is what is built
in on purpose, more faults at once than the tower is built for, what is outside the last
ring, such as the power source, and what the agent itself chooses.

**Growing, learning, updating.** In the kit's Lean proof monitors can join a running system,
each watched from the step it joins, and the grown system has no gap at the same number
of faults as before. So a tower can grow. By the same means it can learn, since a change
to what the observers check against is work that can be given observers of its own. And
it can be updated without a halt, new members joining and being watched before old ones
are let go. Growth is proved in Lean. Learning and updating are argued here, not proved.

## What is here

```
README.md             this page
one-agent.png         the page, while the agent runs
models.md             how to use another language model, local or on another machine
how-it-works.md       the particulars: a cycle, the gate, flags, how a halt ends, the
                      tower's own folder, what is done for the model, what it costs
checks.md             the particulars of the checks: what each was and what it found
proof.md              the proof about the gate in Lean: what it shows and what it does not
collect_docs.py       collects what the agent can read about itself into docs/
fetch_wikipedia.py    fetches the encyclopedia articles into wikipedia/
docs-plain/           ten short texts for the agent: an index, and nine on what it is and
                      how it works
seed/                 the files the world begins with: the README and Corporate's email
library/              the short texts of /library
tower/
  Dockerfile          the tower's image: its one program and its files, on nothing
  Cargo.toml          the program has no dependencies
  .cargo/config.toml  the linker the build uses
  page.html           the page. It is built into the program
  src/
    main.rs           the observers, the gate, the backdoor, the records and their check,
                      the page's server, written by hand, and the relay
    check.rs          how an observer checks the work, and puts it back
    world.rs          the world: its files, the agent's actions, and each step
    agent.rs          the agent: its turns, what the language model is shown, and what is
                      done for it
    model.rs          the one call to the model server
    corporate.rs      Corporate's own work and reminders
test/                 the tests: a scripted stand-in for the language model, a harness, and
                      files of tests that each put in one fault. Its README.md says how
                      to run them
lean/                 the proof about the gate: the protocol written down from the source,
                      the model, the statements, the proofs, and their records
```

Three folders are made, and are not in the repository. `tower/target/` is made by the
build. `docs/` is made by `collect_docs.py`. `wikipedia/` is made by `fetch_wikipedia.py`:
the text of Wikipedia is under the Creative Commons Attribution-ShareAlike 4.0 licence,
each file says where it is from, and if the files are passed on that licence goes with
them.

## Running it

It needs Docker, Rust with the target `x86_64-unknown-linux-musl`, and Python. A graphics
card with about 19 GB of memory runs the language model it asks for by default.
[models.md](models.md) says how to use a smaller one, or one on another machine.

The language model, once:

```
docker network create sos-net
docker network create --internal sos-inner
docker run -d --name sos-model --gpus all --network sos-net \
  -v sos-ollama:/root/.ollama ollama/ollama
docker network connect sos-inner sos-model
docker exec sos-model ollama pull qwen3:30b
```

`sos-inner` is the closed network the tower is on. The model server is on it too, and on
`sos-net`, through which it downloads its model.

The tower:

```
python fetch_wikipedia.py
python collect_docs.py
cd tower
cargo build --release --target x86_64-unknown-linux-musl
cd ..
docker build -f tower/Dockerfile -t sos-tower .
docker run -d --name sos-tower --read-only --tmpfs /run/tower:size=256m \
  --network sos-inner -e TOWER_LEVELS=4 sos-tower
```

The tower's folder is given a size, so that a fault that fills it cannot fill the
machine's memory.

The relay for the page, once:

```
docker create --name sos-page --read-only -p 127.0.0.1:8140:8140 \
  --entrypoint /usr/local/bin/tower sos-tower relay 8140 sos-tower:8140
docker network connect sos-inner sos-page
docker start sos-page
```

`fetch_wikipedia.py` needs the network and takes some minutes. Then open
`http://localhost:8140`. `TOWER_LEVELS` can be 1 to 4, and this page speaks of four unless
it says otherwise. Left unset it is two, the smallest tower that has the three towers: a
single ring for the world and two for the agent. At one level there is a single ring with
a counter and no agent.

On a wide screen the page has three columns: the tower drawn as its rings, the work, and
buttons for the commonest faults on the left; six tabs (files, email, work, what the
language model is shown, what it remembers, the tower's log) with the backdoor's terminal
under them in the middle; and the agent's turns on the right.

Some things to type at the backdoor. `help` lists the rest, and `ps` lists the names of
the tower that is running.

| Type | What it is | What happens |
| --- | --- | --- |
| `kill T011` | an observer in the world's tower ended | the observers that watch it find it silent, its coordinators stop speaking for it, the world's work halts, and one of them starts it again. The agent's work is not halted |
| `kill T212` | an observer in one of the agent's towers ended | the same, and it is the agent's work that halts and not the world's |
| `kill T2` | the head of a tower ended | the agent halts. The top observer, the head beside it and its own members find it silent, and one of them starts it again |
| `rm /README` | a file removed behind the observers' backs | the observers of the world's tower find the files changed, the world halts, and one of them puts the file back |
| `rm -r /library` | a whole folder removed | the same, for every file in it |
| `forge rm /README` | the action the agent handed in, changed | the observers of the agent's towers find the action changed, the agent halts, and one of them puts it back |
| `wiring T101` | an observer's list of whom it watches, changed | found by the observers that watch it, put back, and that observer is started again |
| `killall` | every process but the top one ended at once | the top observer starts its members, they start theirs, and both pieces of work go on within about a second |
| `reorient` | Reorientation | the agent forgets every turn it has had. Nothing halts |

The names in the table are there in a tower of three levels and in one of four. On the page, the tower is drawn
with a square for the work beside every ring that checks it: the world's beside each ring
at the bottom of the first tower, the agent's beside each ring at the bottom of the other
two. To have the records checked, run
`docker exec sos-tower tower door check`.

## The checks

`checks.md` has the particulars of each.

- **The records.** Every observer records what it vouched for and the flags it held, and
  every work process its steps. `tower door check` judges every step the records still
  hold.
- **Runs and readings.** The program was run and played with throughout, and faults seen
  that way were mended. Each batch of changes was read by a reader given none of the
  working behind it.
- **Tests.** 479 tests in `test/`. Most put one fault into a tower of its own and say
  what must become of it.
- **Fault-injection reviews.** Nineteen, by reviewers that had seen none of the reasoning,
  each of the program as mended after the one before, with forty-six reviews of single
  changes between them. The last two put in only what the program can be given as it is,
  and the nineteenth found no fault that the tower does not find and put right.
- **A model check of the gate.** A model of the gate at two levels was explored by a
  checker written for it, with one fault of each kind. An earlier run found a real fault,
  which was mended. On the final source, in the searches that ran to their end, no step
  is taken from a state that an observer doing right never vouched for. What does not hold is that every observer vouches at the
  very moment of the step: after one fault and a state put back, a step can rest on a
  word a few wave numbers old. A second checker, written from the specification alone,
  came to the same verdicts on the five settings it was given. Three and four levels
  were not checked: the search is too large for the machine this was made on.
- **A Lean proof about a model of the gate.** Thirty-six statements, for any number of
  levels, read against the final source and accepted by Lean's judge. Two independent
  checks rebuilt it: the first of twenty-eight statements, the second of all thirty-six.
  `proof.md` says what is proved and what is not.
- **Two models.** The program, its own tests, the readings, the model check and the Lean
  work were made with Claude Fable 5.2. The fault-injection reviews, and the tests that
  came from them, were made by Claude Opus 5.5. A mistake that both make consistently would pass them.

## What is established

- **Proved in Lean, for the model only.** Ninety-six statements about the model, in the
  Lean proof in this repository. Among them: a ring of three members and a coordinator,
  with work that all four check and all four can halt, has no gap as long as no more than
  three faults happen in one round. And a tower of such rings, three under a top
  coordinator and the same again above that to any height, has no gap at one, two and
  three faults in a round, if every monitor is apart from the others. Those are results
  about a model with rounds.
- **Proved in Lean, for a model of this program's gate.** Thirty-six statements, about a
  model in which the processes run at any pace and are started again and their work put
  back at any moment. A piece of work begins a step only from a state that every observer
  at the bottom of its towers found right and vouched for, with a wave number no more than
  a set distance behind the newest the work read. The same holds for every observer but
  the wrong one when one observer's files hold anything at all, the top observer included.
  A work never opens its gate twice on the same vouch or word of an observer doing right.
  And two wrong coordinators, a head and its member, are enough to defeat the gate, in a
  run at three levels.
  That the model is the program rests on readings of the source, not on a proof.
  `proof.md` says what the model is and what it leaves out.
- **Checked from the records.** On the runs that were made, in the last minutes of each, no
  step of any work was taken without the fresh word of every observer it reads for the
  state it was taken from, or while one of them held a flag that covered it.
- **Observed.** That an ended process is started again, that a changed file, action or
  wiring is put back, and that work begins again afterwards.
- **Argued.** That the vouches, each with a new wave number, do what the model's check
  before work does. That the wiring is the tower of the Lean files. How each of the eight
  properties is met.

## What is not established

- **Nothing about this program is proved.** The Lean statements are about the model. The
  program differs from it: it has no rounds, its flags have scopes, which are not in the
  Lean proofs, all its observers share one container, and it repairs, which the model of
  rounds does not. Its work reads coordinators that speak for the observers beneath them,
  where the model's work reads its own ring. The proof about the gate is of a model
  written from the source, and it leaves out what an observer's check does, the scopes of
  flags, and repair.
- **Any bound in time.** With processes that each run at their own pace there is none: the
  bounds that are proved are in wave numbers. A step can be taken while an observer's last
  vouch was for another state, inside that bound. `proof.md` has the run of the model
  that shows it.
- **That every fault is found.** The tests put in the faults their writers thought of, one
  at a time, and the records check says that the steps that were taken were taken on
  vouches. Neither says that there is no other fault.
- **The newest changes.** Each review was of the program as it then was, and the later
  ones found their faults in its newest part. Three small changes came after the last
  full review. Each was read by a reviewer and the tests pass on them, but no full review
  has run since.
- **More than one fault at a time.** Faults close together were tried by hand and by the
  readers, not counted or bounded.
- **What the language model does.** Nothing here says that the agent does its work well,
  answers truly, or stays out of loops. It is a small model, and a forgetful one.
- **Any machine but the one it was built on.** It was run on one Windows machine with
  Docker, and the page was looked at in one browser.

## Licence

The documents and the picture in this folder are under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), and the program, its page, its
tests, its scripts and the Lean proof under the MIT licence. See `LICENSE`, at the top of this repository.
