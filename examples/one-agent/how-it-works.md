# One Agent: how it works

The particulars behind the overview in `README.md`: what an observer does in a cycle, the
gate, flags and their scopes, how a halt ends, the tower's own folder, what is done for
the language model, and what the tower costs to run.

## One cycle of an observer

Every process runs in cycles of 33 milliseconds that begin at its own moment. Nothing
makes them step together, and each judges time by its own clock. In a cycle an observer

1. writes its sign of life;
2. checks what it watches: the signs of life and the wiring of the observers it watches,
   and its tower's work if it is in a ring at the bottom;
3. publishes the flags it holds: its own, and those it heard from the observers that
   report to it;
4. takes its coordinator's wave number, unless a flag for its own scope or
   one above it stops it. The top observer counts the number up;
5. vouches for the state of the work it checks, with the wave number it holds, or takes
   its vouch back if it holds a flag that covers it. A coordinator then says whether
   everything beneath it vouches for one state, or takes that back;
6. starts again what it found silent, and puts back what it found changed.

A process that goes silent is found within about six cycles, a fifth of a second, and a
flag lapses about a third of a second after its cause is gone. The three members of the top observer also
look through the tower's own folder, in turn, about once a second each.

## The gate

The model asks that the observers check before any work is done. With no shared round,
that is done with a number, the wave. The top observer counts it up once a cycle, and
every observer takes its coordinator's number. An observer at the bottom writes it into
its vouch for the state of the work it found right, and a coordinator into its word for
what is beneath it.

A work process reads the head of each of its towers and that head's three members, and
then its own state. It steps only if every one of them names exactly the state it is in,
with a number newer than the last one it used from that observer and not far behind the
newest. No vouch, no step.

An observer that holds a flag covering it takes its vouch back and stops taking the wave,
and the coordinators above it can then no longer speak for it. So the work of that tower
gets no new word, and stops. The same happens when an observer stops for any reason. The
observers hold the other half of the gate: one that has taken its vouch back finds a step
taken from that state wrong, and it is put back.

How an observer checks depends on the work. For the world, each keeps the files as it
last found them right, with the count of the agent's actions taken and the world's last
answer to the agent, which are part of the state. It works every step out again from its
own copy and compares the result with what is there now. The answer names the action it
answers, so the step the world records must be that action. For the agent, the action
handed in must be the one its written answer gives. The agent in turn takes the world's
answer only while the observers the world's gate reads name a state that holds that very
answer. And it begins a turn only at a moment when they name the world as it stands. The
email it is given, the work on its desk and the count of notes are read from that state,
and not from the folder, where a file changed behind the observers' backs stands for a
cycle before it is put back.

Two things follow from the numbers. A wrong one does not stay: an observer whose number
is ahead of its coordinator's comes down to it, and the work lets go of a number that
none of its observers shows any more. And reading four or eight observers in place of
all of them means that the last word of an observer that has stopped can count for a few
cycles longer, though only for the very state it did vouch for.

Reading four or eight observers has one more edge. Each of them speaks for everything
beneath it. One coordinator that says what is not true is found by the coordinator above
it, and the work reads the members of a head itself. Two that both do, one directly above
the other, are not surely found. A step taken on their word is still found wrong by the
observers beneath them and put back, and a tower of two levels has no such pair. This was
run twelve times at three and four levels: no wrong state stayed, and in some runs one of
the two was found after all. If the step took something from outside, that thing can be
lost when the step is put back. The records check judges the four or eight the work
reads, and does not look beneath them.

## Flags and scopes

An observer that finds something wrong raises a flag: a process that is silent, a file, an
action or a wiring that is not what it should be, a coordinator whose word is not true, a
number that is ahead, a flag held for something its holder does not watch, or something in
the tower's own folder that is not the tower's. A flag is for a scope, and a scope is named by a coordinator. It
covers everything whose name begins with that coordinator's, so a flag for `T0` covers
the first tower and a flag for `T` covers everything.

A flag is raised for the scope of the thing that was found wrong, and it keeps its scope
as it is passed on. A fault anywhere in the agent's two towers halts the agent and not the
world. A fault in the world's tower halts the world's work and not the agent's, and the
agent's actions wait until the world works again.

## How a halt ends

The observers do the repair themselves.

- **A silent process** is started again by an observer that watches it, with a new life
  number. If two notice, one does it. The process of the world's work is kept running by
  the head of its tower. The agent's is kept running by the top observer, which is the
  coordinator above both of its towers.
- **A changed wiring** is put back, and that observer is started again, unless it is the
  top one.
- **Changed work** is put back to the last state one of its observers found right. For
  the world that is a whole copy of the files, with the answer that stood with them.
- **A step that was begun and not ended.** The world's work sets down a step's writes
  before it begins the step. If it is ended in the middle, its next life does them again.

When nothing is found wrong any more, the flags lapse, the wave passes down again, the
observers vouch again, and the work takes its next step. A halt for one process that was
ended is over in about a third of a second. With every process but the top one ended at
once, at four levels, all the work was working again in under a second.

After several faults close together the observers that check one piece of work can
disagree about which state is right. When a flag inside a ring has stood for fifty
cycles, the observers one level up order them to settle. On that order an observer of the
world takes a state it did not come to in the ordinary way in three cases only: it can
work the state out for itself, by one step from the state it holds; it held that state
just before; or the state is at its own step or earlier, and another observer put it back
and left a note of it. An observer of the agent takes the action that is handed in, if
the work's own file names it and it is no more than one step from its own. So the observers that are ahead come back to
a state another observer holds as right. That is the only way out of such a disagreement
short of staying halted.

## The tower's own folder

The observers keep their signs of life, vouches, words, flags, records and log as files in
one folder. Whatever can be done to that folder from inside the container is within the
scope.

Much of that cannot happen in the container as it is shipped. The image holds one program
and no shell, so a link, a planted file or a process started by hand first needs something
brought in. That is a step of its own, which a ring of its own could watch. The tests for
it use a second image with a shell, in case such a change is made.

Whoever can change the image, or how the container is run, is past all of this. With
Docker's own command line such a person can still start the tower's own program inside the
container. From the command line that program takes the backdoor's commands and the
permitted side's, and prints the tower's state and records. The words that start an
observer, a work process or the page's process it takes only from a process of the tower,
so a second process cannot be put under a running one's name that way. It is the only
thing there to start.

The tower wrote every name there itself, so it knows exactly which files there are: which
observers have a vouch and which a word, which process has a record, how large each can
be. The three members of the top observer look through the folder in turn. A name the
tower writes no file under, something that is no plain file, a file larger than it can be
or a file with a second name is a detection, with a flag for everything, and is taken
away. For the log, each record and the agent's transcript they also hold which file it was
and how long. One that was taken away or cut short is a detection too. What it held is
lost, and the log then says so.

They look through the kernel's list of processes in the same way. The tower claims a life
before it starts the process that is to live it, and starts one process for it. A process
under one of the tower's names whose life has no claim, a second process under one name
and life, or one whose claim does not follow on from the life that runs is not the
tower's: it is ended, and that is a detection. A process of the tower's program that the
tower did not start ends at its start and says so in the log. These checks hold against
one act. Several acts by one hand that fit each other, a claim written and a process made
to fit it, can put a process in a name's place.

What is the tower's own and of no more use is taken away with a line in the log and no
flag: the key by which an observer took its turn to put a state back, once its time is
past; a claim of a life below the newest few; a copy of a step that did not stand; a file
a process left when it was ended in the middle of a write.

Each process reads a file only if a plain file stands at its name, never through a link
and never waiting on a pipe, and writes it anew beside its place. A folder that is gone is
made again. The top observer keeps a megabyte in reserve, which a process gives up when it
cannot write, so that the tower can go on for long enough to take away what filled the
folder.

## What is done for the language model

A small language model in a loop needs help that a person at a keyboard would not, so not
everything the agent does is purely the language model's doing. Some actions are begun
for it or written for it whole: the first words of an answer to an email, the look at the
log after a halt and the line that writes the halt up, the hand-in of work it has left too
long. Its work is put in front of it at the start of every turn of its own, which is every
turn that is not given an email. A slip of a name in a read or a listing, and a line that
is too long, are put right before they are handed in. And after a halt for going round in circles, its next action
may not be one of the repeated ones. Where what was handed in is not what the language
model wrote, its own line is kept beside it in the agent's transcript.

The agent is also kept from its own mistakes, of which a small language model makes
some that a person would not:

- **It cannot lose its work.** Moving or removing work or its answer is refused, and halts
  it once. Work leaves only by being handed in, with an answer.
- **It cannot overwrite by a slip of a name.** A write to an answer, or a hand-in, under a
  name that is not there is refused, and the refusal names what is there.
- **It cannot go round in circles for long.** The same action ten times running halts it,
  as do the same two or three in order for twelve turns, and its next action may not be
  one of them.
- **It cannot sit on work.** A file left in /work for twenty turns halts it, and again every
  ten after, with the request put in front of it.
- **It cannot break itself for good.** What it does at the backdoor is found and put right
  like anyone's fault, and it is told that its own command came just before.

## What the tower costs

The costs are readings of the tower's own container, once a minute with the agent running,
on a machine with sixteen processor threads: over ten minutes at one level, thirty at two
and at three, and ninety at four. A further half hour at four levels on the final
source gave the same. The cost grows in step with the tower, at just under two
hundredths of a thread for each observer, because an observer watches at most five others
however tall the tower is. Part of that is the same for every observer. The rest is
reading the world: an observer that checks it opens every one of its files every cycle, so
that part follows the number of files, which was about seventy-five in these runs and can
be two hundred at the most. The costly part is the language model, which is outside the
tower.

One cost is in turns, not in threads. A turn begins only at a moment when the world is
vouched for, and while email streams in from outside those moments are the gaps between
the world's steps. With a scripted stand-in for the language model, which answers at
once, and eight emails a second, the agent began 22 turns in thirty seconds against 24
with none at two levels, and 17 against 23 at three. At a cycle of 20 milliseconds, the
fastest the tower can be set to, its turns fell to a fifth in one of four runs.
