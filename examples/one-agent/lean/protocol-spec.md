# The gate protocol of One Agent's tower: a specification

This is a specification of the gate protocol as it stands in `code-final-c\tower\src\`, written
so that the Lean model in `lean\OneAgentGate\Model.lean` can be written from it alone. It is
for a tower of any number of levels, a ring of any width, and any value of `FEW`.

Everything it says of the program was taken from the source by reading. Nothing here was
established by running the program. Line numbers are lines of the files in
`code-final-c\tower\src\` as they are in this folder. `code-final-c` differs from `code-final`
in two places: in `main.rs`, in `strays` (`code-final-b`), and in `world.rs`, in the mark of
a world's step and what a new life writes on finding it (`code-final-c`); section 13, last two
rows. `agent.rs`, `check.rs`, `corporate.rs` and `model.rs` are the same text in all three. The model was first written from an
earlier copy; section 13 lists where `code-final-c` differs from `code-earlier`, the copy the
second part of the proof was last read against, and what each difference does to the
statements.

The Lean model is a model of this specification. What is proved in Lean is proved about that
model, and not about the program's source text.

## 1. What is modelled, and one step

A tower of observer processes, up to two work processes, the files they share, and an
environment.

Each process runs its cycle as a fixed sequence of file reads and file writes. **One step of
the model is one read of one shared file, or one write of one shared file, by one process,
together with whatever that process computes before its next file operation; or one action of
the environment.** Between any two steps of one process any other process may take any number
of steps. A file is written whole: it is written beside its place and renamed into it
(`Files::write`, `main.rs:1439-1469`, by `put_plain`, `1173-1187`), so a reader sees the old
file or the new one. A file is read only if a plain file no larger than its kind allows stands
at its name (`Files::read`, `1431-1433`; `read_at_most`, `1120-1122`, and `read_bytes`, `1132-1165`; `most_small`,
`589-595`); otherwise it reads as missing.

Section 10 lists every place where something the source does in two file operations is one
step of the model, or is left out.

There is no clock in the model. Every test the source makes of a time (section 6.1) can come
out either way.

## 2. Names and shape

Parameters: `levels` (the program allows 1 to 4, `main.rs:146-148`), `width` (the members of a
ring; the program has 3, written into `is_name`, `members`, `sibling` and `ring_four`), and
`FEW` (5 in the program, `main.rs:131`). The model has two more settings: which observers do
wrong (6.4), and `overlap`, whether an earlier life of an observer can go on beside its latest
(6.2).

| Item | What | Source |
| --- | --- | --- |
| 2.1 | An observer is named by the way down to it from the top: `T`, then one digit below `width` for each level. `T` is the top observer, `T1` the second member of its ring, `T12` the third member of the ring `T1` coordinates. The names of a tower are those of length up to `levels` + 1 (the `T` counted). In the Lean model a name is the list of its digits written from the bottom up: `T` is `[]`, `T1` is `[1]`, `T12` is `[2, 1]`. | `is_name`, `main.rs:201-203` |
| 2.2 | The coordinator of a name is the name without its last digit; `T` has none. The members of a name are the name with one more digit, if the name is of length up to `levels`; a name of length `levels` + 1 has no members. An observer with members is their coordinator, and it and its members are a ring. A ring whose members have no members is a ring at the bottom. | `coordinator`, `main.rs:205-207`; `members`, `209-211`; `base_rings`, `252-254` |
| 2.3 | The work of an observer. In a tower of one level every observer has the one work there is, a counter (`WT`). In a tower of two levels or more: an observer whose first digit is 0 has the world's work, an observer with any other first digit has the agent's work, and `T` has none. So `T`'s members each head a tower; the first keeps the world and the others keep the agent. In the Lean model the two pieces of work are `first` (the world's, or the counter's at one level) and `second` (the agent's). | `work_of_observer`, `main.rs:291-300`; `kind_of`, `1404-1412` |
| 2.4 | An observer checks its work itself if it is in a ring at the bottom: the coordinator of such a ring (a name of length `levels`) or a member of one (length `levels` + 1). Only these have a look (4.3) and a vouch (4.7). | `base_ring_of`, `main.rs:258-266`; `check` in `observer`, `1869-1872` |
| 2.5 | An observer gives a word (the file kind `roll`) if it coordinates a ring and has a work: every coordinator but `T` in a tower of two levels or more, and `T` in a tower of one level. | `rolls` in `observer`, `main.rs:1877` |
| 2.6 | The heads of a work: in a tower of one level, `T`. Otherwise the members of `T` that have that work: `T0` for the world, `T1` ... for the agent. | `heads_of_work`, `main.rs:313-318` |
| 2.7 | The gate list of a work, in the order it is read: for each head in order, the head, then the head with each digit in turn. That is four observers for the world and eight for the agent in the program, at any height. | `gate_of_work`, `main.rs:323-325`; `ring_four`, `268-272` |
| 2.8 | What is read of an observer, called what it **says**: its word file if its name is of length up to `levels` (it coordinates a ring), its vouch file otherwise. | `says`, `main.rs:330-332` |
| 2.9 | What a coordinator reads for its word, in order: what each of its members says, then, for each member in order, what each of that member's own members says. A member of a ring at the bottom has no members, so at the bottom the second part is empty. | `main.rs:2376`, `2392-2396` |
| 2.10 | A flag is for a scope, and a scope is a coordinator's name. An observer that coordinates a ring is of the scope of its own name; a member of a ring at the bottom is of its coordinator's scope. A flag for scope `f` stops an observer of scope `m` when `m` begins with `f`: `f` is `m` or a coordinator above it. | `scope_of`, `main.rs:361-369`; `covers`, `374-376` |

## 3. What is shared

| Item | File | Holds | Written by | Read by |
| --- | --- | --- | --- | --- |
| 3.1 | `wave/X` | a number | X (`main.rs:2292`, `2309`, `2317`) | X's members, for their own number (`2300`); X's coordinator, to see that X is not ahead (`2098`); X itself (`1883`, `2316`) |
| 3.2 | `beat/X` | X's sign of life: its life, a counter, its process id | X (`1934`); a work process (`2645`) | the observers that watch X (`1735`), for a flag's counter (`2226`), and `restart` (`1787`, `1819`) |
| 3.3 | `vouch/X`, X checking | a state (step, number) and a wave number; or taken back (`- - n`), which still shows its number `n` | X (`1895`, `2324`, `2349`, `2356`) | of a member of a ring at the bottom: its coordinator and that coordinator's coordinator (2.9), a work that has it in its gate list (2.7; `2581`), its coordinator for the number (`2102`), and X itself in a new life (`1891`). Of a coordinator of a ring at the bottom: X itself (`1891`) and its coordinator for the number (`2102`). The world's work also reads what the observers of the agent's gate list say, for its own condition on the agent's action (`world.rs:1448-1459`; 5.8). The agent's work reads what the observers of the world's gate list say, in `vouched_number` (`main.rs:1268-1275`), for `world_vouches` and `world_seen` (section 13). The folder look reads the world's gate list (`main.rs:694`) |
| 3.4 | `roll/X`, X giving a word | the same form as a vouch | X (`1904`, `2335`, `2408`, `2414`) | X's coordinator and that coordinator's coordinator (2.9, and `2081-2082`), X's coordinator for the number (`2103`), a work that has X in its gate list, the world's work and the agent's work as in 3.3, X itself (`1902`) |
| 3.5 | `work/W` | first line: step, number for the state, and a third word while a step from that state is under way (the mark). Further lines: what the step was, and for the world the count of the agent's actions taken; while the world's work file is marked, also what the step is to lead to, what it takes from outside, and the line the file had before the mark (`world.rs:1553-1555`) | the work process W (`world.rs:1547-1556`, `1567`; `agent.rs:1719`, `1722`; `main.rs:2682`); a new life of W that ends a begun step (`world.rs:1315`, `1330`; `agent.rs:1161`, `1165`, `1169`); an observer that puts a state back (`check.rs:464`, `477`, `485`); the backdoor (`main.rs:3011`); the first process at the start (`main.rs:2787`) | W, for its gate and its step (`main.rs:2593`, `world.rs:1370`, `agent.rs:1711`); every observer that checks W, in its look (`check.rs:257`, `395`). Other reads lead to nothing in sections 4 and 5: W for its record of a step (`main.rs:2667`) and in a new life (`world.rs:1295`, `agent.rs:1157`), the agent's work while it waits (`agent.rs:1765`), an observer before it puts a state back (`check.rs:424`), and what the tower tells of itself |
| 3.6 | what the work keeps beside its work file | the world: its files and its last answer to the agent. The agent: the action handed in | the work process, in a step (`world.rs:1563`, `1565`; `agent.rs:1721`); an observer that puts a state back (`check.rs:467-473`, `480-484`); a new life of the world's work that does a begun step again (`world.rs:1272`, `1274`); the backdoor, also when the world's work process itself carries out a command for it that the agent handed in (`world.rs:1395-1420`) | the world's work (`world.rs:1384-1385`; the action handed in at `1448`; for a step from outside, its last answer again at `1539`); the observers that check that work (`check.rs:302-307`, `368`) |
| 3.7 | `flag/X` | the flags X holds: scope, raiser, the raiser's counter, own or heard, what was detected | X (`2284`, `2424`) | the observers X reports to (`2204`); a work process, for the reason of a halt (`2532`) |

A vouch or a word names a state when the file holds three numbers (`vouch_of`,
`main.rs:1615-1618`). The wave number of a vouch or word file is its third word, whether it
names a state or was taken back, and nought if there is none (`vouch_wave_of`, `1621-1623`). A
missing file reads as the empty one: taken back, number nought.

Other files (wiring, lives, records, the log, the world's own files, what waits to come in, the
journal `work/W.next` of a world's step) are not part of the gate and are not modelled: see
section 10.

## 4. An observer

### 4.1 What it holds between its file operations

| Name | What | Source |
| --- | --- | --- |
| `wave` | the wave number it holds | `main.rs:1883` |
| `vouch_wave` | the number in its vouch file | `1892` |
| `standing` | its vouch names a state | `1897` |
| `my_vouch` | the state its standing vouch names | `1899` |
| `roll_wave` | the number in its word file | `1902` |
| `rolling` | its word names a state | `1906` |
| `right` | the state this cycle's look found right, if any | `2119`, `2128` |
| `wrong` | this cycle's look found its work wrong | `2345` |
| `stopped`, `prompt` | section 4.4, for this cycle | `2274-2275` |
| `said` | what it has read for its word in this cycle | `2376` |
| (in a new life) | whether the vouch file it read named a state and is still to be taken back | `1893` |

The check keeps more (`seen`, `before`, `vouched`, `check.rs:106-111`). That is the inside of
the look and is not modelled (4.3).

### 4.2 A new life (`main.rs:1883-1906`)

A process that is started, at the start of the tower or again later, begins so:

1. `wave` := the number in its own wave file (`1883`). If a later life of its name has been
   claimed by then, it ends here, having written nothing (`1888-1890`).
2. `vouch_wave` := the number in its own vouch file (`1891-1892`). If it checks a work and that
   file names a state, it writes the file taken back with the number it read (`1893-1896`).
   `standing` is false and `my_vouch` is nothing (`1897-1899`).
3. `roll_wave` := the number in its own word file (`1902`). If it gives a word, it writes that
   file taken back with that number, whatever it held (`1903-1905`). `rolling` is false
   (`1906`).

Then its cycles begin (`1928`). In the model these are five steps: the read of the wave file,
the read of the vouch file, the write of the vouch file if there is one, the read of the word
file, and the write of the word file if there is one. They are steps of their own because an
earlier life of the same observer may still be writing those files (6.2). The end at `1888`
changes no file, and the model leaves it out: a life that ends there takes no step of the
model after its first read, which a life may always do (6.1).

### 4.3 The look (`main.rs:2119-2140`, `check.rs:237-420`)

Only an observer that checks a work looks (2.4). In the model every observer has the step of
the look in each cycle: for one that does not check, it finds nothing and only settles 4.4.
A look comes to one of three:

- **right**, with a state (step, number);
- **wait**: the work is in the middle of a step, or moved while the observer was looking;
- **wrong**.

What makes a look come to one or the other is the matter of `check.rs` and is **taken as
given**: the model lets a look come to any of the three, with one condition that the source
gives whatever the check holds. A look comes to right with the state (s, h) only if the work
file, when the look read it, held (s, h) with no mark (`check.rs:257-272`: a marked file gives
wait or wrong), and held the very same text when the look read it again at its end
(`check.rs:395-397`: otherwise wait). In the model the look is one step, at the moment of that
last read: it may come to right with (s, h) only if the work file holds (s, h) with no mark at
that step.

`right` is that state if the look came to right, and nothing otherwise (`main.rs:2127-2129`).
`wrong` is true if the look came to wrong (`2130`, `2345`).

A look that has waited longer than the silence time comes to wrong (`check.rs:239`). That is a
test of a time, so in the model a look may come to wrong at any step.

### 4.4 `stopped` and `prompt` (`main.rs:2274-2275`)

- `stopped`: the observer holds a flag for its own scope or for the scope of a coordinator
  above it (2.10; `main.rs:2274`). The flags it holds are those it raised itself, for the hold
  time after its last detection (`2171-2189`), and those it heard from the observers that
  report to it, for the silence time after it last saw the flag's counter rise
  (`2190-2262`).
- `prompt`: less than one cycle's length has passed since this cycle began (`2275`).

Which flags are raised, heard and held is outside the claim. In the model `stopped` and
`prompt` each come out true or false in each cycle, in any way, for every observer, and are
settled at the step of the look (4.3), which every observer has.

### 4.5 The wave (`main.rs:2287-2318`)

Only if `prompt`:

- `T`, which has no coordinator: if not `stopped`, `wave` := `wave` + 1 and it writes its wave
  file (`2290-2293`). `T` is stopped like any other observer when it holds a flag for the
  scope `T`.
- Any other observer, if in this cycle it found its coordinator's sign of life changing (not
  silent, and not only just begun to be watched) and its wiring right (`above_right`,
  `2067-2069`, `2299`): it reads its coordinator's wave file, `theirs` (`2300`).
  If `theirs` is lower than `wave`, or `theirs` is higher than `wave` and it is not `stopped`,
  then `wave` := `theirs` and it writes its own wave file (`2304-2310`).

`above_right` is a matter of signs of life and wiring; in the model it comes out either way.
In the model the read of the coordinator's file is one step and the write of its own file is
the next.

Then the observer reads its own wave file and writes it again if it does not hold `wave`
(`2316-2318`). In the model this is one step, which leaves the wave file holding `wave`. With
no other process writing that file it changes nothing; it matters when an earlier life of the
same observer is still running (6.2).

### 4.6 Its own numbers ahead (`main.rs:2322-2339`)

- If it checks a work and `vouch_wave` is higher than `wave`: `vouch_wave` := `wave` - 1 (nought
  if `wave` is nought), it writes its vouch file taken back with that number, `standing` is
  false and `my_vouch` nothing (`2322-2332`).
- If it gives a word and `roll_wave` is higher than `wave`: `roll_wave` := `wave` - 1 (nought if
  `wave` is nought), it writes its word file taken back with that number, `rolling` is false
  (`2333-2339`).

### 4.7 The vouch (`main.rs:2344-2366`)

Only an observer that checks a work:

- If `right` is a state (s, h), and not `stopped`, and `prompt`, and `wave` is higher than
  `vouch_wave`: it writes its vouch file as (s, h, `wave`); `vouch_wave` := `wave`; `standing`
  is true; `my_vouch` := (s, h) (`2347-2354`).
- Otherwise, if `standing`, and it is `stopped` or `wrong`: it writes its vouch file taken back
  with the number `vouch_wave`; `standing` is false; `my_vouch` nothing (`2355-2363`).
- Otherwise nothing is written.

So a vouch that stands is left standing in a cycle in which the observer is not `stopped` and
its look waited, or it was not `prompt`, or its wave number has not gone up.

### 4.8 The word (`main.rs:2375-2420`)

Only an observer that gives a word (2.5).

It first reads, in the order of 2.9, what each of its members says and what each of their
members says (`2376`, `2392-2396`), each read one step. It reads them all, also when it is
`stopped` or not `prompt`.

To these it adds, if it checks a work itself, its own vouch as it counts here (`2377-2387`):
it names the state `my_vouch`, with the number `vouch_wave`, only if `standing` and this
cycle's `right` is that very state; otherwise it names nothing. (This is the first of the two
mendings the model check tried.)

It **agrees** on a state (s, h) if it is not `stopped`, it is `prompt`, every one of these
names (s, h), and every one of their numbers n has n + `FEW` >= `wave` and n <= `wave`
(`2397-2404`). Then:

- agrees, and `wave` is higher than `roll_wave`: it writes its word file as (s, h, `wave`);
  `roll_wave` := `wave`; `rolling` is true (`2406-2411`);
- agrees, and `wave` is not higher: nothing (`2412`);
- does not agree, and `rolling`: it writes its word file taken back with the number
  `roll_wave`; `rolling` is false (`2413-2417`);
- otherwise nothing.

The source reads the members first, then counts its own vouch, then reads the members'
members, and takes the state from the first in that order. Whether all name one state does not
depend on the order; the model puts its own vouch last.

### 4.9 The rest of the cycle

In order, a cycle is: the check that this life is still the latest of its name
(`1930-1932`); the sign of life (`1933-1934`); for `T`, its start file and its reserve of space
(`1939-1955`); its wiring (`1974-1981`); for a member of `T`, about once a second, the look
through the tower's folder and the list of processes (`1987-2056`); the checks of what it
watches (`2057-2070`); for each member that gives a word, whether that word is true of the
member's own members (`2077-2090`); for each member, whether a number of that member is ahead
of its own (`2096-2110`); flags held out of their scope (`2114-2118`); the look (4.3); flags
that stood too long (`2147-2165`); flags (`2171-2269`); `stopped` and `prompt` (4.4); its flag
file, read, and written if it is not stopped (`2278-2286`); the wave (4.5); numbers ahead
(4.6); the vouch (4.7); the word (4.8); its flag file, if not yet written (`2423-2426`);
repair (`2429-2484`); sleep (`2490`).

The parts not named in 4.2 to 4.8 write the sign of life, the flag file, the wiring, the
start file and the reserve, which are not in the model. They change the wave, vouch, word and
work files and what a work keeps only in three ways, each of which is in the model as an
action of the environment (section 6): an observer is started again (`restart`,
`1775-1851`), a work process is started again (`2480-2484`), and a state is put back
(`check.rs:438-489`). The look through the tower's folder (`2016-2031`, `2447-2460`) takes
away only what `strays` (`687-946`) finds is not the tower's or is a file left beside a
file's place by an ended process; a wave, vouch or word file that an observer that does right
wrote is neither (`most_of`, `603-656`). The look through the list of processes
(`2037-2054`) ends processes, which in the model is a process taking no more steps until it is
started again.

## 5. The work process

### 5.1 What it holds

| Name | What | Source |
| --- | --- | --- |
| `used` | for each observer of its gate list, the wave number it last used from that observer | `main.rs:2560` |
| `mine` | the state of the work as this process itself last left it; nothing in a new life | `2562` |
| what it wrote | the state this process itself last wrote into its work file with no mark, until `mine` takes it | `world::write_work`, `world::wrote`, `world.rs:1148-1168` |
| `said`, `vouches` | what it read at its gate in this cycle | `2581-2582` |
| `step`, `hash` | its own state as read at the gate in this cycle | `2595` |
| `gate.wave` | the newest wave number among what it read that names a state | `2614`, `2650` |

### 5.2 A new life (`main.rs:2552-2572`; `world.rs:1289-1339`, `1361`; `agent.rs:1155-1176`)

Before its cycles, a new life of the world's or the agent's work looks for the mark of a step
the life before it began. If no later life of its name has been claimed (`world.rs:1292`,
`agent.rs:1158`), it may write the work file with the mark taken away, or with the end of the
step (`world.rs:1315`, `1330`; `agent.rs:1161`, `1165`, `1169`). When the world's new life
takes the mark away, it writes back the line the state had before the mark, which the marked
file carries as its last line (`world.rs:1306-1307`, `1312-1315`; the mark, `1555`), so that
the work file is again what it was before the mark. The world's new life may
first do the step's writes of the world's files and of the answer again from the journal the
step wrote before its mark (`redo`, `world.rs:1209-1277`, used at `1325`). Such a write of the
work file also leaves that state as "what it wrote" (`write_work`, `world.rs:1148-1153`).

Then it reads what each observer of its gate list says, in order, and sets `used` to the
number each shows (`main.rs:2560`): a new life takes what it finds as used up. If a later life
of its name has been claimed by then, it ends there (`2568-2570`). `mine` is nothing
(`2562`).

In the model the look for a begun step is not followed. Its writes are among the
environment's writes (6.3), and a new life begins with "what it wrote" holding any state or
none.

### 5.3 The gate reads (`main.rs:2581-2582`)

Each cycle it reads what each observer of its gate list says, in order, one read a step.

### 5.4 Letting go (`main.rs:2586-2592`)

`top` is the highest number shown by what it just read, taken back or not. If some `used` is
higher than `top`, every `used` higher than `top` is set to `top`.

### 5.5 Its own state (`main.rs:2593-2606`)

It then reads its work file: the state (s, h), and `settled`, which is true when the file has
no mark (`2593-2596`). This read comes after the gate reads.

If `mine` is nothing, or is not (s, h): every `used` is raised to the number that observer
showed in this cycle, if that is higher; and `mine` := (s, h) (`2600-2606`). (This is the
second of the two mendings.) The model sets `mine` to (s, h) in this step in either case,
which is the same value.

### 5.6 Fresh, and open (`main.rs:2614-2620`)

`newest` is the highest number among what it read that names a state, nought if none does
(`2614`). What it read from one observer is **fresh** if `settled`, it names (s, h), its number
is higher than that observer's `used`, and its number + `FEW` >= `newest` (`2615`). The gate is
**open** (`may`) if every one is fresh (`2616`). If it is open, each `used` := the number read
from that observer (`2617-2620`): the gate uses up what it opened on, whether or not a step
follows.

In the model the gate reads end with one step that holds 5.4, the read of 5.5, and 5.6.

### 5.7 What it checks of its own state before a step

With the gate open, and before it writes anything:

- **The world's work** reads its work file again; if that is not (s, h) with no mark, it does
  nothing in this cycle (`world.rs:1370-1373`). Then it reads what it keeps, works the number
  for the state out again from that and the count in its work file, and does nothing if that is
  not h (`world.rs:1384-1387`).
- **The agent's work** reads its work file again; if that is not (s, h) with no mark, it does
  nothing (`agent.rs:1711-1712`). It does not work the number out again from the action handed
  in.
- **The counter**, in a tower of one level, reads nothing again (`main.rs:2680-2683`).

In the model what the work keeps is its number: two that have one number are one (section 10).

### 5.8 The step

A step is taken only if, besides, the work has something to do and `still()` holds: the gate
was open and less than one cycle's length has passed since this cycle began (`Gate::still`,
`main.rs:2522-2524`; asked at `world.rs:1399`, `1462`, `agent.rs:1712`, `main.rs:2681`). What
there is to do, and the world's own condition on taking an action of the agent's
(`world.rs:1429-1461`), are outside the gate. So is the world's pass that carries out a
command for the backdoor and then takes no step (`world.rs:1395-1420`), and the agent's wait
for the world to confirm its earlier actions (`agent.rs:1712`). In the model the work may go on
or stop here in any way.

- **The world's work**: writes the journal of the step, `work/W.next`, a file the model does not
  have (`world.rs:1546`); writes its work file as (s, h) with the mark (`1547-1556`); writes
  what it keeps, the world's files and, for an action of the agent's, the answer
  (`1563-1566`); writes its work file as (s + 1, the number of the new state) with no mark
  (`1567`).
- **The agent's work**: writes its work file as (s, h) with the mark (`agent.rs:1719`); writes
  the action handed in (`1721`); writes its work file as (s + 1, the number of the action) with
  no mark (`1722`).
- **The counter**: writes its work file as (s + 1, the value of s + 1) with no mark, and
  nothing else (`main.rs:2682`).

**A step begins** at the write of the mark, and for the counter at its one write. Each of the
writes is one step of the model; the journal is no step of the model, as it writes no file of
the model. The last write leaves the new state as "what it wrote".

### 5.9 The end of a cycle (`main.rs:2662-2670`)

If this process wrote a state with no mark in this cycle, `mine` := that state
(`2662-2664`). The work file is read once more (`2667`), only to see whether a step is to be
written into the record; `mine` does not take what that read finds.

## 6. The environment, and the faults

### 6.1 Pace

Between two file operations of one process any other may do any number. Every test of a time
in the source can therefore come out either way, and the model lets it:

| The test | Source | In the model |
| --- | --- | --- |
| `prompt` | `main.rs:2275` | either, each cycle (4.4) |
| `still()` | `main.rs:2522-2524` | the work goes on or stops (5.8) |
| a look that waited too long | `check.rs:239` | a look may come to wrong (4.3) |
| silence, and so `above_right`, flags for silence, and starting again | `main.rs:1734-1754`, `2067-2069` | either (4.5); `stopped` either (4.4); a process is started again at any step (6.2) |
| how long a flag is held | `main.rs:2189`, `2258` | `stopped` either (4.4) |

### 6.2 A process is started again

An observer other than `T`, or a work process, is started again at any step. The new life
holds nothing of the old; the files stay; it begins as in 4.2 or 5.2. No new process ever runs
as `T`: `restart` returns at once for `T` (`main.rs:1778-1780`), no life is read for `T` by
its watchers (`1744-1746`), and a process started as the observer `T` is refused at its start
(`3977-3978`). `T` is the container's first process (`run`, `2691-2702`, `2794`) and is never
ended by a write that fails (`1462-1466`; section 13).

**How a process is started again** (`restart`, `main.rs:1775-1851`). The restarter claims the
next life of the name (`1816`, by `claim`, `1571-1585`); ends, by a signal that cannot be
caught, the process named in the name's sign of life and every other process of the tower's
program that is started for that name, except one that lives a life claimed after its own
(`1819-1842`, `mine_to_end`, `1686-1691`); looks once more whether a later life has been
claimed meanwhile, and then starts nothing (`1846-1848`); and starts the new process
(`1849`). A process started for an observer or a work ends at its start, before anything else,
if its parent is not the tower's program or its life has no claim (`3954-3976`). A new life
ends, having written nothing, if a later life of its name has been claimed by its first check
(observer `1888-1890`; work `2568-2570`, after the reads of `2560`; and the new life's look for
a begun step checks first, `world.rs:1292`, `agent.rs:1158`). Every life checks again at the
top of each cycle (`1930-1932`, `2575-2577`). The members of `T` look through the list of
processes about once a second and end every process of the tower's names that is not the
running life of its name (`strangers`, `513-565`; `running_lives`, `481-495`; `chain`,
`463-473`; used at `2037-2054`). The look through the tower's folder keeps a claim that a restarter left with
two names, the claim and its own file beside it, when it was ended between the link and the
removal in `claim` (`strays`, `main.rs:710-716`, `741`, `755`, `763-785`); in `code-final` it
took such a claim away as somebody else's. Such a claim is of a life for which no process was
started. Kept, it makes the running life of its name end at its next check (`1930-1932`,
`2575-2577`), and the name is started again past it once the grace time is over
(`starting`, `1564-1567`; `restart`, `1799-1801`). It starts no process and lets no earlier
life go on.

**Two lives of one name at once.** By reading, the final source leaves two ways in which a
life runs beside a later one:

1. A life that is started after a later life of its name was claimed (a restarter held up
   between its last look at `1846` and its start at `1849`). It reads its wave file (an
   observer, `1883`) or what its gate list says (a work, `2560`), finds the later claim and
   ends (`1888-1890`, `2568-2570`). It writes nothing.
2. A life that was ended by the signal of `restart` or of a member of `T`. The signal is sent
   and not waited for (`1821`, `1840`, `2046`). From knowledge of Linux, not from the source: a
   process that has been sent this signal completes at most the one system call it is in, or
   enters next, and then ends. So one file operation can still land after the signal was
   sent. Of the files the model has: of an observer, one rename (`put_plain`, `1174`) of its
   wave, vouch or word file; of a work, one rename of its work file, or of the answer or the
   action handed in, or one write or removal of one of the world's files (`store` writes them
   in place, `world.rs:436`, `472`, `476`, so such a file can be left part written). It may
   instead be an operation on a file the model does not have (the journal, an archive copy, a
   file of the agent's, a folder of the world's, the log). Whether it can land after the
   next life's first file operation is the kernel's matter and is not settled by reading; if it
   can, nothing in the source bounds how long after.

The model has a setting for this, `overlap`. With it, every earlier life of an observer may go
on taking steps for as long as it likes, beside the latest. Without it, only the latest life
takes steps. G1, G2, G3, G5 and the extras are stated for both. The statements about the wave
as a clock, and G4, are stated without it: with it, an earlier life can write a lower number
over a higher one (`one_late_write`: one step of the earlier life is enough), and can record a
stopping that the bound does not cover (`G4_needs_one_life`). The other runs are given
without it, and are runs with it too.

For a work the model has one life at a time. By the reading above, two lives of one work in
the final source run beside each other only in way 1, which reads and ends, and in way 2, in
which the ended life does at most one more file operation: it cannot read its gate or its own
state and then also write. That one write the model takes as one of the environment's (6.3).
So a work's gate is opened by one life at a time, as in the model, but for a process started
from outside (the next paragraph).

Outside the model: a process of the tower's program started by a hand from outside, from a
shell that has ended, has the container's first process, the tower's program, as its parent
(`started_by_tower`, `4018-4041`), and so passes the test at its start if its life has a claim.
Under the life that runs, whose claim stands, it runs beside that life, both doing everything,
until a member of `T` next looks through the list of processes (each member every thirty of its
own cycles, `1987-1989`; "two processes run under the name", `546-561`) and ends them, but for
itself (`2039`); two such work processes can each open their gate on one write, and two such
observer processes can each write their wave file, so that it goes down. With a claim written for it that follows on,
it is taken as the next life of its name, and the life it replaces runs on until its next
check, for up to the rest of one cycle (`1930`, `2575`); `code-final\how-it-works.md` (lines
125-131; there is no such file in `code-final-c`) and `docs-plain\6-what-nobody-checks.txt`
(lines 81-90, the same in both) say so. Either is a start of a process by
the environment, which is not one of the model's actions or faults.

### 6.3 A work file is written by another process

At any step, a work file comes to hold any state, with or without a mark; and what a work
keeps comes to be anything. This stands for every write of these by a process other than the
work process in its step: an observer that puts a state back (`check.rs:438-489`), a new life
of the work that ends a begun step (5.2), a write of an ended life that lands late (6.2), and a
change behind the observers' backs, by the backdoor or otherwise, also when the world's work
process itself carries out a command for the backdoor (`world.rs:1395-1420`). The model does
not say which of them it is.

### 6.4 An observer doing wrong

For an observer that does wrong, at any step, its wave file, its vouch file and its word file
each come to hold any value. It takes no steps of its own, and it is the one doing wrong for
the whole run: an observer that does wrong for a while and is then right is covered, as far as
the others can see, because "any value" includes the values a right observer would write. Its
flags and its sign of life are covered by 4.4, 4.5 and 6.2, which let every other observer be
stopped, find its coordinator right or not, and be started again, in any way. A work process is
never the one doing wrong.

The three cases of the fault model are: no observer does wrong; one does; and, for G6 only,
two do.

## 7. The start

Every wave file holds nought (in the source it is missing, and reads as nought, until its
observer's first cycle writes it at `main.rs:2316-2318`), every vouch and word file is empty,
every work file holds step nought with no mark, and every process is at the beginning of a
first life (4.2, 5.2). In the source the first process writes each work file with the number of
the state the tower starts with (`main.rs:2780-2788`) and starts only `T` (`2794`); every other
process is started by `restart` as its life 1, once its watchers find it silent. The model
starts each work file at (0, 0), and 6.3 covers any other.

## 8. What is kept for the theorems

These change nothing in the model.

**8.1 The record.** A list of events, each added by the step that makes it:

| Event | Added when |
| --- | --- |
| `looked X (s,h)` | X's look step comes to right with (s, h) (4.3), whether or not a vouch follows |
| `found X (s,h) n` | X writes its vouch naming (s, h) with number n (4.7, first case): its look of this cycle found (s, h) right, it is not stopped, it is in time, and n is the wave number it holds |
| `word X (s,h) n` | X writes its word naming (s, h) with number n (4.8) |
| `halt X w` | X's look step settles `stopped` as true (4.4); w is the wave number it holds then |
| `opened W Y i` | W's gate opens (5.6), for each observer Y of its gate list; i is the write number of what it read from Y |
| `spent W Y i` | W counts what it read from Y as used without opening on it: at each read of a new life (5.2), and for each Y when it finds a state that is not `mine` (5.5) |
| `own W c (s,h)` | W, in its cycle c, reads its work file again and it is (s, h) with no mark (5.7) |
| `number W c (s,h)` | the world's work, in its cycle c, reads what it keeps and it has the number h (5.7) |
| `begin W c (s,h) N` | W, in its cycle c, begins a step from (s, h) (5.8); N is `newest` of that cycle (5.6) |

**8.2 Write numbers.** Each vouch file and each word file carries the number of writes it has
had. Every write of the file by its own observer gives it the next number. What a reader holds
of a file carries the write number it read.

**8.3 Cycles of a work.** Each work counts the cycles it has begun, over all its lives.

## 9. The theorems, in words

**9.1 Words used.** A wave number here is always a number a process holds or writes. A "look"
is always a recorded one, the event `found` of 8.1: the observer looked, found the state
right, and wrote its vouch for it. A look that came to right while the observer was stopped,
late, or held no higher number than its last vouch is not recorded. So "found right in an
earlier look" says the observer looked, found it right and vouched; and "has no look of a
state" says only that it never vouched for it. `d` is how many levels an observer is below
the head of its tower: 0 for the head, 1 for its members. "On the way down to Y" means Y
itself and every observer above it up to and with the head of its tower.

| Name | Statement |
| --- | --- |
| G1 | No observer does wrong. When a work begins a step from a state, with N the newest number it read at its gate, every observer Y that checks that work found that state right in an earlier look, in a cycle in which it held a number m with N <= m + `FEW` * (d/2 + 1), the division rounded down. |
| G2 (chain) | The same for every Y that does not do wrong and has no observer doing wrong on the way down to it, whoever else does wrong, and however many: observers off that way, and `T` in a tower of two levels or more (in a tower of one level `T` is the head, and is on the way). Also for a coordinator's word in place of a look. |
| G2 (past) | If one observer above Y on the way down to it does wrong, q levels below the head (q < d), and no other on that way does, Y included: the same as G1 (for a look; no statement is made for a word) with the bound `FEW` * ((q+1)/2 + 1 + (d-q)/2). |
| G2 (one) | If at most one observer does wrong, anywhere: the same as G1 (for a look) for every Y that is not that one, with the bound `FEW` if d <= 1 and `FEW` * ((d+3)/2) otherwise. |
| clock | Without `overlap` (6.2). While Y and every observer above it up to `T` do not do wrong, Y's wave file never goes down, is never above `T`'s, and the numbers of Y's looks rise with the looks. With `T` doing wrong there is a run (two levels, rings of three, only `T` doing wrong) in which `T0`, which does not do wrong, finds one state right at a number and later another state at a lower number. With `overlap` there is a run (`one_late_write`) in which one step of an earlier life lowers a wave file. |
| no time bound | With no fault, in one tower of two levels (rings of three, `FEW` = 5, the world's work), for every D there is a run in which a step begins in a state in which `T`'s wave file is already D or more above N, and no look recorded has a number above N. It is a statement about the numbers in that state: it rules out any bound of `T`'s file at the step by N, or by the number of a look, plus a fixed amount. |
| tight | With no fault, the bound of G1 is met exactly: for `T00` (d = 1) at two levels, and for `T000` (d = 2) at three levels, both with rings of three and `FEW` = 5. With one observer doing wrong, the bound of G2 (one) is met exactly for `T0000` (d = 3) at four levels, rings of three, `FEW` = 5, with `T00` doing wrong; there the bound of G2 (past) is the same. No other bound is shown met. |
| G3 | A work never opens its gate on a write of a vouch or word, by an observer that does not do wrong, that it opened on before or counted as used. A write is told by its write number (8.2): every step leaves a vouch or word file of such an observer as it was or gives it the next number. This is about the files the work reads at its gate (2.7). At three levels or more it does not read the vouches of the members of the rings at the bottom, and one such vouch can stand behind more than one step. Two examples are stated, both with no fault and two steps from one state in two cycles: in the tower `T`, `T0`, `T00`, `T000` (three levels, rings of one) with one look of `T000`; and in the program's shape (three levels, rings of three), with exactly one look of each of the nine members of the rings at the bottom of the world's tower, none of which the work reads. (In these runs the state is put back between the two steps by the environment.) |
| G4 | Without `overlap` (6.2). Y and every observer above it up to `T` do not do wrong. After Y begins a cycle stopped, holding w, every step of its work that begins before Y has recorded another look has N <= w + `FEW` * (d/2 + 1). The same for a coordinator and its word. The stopping enters the bound only as a moment at which Y held w. Apart from the bound, and with or without `overlap`: a look is recorded only by the vouch step of a life that holds that number, is not stopped, is in time, and holds that state as found right; a word only by the word step of a life that holds that number, is not stopped and is in time, and, where the coordinator checks the work itself, holds that state as found right. (What a life holds as found right, and as stopped and in time, is what the look step of the same cycle left, by the order of 4.9: only that step sets them. That is by reading, and is not stated.) Both hypotheses are needed, each shown by a run at two levels for `T00` and a vouch: with `T` doing wrong (two runs, one of them with one stopping only); with the head `T0` doing wrong and `T` right; with two lives of one observer and nobody doing wrong; and with one step of an earlier life of `T0`. No statement is made for the word. G2 still holds there. |
| G5 | No step is taken from a state of which some observer checking that work has no look, in the whole run so far (that observer not doing wrong, and with nobody doing wrong on the way down to it, or at most one observer doing wrong in all). This is G2 read the other way. It says nothing of a state that was found right once and is put back later. The state of a step is the state the work read. Nothing is stated of a change that lands after its reads; by reading, the mark and the last write write over a change to the work file; a change to the world's files may be written over by the step's writes or may stay, by when it lands (`store` writes only the files that differ when it reads them again, `world.rs:445-477`, and only as far as it gets), and one that stays is found wrong; for a step from outside the world's work reads its last answer a second time (`world.rs:1539`) and carries it, changed or not, into the number of the new state without writing it, and the observers that hold the state before then find the new one wrong (`check.rs:328`). Before a step from (s, h), in the same cycle, the world's and the agent's work read the work file again as (s, h) with no mark, and the world's read what it keeps with the number h. |
| G6 | Three levels, rings of three, the head `T0` and its member `T00` doing wrong: there is a run in which `T000` is stopped and the world's work begins a step from a state of which none of `T000`, `T001`, `T002` has a look: none ever vouched for it. (Nothing that does right reads what those three say, so such a run needs nothing of them, and does not need `T000` to be stopped.) |
| a second reader (extra) | What is read of an observer that does right has been recorded (its word or its look, with that number); a step only adds to the record; whenever the record holds, for every observer of a work's gate list that does right, that it said one state with a number no more than `FEW` behind some N, every observer that checks that work, does right and has nobody doing wrong on the way down to it has a look of that state with a number m, N <= m + `FEW` * (d/2 + 1); and a reader that read each file of the gate list at a moment of its own, each naming one state with a number no more than `FEW` behind N, meets that at its last read and after. Nothing is said of whether the reader has seen the words before, of a mark, or of an observer with someone doing wrong above it. |
| the look step | A look step that comes to right with a state (the event `looked`, recorded or not as a vouch after) is a step at which the work file of the work that observer checks holds that state with no mark (4.3). Every recorded look (`found`) comes after such a look step of the same observer for the same state. That it is the look step of the same cycle is by reading, and is not stated. |

## 10. Abstractions, and what each leaves out

1. **The inside of the look.** Whether a look is right to find a state right is not modelled:
   a look comes to right, wait or wrong in any way, but to right with (s, h) only when the
   work file holds (s, h) with no mark (4.3). Left out: what the observer keeps of the last
   right state, the working out of a step, the order to settle, the count of the agent's
   actions, the rules about the agent's conduct. So no theorem here says that a state found
   right is a right state, or that an observer has found no other state right since.
2. **The look is one step.** The source reads the work file at the beginning of the look and
   again at its end, and what the work keeps in between. The model has one step, at the last
   read. Left out: that the same text stood at the first read.
3. **Flags.** `stopped` comes out either way in each cycle (4.4). Left out: who raises a flag,
   for which scope, how it is passed on, how long it is held, and the flag files themselves.
4. **Time.** Every test of a time comes out either way (6.1). Left out: every bound that rests
   on a process being in time. No theorem here bounds anything in the count of `T` or in
   cycles.
5. **Repair.** Putting a state back is a write of the work's files by the environment, of any
   value at any step (6.3); starting again is at any step (6.2). Left out: which state is put
   back, by whom, and when.
6. **A new life of a work** does not look for a begun step in the model; those writes, the
   world's journal and what a new life does again from it, are among those of 6.3, and "what
   it wrote" starts as anything (5.2).
7. **What the work keeps** is one number, read in one step and written in one step. The world
   keeps many files and an answer, written in two writes or more (`world.rs:1563-1566`) and
   read in two (`1384-1385`). Two contents with one number are one in the model.
8. **What there is to do.** Whether a work has a step to take, which step, and the world's
   condition on the agent's actions are not modelled: with its gate open a work goes on or
   not, and the state a step leads to is any (5.8).
9. **The read-back of its own wave file** (4.5) is one step that leaves the file holding the
   number the observer holds: the read and the write that may follow it are not two steps.
   The step is placed at the read when the read finds the file right, and at the write
   otherwise; either way it does what the source does at that moment.
9a. **Lives.** With `overlap`, every earlier life of an observer may go on without end; the
   final source lets one take at most a read (6.2, way 1) or one late write (way 2). Without
   `overlap` the model leaves out that an earlier life can do anything after its next life
   has begun. A work has one life at a time; a late write of an ended work life is a write of
   6.3. A process started from outside (end of 6.2), under the life that runs or with a claim
   made for it, is not in the model.
10. **What is computed between two file operations** is taken with one of them. Letting go
    (5.4) and the deciding of the gate (5.6) are taken with the read of the work file (5.5).
    `T`'s count and the write of its wave file are one step: it reads no shared file between
    them. The beginning of a work's cycle, which reads nothing, is a step of its own. Where
    the source writes a file only under a condition (4.2, 4.6, 4.7, 4.8), the model has the
    step also when nothing is written: it then changes no file.
11. **The reads for "word not true" and "wave ahead"** (`main.rs:2077-2110`) lead only to flags
    and to starting a member again, which 4.4 and 6.2 cover. They are not steps of the model.
12. **An observer doing wrong** has no steps; its three files hold anything (6.4). It does not
    write the work's files as itself, but 6.3 lets them be written by anyone.
13. **A file that cannot be read** (`check.rs:257-263`, `main.rs:2593-2596`) is not modelled:
    every file can be read.
13a. **A file that cannot be written.** A write that still fails after its tries, and after
    the reserve of space is given up and what is not the tower's is taken away, ends the
    process that made it (`main.rs:1447-1467`), which in the model is a process that takes no more steps, until it
    is started again. `T`, the container's first process, is not ended: it goes on without
    that write. At two levels or more `T` writes only its wave file, and what its readers then
    see is what a run of the model shows in which `T` counts later; at one level `T` also
    vouches and gives a word, and a failed write of those leaves a file that a `T` that does
    right would not leave (section 13).
14. **Signs of life, wiring, lives, records, the log, the page, the backdoor, the language
    model, the other files of the world and the agent, the look through the tower's folder and
    through the list of processes** are not modelled.
15. **`width` is one number** for every ring. In the source it is 3.
16. **The start** has every work file at (0, 0) (section 7).

## 11. Where the source differs from `model-check\model-spec.md`

The model check's specification follows an earlier copy of the program, at two levels. Its
line numbers are that copy's. In the order of its sections, with the lines of `code-final-c`:

1. **Levels (its section 2).** It has two levels. The source runs at one to four, and this
   specification is for any number. At three levels or more a coordinator reads its members'
   members too (2.9; `main.rs:2388-2396`), which at two levels reads nothing; and heads'
   members give words and not vouches (2.8).
2. **One level.** The source has a tower of one level with a counter, whose step has no mark
   and no second read (5.7, 5.8). The model check has no such shape.
3. **`T` can be stopped (its 8.1).** It says `T` is never stopped or flagged. In the source `T`
   does not count in a cycle in which it holds a flag for the scope `T` (`main.rs:2290`, 4.5
   here), and such a flag can be raised by its members and heard by it.
4. **The look (its 5.3).** It models the look in three reads with what the observer keeps. Here
   the look is taken as given (4.3).
5. **Flags (its 5.4, 8.4).** It has one mark per observer set by the environment, and the
   raiser's own flag held a count of cycles. Here `stopped` is free each cycle.
6. **The wave (its 5.5).** The same rule. Its read-back of the wave file exists only in runs
   with a wrong number; here it is a step of every cycle (4.5).
7. **The word (its 5.7).** The rule that a coordinator speaks on no number ahead of its own,
   which it cites from a working folder, is in the source here (`main.rs:2402`). The first
   mending is at `main.rs:2383-2386`.
7a. **The reads for the word.** Its head reads no member when it is stopped, late, or its own
   vouch does not count, and reads no further once one does not agree (its 5.7). The source
   reads every one in every cycle (`main.rs:2376`, `2392-2396`) before it tests anything
   (`2397-2404`), and so does this model (4.8). What is written is the same.
8. **Members' numbers ahead (its 5.8)** is `main.rs:2096-2110` and `2445` here, by the silence
   time, and reads the member's word file too. It is not a step of this model (item 11 of
   section 10).
9. **Repair (its 5.9).** It models the put-back by the observer. Here it is 6.3. The source's
   put-back follows a state put back by another only if that observer left its note
   (`check.rs:250-254`, `450`), and an order to settle takes only a state near the one held
   (`check.rs:283-287`); neither is in either model.
10. **The end of a work's cycle (its 6.6).** It has one more read of the work file at the end of
    every cycle, which becomes `mine`. The source here does not read the file back: `mine`
    becomes what the process itself wrote in the cycle (`main.rs:2662-2664`,
    `world.rs:1148-1168`; 5.9 here), and when the work finds a state that is not `mine`,
    `mine` becomes that state at once (`main.rs:2605`; 5.5 here). The model check's results
    name that end-of-cycle read as the reason the second mending alone did not hold.
11. **A new life of a work (its 6.5).** The same in the source, but the write that ends a begun
    step is left in "what it wrote" and becomes `mine` at the end of the new life's first
    cycle, whatever the work file held when that cycle read it (`world.rs:1151`,
    `main.rs:2662-2664`).
12. **The agent's second read (its 6.4)** is `agent.rs:1711` here.
13. **A process doing wrong (its 8.7)** could also write the work's files a set number of times.
    Here it is its own three files only (6.4), and the work's files are written by the
    environment without limit (6.3).
14. **A wrong number in one file (its 8.6)** is not a fault of its own here: it is covered by
    an observer doing wrong (6.4), except that the observer is then left out of every claim
    for the whole run.
14a. **Lives.** It ends the old process before the new one begins. Here an earlier life of an
    observer may go on (6.2).
15. **Pace (its 8.1, 8.3).** It has a free pace, a clock pace and whole cycles in rounds, and a
    hold-up. Here there is the free pace only.
16. **Contents (its 3.2).** It has named contents and a rule for which is a valid step on. Here
    what the work keeps is a number and the look is given.
17. **Bounds.** It counts the wave and the steps up to small bounds. Here nothing is bounded.

## 12. Where the author's account differs from the source, and one run

Read, not run, in `code-final-c`.

1. `docs-plain\3-the-observers.txt` (line 68) says a coordinator takes its word back if a
   member's word "is more than a few cycles old". The source compares wave numbers, not cycles
   (`main.rs:2402`).
2. The comment at the head of `main.rs` (lines 9-10, 27-29) and at `work_loop` (`2546-2551`)
   say a work is checked by, and steps on the vouches of, "the four observers of its ring".
   The source reads the gate list of 2.7, which at three levels or more holds no member of a
   ring at the bottom.
3. The comment on `FEW` (`main.rs:130`) describes one use. It is used in six places: the gate
   (`2615`), the word (`2402`), the check of a member's word (`2082`), the world's condition on
   the agent's action (`world.rs:1453`), the check of the records (`main.rs:3564`), and the
   reader `vouched_number` (`main.rs:1272`).
4. Two items of the earlier copies were about `test\gate.py`, `test\README.md` and
   `test\hunt_1.py`. `code-final-c` has no `test` folder, and they were not read again.
5. The outline that came with the first task says a work takes a step "after it has worked out
   again that its own state is the state named". The world's work does
   (`world.rs:1384-1387`). The agent's work reads its work file again and no more
   (`agent.rs:1711`). The counter does neither (`main.rs:2680-2683`).
6. The same outline says a coordinator names a state "only in a cycle in which its own look
   found that state right". That holds for a coordinator of a ring at the bottom. A coordinator
   higher up has no look (`check` is none, `main.rs:1869-1872`), and its word rests on what it
   reads.

**A run in which a step is taken while an observer's last vouch was for another state.** The
model check judged a stronger form than G1 ("P-gate-last": at a step from a state, each
observer's vouch names that state, or the state it most recently ceased to name is that
state) and found it to hold with both mendings within its bounds. The run below breaks it, in
a tower of two levels. In the model check's own model it needs one observer stopped by a flag
once and no other fault; there it is 91 steps long, with the wave counted to 3, and that
checker's search with the wave counted to 3 was cut off at runs of 64 steps
(`faithfulness\pgate_last_replay.txt` of the first pass, not in this folder). In the program
more flags are raised along the way: see below the table. G1 to G6 above do not claim this
stronger form, and the run does not break them. The owner has decided that it is listed and
not closed. It is a run of the model (the model has not changed since it was replayed against
it), and by reading of `code-final-c` a run of the final source too, with the needs listed below
the table: none of the rules it goes through changed (section 13). `x` is the state the work is
in at the start and `x'` the state one step on; `A` is the member `T00`.

| # | Who | What | Source |
| --- | --- | --- | --- |
| 1 | all | `T0` and its members vouch for `x` with number 1; `T0` gives the word (x, 1). The work's gate opens on these; it reads its own state again and will step | `main.rs:2347-2354`, `2406-2411`, `2615-2620`; `world.rs:1370-1387` |
| 2 | `T0` | a cycle K1: its look finds `x` right; it takes number 2; vouches (x, 2); reads its members' vouches, which name `x`; it agrees. Its write of the word (x, 2) is late | `main.rs:2127-2128`, `2299-2310`, `2347-2354`, `2375-2404` |
| 3 | `A` | begins a cycle stopped by a flag: takes its vouch back, and its check forgets that it vouched | `main.rs:2274`, `2355-2363` |
| 4 | work | writes its journal, its mark, what it keeps, and the state `x'`. `mine` is `x'` | `world.rs:1546-1567`, `main.rs:2662-2664` |
| 5 | work | next cycle: reads the gate (the word (x, 1), and `A`'s vouch taken back). Not yet its own state | `main.rs:2581` |
| 6 | `T0` | now writes the word (x, 2) | `main.rs:2406-2411` |
| 7 | `T0` | a cycle K2: its look finds `x'` right, one step on from the state it vouches for; it takes number 3; vouches (x', 3). Not yet its word | `check.rs:276`, `352`; `main.rs:2347-2354` |
| 8 | `A` | its look finds `x'` wrong, because it holds `x` and no longer vouches for it; it puts `x` back | `check.rs:276`, `353`, `454-477` |
| 9 | work | reads its own state: `x`, which is not `mine`. Everything it read in step 5 counts as used. `mine` is `x` | `main.rs:2593-2606` |
| 10 | `A` | no longer stopped: its look finds `x` right; it takes number 3; vouches (x, 3). The other members likewise | `main.rs:2347-2354` |
| 11 | work | next cycle: reads the word of `T0`: (x, 2), newer than what it used | `main.rs:2581` |
| 12 | `T0` | K2 goes on: it does not agree, and takes its word back. Cycle K3: its look finds `x` wrong, because it holds `x'`; it takes its vouch for `x'` back | `main.rs:2413-2417`, `2355-2363` |
| 13 | work | reads the members' vouches (x, 3), then its own state `x`, which is `mine`: the gate is open. It reads its state again and begins a step from `x` | `main.rs:2615-2620`; `world.rs:1370-1387`, `1547` |

At step 13 `T0`'s last vouch was for `x'`, and it has taken that back. The word the gate
opened on was agreed in step 2, before the step of 4, and written in step 6, after the work's
gate read of step 5 and before the put-back of step 8: so the second mending does not count it
as used. The first mending is met, because the look of K1 did find `x` right.

What the run needs of the program beyond the model check's model. None of it was tried, and
each is a matter of the pace of one process or of a test of a time:

- **The flag that stops `A` in step 3 must not stop `T0` in K2.** Once `A` has published it
  (`main.rs:2423-2426`, the next write after the take-back at `2356`), `T0` reads it in K2 at
  `2204`, after K2's look, and would be stopped. So either `A` pauses between `2356` and
  `2424` from step 3 until after that read (a fifth pause), or `A` has one more cycle before
  step 4 in which the flag has lapsed, it writes its flag file empty, and it does not vouch
  again, with no other member passing the flag on meanwhile.
- **The wrong looks raise flags of their own.** `A`'s look of step 8 raises a flag for its
  ring, which stops `A` in that cycle and is published before the put-back; `T0`'s look of K3
  does the same. For step 10, `A`'s flag has to lapse and the other members must not hold it
  when they vouch. For step 13, the work has to read the members' vouches before they take
  them back on `T0`'s flag.
- **`A` must not look between the writes of step 4**: with no vouch of its own it would find
  the marked file wrong (`check.rs:265-272`) and put `x` back in the middle of the step.
- **The other two members do not look between steps 4 and 8.**
- **`T0`'s repair in K3** follows the put-back of step 8 if `A`'s note of it is fresh
  (`check.rs:250-254`, `450`); otherwise it writes `x'` back, and the work's second read of
  step 13 has to come before that.
- **The work's pause between `still()` and its mark.** With the table's order the work pauses
  between `still()` (`world.rs:1462`) and its mark (`1547`) through rows 2 and 3, as the
  verifier noted; row 2 can instead come before the gate reads of row 1, and row 3 during the
  step.
- **Row 13 needs the same thing to do again.** The put-back restores the count
  (`check.rs:477`) and an arrival is kept until the state after it is vouched for
  (`world.rs:1374-1378`).
- **Four pauses**, each of one process between two of its file operations: `T0` between
  agreeing and writing (2 to 6), `T0` between its vouch and its word (7 to 12), the work
  between its gate reads and the read of its own state (5 to 9), and the work between two of
  its gate reads (11 to 13).
- **Nothing of what is new in `code-final-c` stands in its way** in a run with no other fault:
  the look through the tower's folder and the list of processes finds nothing to take away
  or end, and the journal of row 4 is one more write before the mark.

## 13. Where `code-final-c` differs from `code-earlier`, and what it does to the statements

`code-earlier\` is the copy the second part of the proof was last read against. `check.rs`,
`corporate.rs` and `model.rs` are the same text. `work_loop` and the observer's cycle, but for
what is listed here, are the same text at moved lines. Each change that touches a file or a
rule of sections 3 to 7:

| Change in `code-final-c` | Rule | What it does to the statements |
| --- | --- | --- |
| `restart` ends every process of the name but one of a later life (`mine_to_end`, `main.rs:1686-1691`, `1819-1842`), looks again before it starts (`1846-1848`), takes the life from the sign of life only if the process is in the kernel's list (`1786-1798`), and takes away old claims (`1805-1811`). A process ends at its start unless the tower started it and its life has a claim (`3954-3976`). The members of `T` end processes that are not the running life of their name (`2037-2054`) | 6.2 | Two lives at once are left only as 6.2 says: a late start that reads and ends, and at most one file operation of an ended life. G1, G2, G3, G5 and the extras: the final source is in the setting with `overlap` for observers, for which they are proved. For a work, the model's one life at a time is what the final source does, by reading, but for a process started from outside (end of 6.2): G3 holds of it but for that. G4 and the clock: proved without `overlap`; they hold of the final source for the runs in which every write of an ended life lands before the next life of its name begins, and no process is started from outside. `one_late_write` shows in the model that one later write breaks both |
| `T` is never started again: `restart` returns for it, no life is read for it (`1744-1746`), and a process started as the observer `T` is refused (`3977-3978`) | 6.2 | None. The model's rule holds as before |
| `Files::write`: a write that fails is tried again after the reserve of space is given up and what is not the tower's is taken away; a process that still cannot write ends, but `T` goes on (`1439-1469`, `1462-1466`) | 1; 3.1, 3.3, 3.4 | For every process but `T`, as before (section 10, item 13a). For `T` at two levels or more, the only file of the model it writes is its wave file; its file then shows an older, lower number than `T` holds, and every reader sees what it sees in a run of the model in which `T` takes the counts later, one after another: none of the statements changes. At one level `T` is the head and also vouches and gives a word; a run in which one of those writes fails is, as far as every other process sees, a run of the model with `T` doing wrong, so for it `G2_one` covers `T`'s members and no statement covers `T` |
| `Files::read` reads a file only if it is a plain file of text no larger than its kind allows (`1431-1433`, `1120-1165`) | 1 | None: an observer that does right never writes such a file; one that does wrong may write anything (6.4) |
| The observer's wiring falls back on its name (`1974-1981`); a member's numbers ahead are taken only from the files that member writes (`2096-2104`); a heard flag's scope is tested first and a flag's detections of conduct are counted together (`2200-2249`); the folder and process look of the members of `T` (`1987-2056`, `2447-2463`) | 4.4, 4.5, 4.9 | None: these reach the model only through `stopped`, `above` and restarts, which are free in it |
| The world's step writes its journal `work/W.next` before its mark (`world.rs:1546`); a new life of the world's work does a begun step's writes again from it (`redo`, `world.rs:1209-1277`, `1325`) | 5.2, 5.8, 6.3 | None: the journal is no file of the model, and what a new life writes is a write of 6.3 |
| A pass of the world's work that carries out a command for the backdoor takes no step after it (`world.rs:1413-1419`) | 5.8, 6.3 | None: the model lets a work stop there |
| `world_seen` (`main.rs:1284-1293`) and `world_vouches` (`1258-1265`) share `vouched_number` (`1268-1275`); the agent's work calls `world_seen` to begin a turn (`agent.rs:1470`), a reorientation (`490`) and the telling of a halt (`1339`) | 3.3, 3.4 (a reader) | None of the earlier statements changes. `read_recorded`, `record_grows` and `reader_bound` cover `world_seen` as they cover `world_vouches`, with the step from reads at different moments in words; `reader_reads` now states that step |
| `strays` keeps a claim of a life that has exactly two names, the claim and its own file beside it (the same file by the kernel's numbers), or that has one name when it is asked again; `code-final` took it away as a file somebody had given a second name, with "folder changed" (`main.rs:710-716`, `741`, `755`, `763-785`; the only change from `code-final` to `code-final-b`) | 6.2; 4.9 | None. The folder look and the claims are not in the model, and "folder changed" reaches it only through `stopped`. The claim kept is one the tower made for a life it did not start; it ends the running life of its name at that life's next check and is passed by the next restart (6.2). It lets no two lives run at once. With a process started from outside under that claim, one act is enough where two were needed once the look had taken the claim away (end of 6.2); that case is outside the model as before |
| The world's mark carries, as its last line, the line the work file had before the mark; a new life of the world's work that finds the mark with the files as they were writes that line back with the mark taken away, where `code-final-b` wrote a line of its own (`world.rs:1306-1307`, `1312-1315`, `1553-1555`; the only change from `code-final-b` to `code-final-c`) | 3.5, 5.2, 6.3 | None. The model's work file is a state and a mark; the further lines are not in it. A new life's write of the work file is a write of 6.3, of any value, before and after. The observers' finding of a changed line is inside the look, which the model takes as given. The change removes a halt and a put-back that followed every such new life; it adds no write and no step |
| The world's `load` and `store` mark a world that is no state, read no more than the world can hold, and take away what is not the world's in parts (`world.rs:299-497`) | 3.6, the inside of the look | None: the model takes what the work keeps as a number written whole by a step, and lets the environment change it at any step |
