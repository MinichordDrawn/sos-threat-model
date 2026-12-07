# sos-parts

What the first scope holds, and where every stored thing lives. The simulator, and later
the kernel, are built on it. It decides nothing about a period: the looks, the gate, the
vote and the repair are in `rules`.

`kernel_part` is the scope's one part, the kernel's part (`edge.md`, "Taking it"). It is
72 bytes: the counter, little-endian, and its complement; how many bytes were ever typed; the
last thirty-two bytes typed, oldest first, with zeros before any is typed; whether the end
was chosen, a word of 0 or 1; and what is shown, a word: the menu with the choice its mark
is on, or a program (`programs.md`, "The menu"; `records/briefs/138`). Bytes are a value
only where the counter's complement holds and every field is one the type can hold, a zero
before each byte not yet typed among them, and what is shown names a choice or a program
there is, so the pattern, all zero and all `0xFF` are not values and reading back is total.
Its fields are private, and only its start, its next value and its decoding make one. It is
counter 0, nothing typed, no end and the menu shown, its mark on the first choice, at boot.
`KernelPart::next` is what a round's value is, one function of the value before and a
period's input: one added to the counter, the count grown, the bytes shifted in, and the
keys taken by what is shown, by `menu`'s one function: `w` and `s` move the mark, a
choosing key or the end key chooses, and the end is set where `exit` is chosen; the step
calls it, and so does the simulator's working out of `S(r)`. `menu` holds what is shown, its
table of keys and the rule for it. The choices are the programs of the machine's table and
then `exit`. Its rule, `allowed`, lets a value follow another where its counter is greater,
its count not less and greater by sixteen at most, its last bytes the ones before shifted by
that many, and what is shown and the end as `menu::may_follow` says: from the menu anything,
from a program only that program or the menu marked on it with the end as it was, and an
end set stays set. It does not know what was typed, which is looser than its step on
purpose. Its step takes its period's
input by `take` and writes the next value, and writes nothing when its slot is not a value,
when no two copies of its stage's period agree, or when there is no next value, so its
stage is left as the pattern. `counter` is the counter, the number in the part's first word.

`take` is the taking, one total function of a stage's period and the bytes of the three
copies: the input of the first pair, in the order (0, 1), (0, 2), (1, 2), of which both are
copies, both are of that period and each equals the other, byte for byte; or nothing.
`ToTake` is what the step of the kernel's part is handed beside its slots: its stage's
period and the three copies' bytes.

`input` is an input copy (`edge.md`, "Input"): a count, sixteen bytes and last the period
it was written in, 32 bytes, each field on a word, the count a whole word, so a copy's one
write stores its period last, in a store of its own. `InputCopy` holds only a copy that is
one: its count is a `Count`, which has no value above sixteen, and `InputCopy::new` writes
zeros past the count itself, so the drain's zeros past what it was answered are written
once, there. `InputCopy::decode` is total and gives a copy or nothing: a count above
sixteen, or a byte past the count that is not zero, is no copy. `CopyId` names the three,
in the order the drain writes them; the third, `CopyId::LAST`, is the one it reads first.
`DEVICE` is the device's hart, H0, said once: its kernel alone writes the copies, and
`period`'s `IN` and `OUT` are it. Boot fills each copy with count zero, zeros and period 0,
`InputCopy::BOOT`, all zero bytes. `Input` is what a copy holds but its period, a period's
input: a count and its bytes, zeros past the count. `END_KEY`, the byte 04, is the end key,
said once.

`tables` holds the part table and the step table, as plain `static` data in the same order:
row `i` of each is part `i` and the step that makes it. The tables do not build with no
part. A step row names the hart that does each side's doing, side A's on H0 and side B's on
H2, and its part; its step's id is the part's, from `types`, and is not stored. A `Row` is
a row of both tables, found by its part's id, and a `Doing` is a row's step on one side.
A step row's `Run` says what its step is handed: its side's slots alone, or, for the step
of the kernel's part, `KERNEL_PART`, and no other, its stage's period and the three copies
as well; the tables do not build where another row's step takes the input or the kernel's
part's does not.
Which hart carries an observer is `Seat::hart` in `types`, and the count of an owner's
fixed things is `CODE_AND_PAGE_TABLE` there: neither is said again here.

`fixed` names every piece of code and every page table of the scope, gives each its
`FixedId` in a fixed order, and says whose it is, which hart writes it in repair, and which
observer it is its own for. `fixed::handed` gives what a member's first look is handed:
the views of every fixed thing in id order, each marked as the member's own or not, in an
array of the scope's count of fixed things. The simulator and the kernel mark nothing
themselves.

`real` says which fixed things are real on the machine (`spaces.md`, "Code and page tables
become real"; `harts.md`, step 8): all twenty, each observer's and each step's code and
page table, and each hart's kernel's own, its 128 code pages where the link lays it and its
page table as boot builds it. They are `Real`, each its domain's whole run of code or
page-table pages, a kernel's code to its bound. Whether an owner's code and page table are
real is decided in one place, `real::is_real`, which every domain's leave and `pages`'
views ask, and it says yes of every owner; a `Real` is made only by that module, of any
fixed thing, and a test holds the two together. No type names a stand-in on the machine;
the simulator keeps its few bytes for each fixed thing, in its packed map. Where each real thing's run begins in a member's run of references is
worked out when compiled, so finding it is one read of a constant. `one_page` names every
other name, `OnePage`: one that lies inside one page on the machine, as long there as in the
map, and never a real thing's nor a reference of one. Boot fills those on the machine, and
`period`'s `at_boot` takes one there, so it cannot be handed a real thing.

`layout` says how long a name is, once for each of the two layouts of the names: `Packed`,
the simulator's map, in which every name is its few bytes; and `Paged`, the machine's
pages, in which a real thing and each member's reference of it is its whole run, and every
other name as in the map. Whoever reads or writes names by their length, `period`'s store
among them, takes it from a layout and from nowhere else.

`map` gives every stored thing of `protocol.md`'s table, and every stage, a typed name, one
place in one flat run of bytes and, in each phase, one writer. `Name::writer` takes the
phase: a piece of code or a page table is written by nobody outside the repair phase and by
its repair writer in it, and every other name has one writer in every phase. A stage is two
names: its period, the period it was last filled in, then its bytes. Its bytes have a second
writer, the doing's step, `Writer::Step`, and a stage is written in the work phase only:
`Name::written_by` is the whole answer to who may write a name in a phase. `Name::at`
goes back from a byte of the map to the name whose place holds it, by working out its run
and its place in the run, not by a search. Places are worked out from the counts and
lengths in `types` and from the tables, so a part added to the tables moves every place by
itself; the runs whose length depends on the parts' sizes are summed by one `const fn`,
used when compiled and at run time alike. The map has no pages: it is the simulator's
packed run, 2682 bytes and 159 names, every piece of code, page table and reference eight
bytes, and the pages of stage 3 are below. The three input copies are its last names,
`Name::Input`, written by `DEVICE`'s kernel and only in the phase of the in slice, the
first look's (`types` has no phase of its own for it), as `Name::written_by` says.

The rest is the data of stage 3, `spaces.md`, from which page tables will be built: plain
data, fixed when compiled and tested on the host. Boot builds every domain's page table
from it, all fifteen.
`domain` names where a piece runs: each hart's own kernel, `Domain::HartKernel(hart)`, a
variant that holds its hart so that one hart's is never taken for another's, each
observer, each doing's step, and each of the machine's program's five pieces,
`Domain::Program(piece)` (`records/briefs/133`): fifteen with one part and one program
(`Domain::all`), each with a page table boot builds. `Domain::users` are the kernel's
scope's six, `Domain::programs` the program's five, and `Domain::entered` both. The four kernels are built and laid in their code pages, and every hart
begins in its own, the booting one too, and runs its own hart's entries there. Every
kernel piece is of its own hart's kernel, and a hart's kernel writes from its own
(`Domain::of`, `Domain::writer`). `Domain::entered_by` names the one hart that enters a
user domain, and that user domain's first table points, for the kernel's region, at that
hart's kernel's lower tables: so a trap from its piece comes to that kernel, at the
addresses every kernel is linked to. Boot is no domain. `page` names every page of the
table and lists them in one order, each with its number in it: boot's code first, the page
below boot's stack and its stack, each named as boot's (`Holds::Boot`), in no domain; then
each hart's kernel's page table of nineteen, in the order of the harts
(`records/briefs/83`, decided 1); then a page for each round number, each observer's
answers for one hart, each hart's vote for one hart, each instance of each part, each
stage's period and each stage's bytes, each input copy (`Stored::Input`), then each
member's reference of each real thing, a run as long as the thing (`Holds::Reference`),
798 pages for each member, and then each user domain's stack: 2743 pages. After them come
the harts' blocks, in the order of the harts: each hart's kernel's 128 pages of code, then
the code and page table of each user domain that hart enters, 16 and 19, then those of each
of the program's pieces it enters, then the page below its kernel's stack
(`Holds::HartGuard`) and a stack of 32, which runs where the lowest 32 of boot's 48 lie:
1029 in all. Then the program's (`ProgramStored`, `Holds::Program`): a page for each of its
round numbers, each answer of its ring for one hart, each OS member's answer about it for
one hart, each vote for it, its stage's period, head and body, then each OS member's
reference of each of its ten fixed things (`Holds::ProgramReference`), 175 pages for each
member; then its value's one page; then each of its pieces' stacks: 4389 pages. Boot's
stack has a number of its own, `BOOT_STACK_PAGES`, longer than a kernel's, which the build
holds no shorter than a kernel's (`records/briefs/95`).
`domain` works out, once when compiled, how many user domains each hart enters and each
user domain's place among them, and `program::Piece` the same of the program's pieces. The
pages of code, page tables and stacks are chosen bounds, written once there.

`block` lays the order out in memory (`harts.md`, "A stray write, on four harts";
`records/briefs/73`, `80` and `83`). A block is the pages whose numbers agree above bit
13, 64 MiB, and `Block` is one of nineteen, `block::BLOCKS`, worked out from the lists of
domains and programs and written nowhere else: block 0 holds boot's pages, its code, the
page below its stack and its stack, with the firmware's places, and then each hart's
kernel's page table, none of which anything writes once boot is over; block 1 every stored
thing and reference; blocks 2 to 7 one user domain's stack each, in their order; blocks 8
to 11 one hart's each, its kernel's code, page below its stack and stack, and the code and
page table of each user domain and each of the program's pieces that hart enters, which
its kernel may write in repair, and nothing else; and the program's seven after the twelve,
none of which moves (`records/briefs/133`, decided 3): block 12 its stored things and the
OS members' references of its code and page tables, block 13 its value alone, and blocks 14
to 18 one of its pieces' stacks each. The three last lie past the kernel's region in the
machine's memory, which only their own domains' tables map, in their own regions. So every
page a kernel may write lies in block 1, its own hart's block or the program's block 12, and
the step's hart's in the value's block 13 too, and none in block 0: one changed byte of a
kernel's entry for its stack never lays it on its own page table.
Inside its block one changed byte of its kernel's entry for a page it writes can still name
another page of the block, its own kernel's code or a user domain's code or table: one hart
doing wrong alone, which no layout of one block closes, since a kernel's code is longer
than a block has columns (`block`'s comment says so). `Block::ALL` names each once, at its
number. `page` gives each run its block in one table, and every block's pages are one run
of numbers; `Block::start_past_boot` is where a block's pages that are not boot's begin,
which is where `pages`' stretch of it begins. The order begins 512 pages
into a block, where the kernel's start is in block 0, at the same place in every block, and
a page lies at its number past that, in its run's block; the build holds the order to the
15,872 places a block has there. So two pages in two blocks differ in two of the groups of
bits one byte of an entry holds, and no page has one of the firmware's first 512 places in
any block. `Block::start` and `Block::length` are how far a block's first page and the end
of its last lie from where the order begins in it, each worked out once when compiled, and
`page::PAGES_END` how far the last page lies from the kernel's start, which is the last
page of the order, the stack of the program's member 2, in block 18.
`page_table::distance` says whether two
pages of the machine are one byte apart or two, from where an entry holds a page's number,
and the test of the layout, `stray`, holds fifteen kinds of pair two apart: the four of
`harts.md`, the four harts' kernels' stacks with boot's from every page a user domain may
write, a user domain's stack from every page another domain may write, every page a user
domain may write from all code and every page table, and from the firmware's pages; and
five of a kernel's own entries and of block 0 (`records/briefs/80`, decided 3, and `83`,
decided 4): every page of one hart's block from every page of another's, every page of a
hart's block from every page any domain may write that is not of that block, every page of
block 0, boot's and the kernels' page tables, from every page any domain may write, and
every page of a hart's block from every page of block 0 and from every page of the
firmware's; and every page of block 1 that a hart's kernel may write from every page of the
firmware's (`records/briefs/95`); and three of the program's (`records/briefs/133`,
decided 7): every page of a program's piece's stack from every page any other domain may
write, every page of the program's block of stored things and of its value's from every
page of block 0, block 1 and every hart's block and from the firmware's, and the value's
page from every page any user domain may write; and two more (`records/briefs/141`,
decided 11): the value's page from every page of the program's block of stored things, and
a domain's stack from every other page that same domain may write. For a hart's kernel the
second leaves out the pages of its own hart's block, the code and page tables of the
domains its hart enters, which no layout of one block can hold two apart from its stack;
those, 12,320, are counted apart and not held. That is 13,941,574 pairs, counted by hand
apart from the layout. With them it counts every page each hart's kernel's table maps, to
read and to run as well as to write, 11,293, and holds that each lies in block 0, block 1,
that hart's own block or the program's block 12, and, for H2 and H0, which reads it for
its send, its value's; a kernel maps the OS members' references of the program's pieces
its own hart enters, and no others; every page
a program's piece may write, 57, and holds that each lies in block 12 or on its own stack;
and every writer of the value's page, and holds it is H2's kernel alone. It also holds that
no domain may write any page of block 0, that every page a hart's kernel may write lies in
those same blocks, that every page of a hart's block anything may write is written by that
hart's kernel alone, and that no hart's kernel's code page is one of the 128 of boot's.
Each of the program's kinds and rules was seen to fail on a layout made wrong for it. `paged` gives each name of the map its page and its place in
the page, each on a word, both slots of an instance at the same places in all five; a real
thing's name and each member's reference of it lie on their whole run, from its first page.
The map itself is unchanged. `leave` is the table of "What each domain can touch": a domain's
leave on each page, none, read, or read and write, and apart from it the pages a domain has
as its own, its code to run and its stack to write. It holds the four rows of `harts.md`,
"What each kernel can touch", too: a hart's kernel reads its own copies of every answer and
vote, every round number, every instance and every reference, and writes its own round
number, its own votes, and the side's instance, the stage's bytes and period, and the code
and page table of the user domains its hart enters; and the device's hart's, H0's, the
three input copies, which no other kernel's table maps to write (`records/briefs/104`,
decided 2); nothing of another kernel nor of boot, and nothing of its own code or page table
in the table's region. And of the program's (`records/briefs/133`, decided 4, said once in
`leave`): each hart's kernel reads its own copies of the answers and votes about it, its
round numbers and every OS member's reference of its things, and writes its own round
number for it, its own votes, and the code and page table of each of its pieces it enters;
H2's, the step's hart's, also reads the three input copies and writes its stage and,
alone of every domain, its value; an OS member reads each of the program's pieces' code and
page table, every member's references of them and its own hart's round number for the
program, and writes its answers about the program and its own references of it; an
observer of the program's ring writes its own answers and reads the four round numbers and
the value's page; the program's step reads the value's page, its stage's head and H2's
round number for the program, and writes its stage's body; and no program's table maps
anything of the kernel's scope. The step of the kernel's part, on each side, and no other domain, reads
its own stage's period and the three input copies, and writes neither
(`records/briefs/105`, decided 7): whether a step is it is its step row's, `takes`. Tests
of `page_table` walk every table and fail where another maps a copy's page or a stage's
period's, or where this one maps one to write. The four rows' writes
together are every thing `protocol.md` and `edge.md` name a hart the one writer of, page
for page. A
member reads every real thing, the code and page table of each of the four harts' kernels
among them, and nothing else of any kernel. Each kernel piece is of its own hart's kernel, and the tests of
`period` and of the simulator hold what every kernel piece reads and writes to its own
hart's row. `address` holds the three regions, the
table's address of every page but a stack, the one address a user domain's code and stack
have in its own region, a hart's kernel's code and stack's address in the kernel's region
(`Page::kernel_address`: boot's page of the same kind and number, said through boot's
pages, which no table maps), and how far each page lies from the start of boot's code,
its block and its number. A page's address in the table's region is the region's start and
that same number, so the table's region is no longer one span: each block lies a block
above the one before there too, and the build holds every block but one of stacks alone
inside it. It also holds `KERNEL_AT`, where boot's build puts its image, every
kernel is linked to run from, and so where the order begins in every block, the one number a page's place in memory is worked
out from; the build fails if the pages of the table from it leave the kernel's region. `page` holds `PAGE_SHIFT`,
how far down an address its page number lies.

`page_table` builds page tables from that data, in three modules of one idea each.
`mappings` is the one function that joins the data: for a domain and a page, every place
the domain's table maps the page, in which region, at what address, to read, to write or to
run, and for which mode. A kernel's code and stack are in the kernel's region, for
supervisor mode, in lower tables of its own, at boot's addresses, and every user domain's
first table points at its entering hart's kernel's; no table maps a page of boot's; a page
of the table's region is mapped where the domain's own
row gives it leave, never to run, and no table holds another domain's row, the kernel's
among them, since every owner's piece runs in user mode; a user domain's own code and stack
are in its own region. A second module alone knows where each bit of an entry lies, and makes every
pointer and every leaf; where the kernel's code begins is held, before any entry is made,
to give every page a number an entry holds; it also says how far apart two pages are by
one changed byte of an entry. A third says which page of a domain's table holds which
table: a domain's table gets one last-level table for each entry of a region's middle
table that a page it maps lies under, and no other, kept as one bit for each entry. `PageTable` gives every entry of every page of a domain's page table as
words, from those three and nothing else: Sv39, last-level leaves only, accessed and dirty
set, none global, every other entry zero. A table that does not fit its pages is refused.

Its tests write down for themselves what the machine fixes: where each bit of an entry
lies, how long a page and an entry are, how an address splits into indices, and which entry
of a first table covers the machine's memory. With those they walk the words as the machine
would, from every domain's first table through every pointer, and hold every entry that is
not zero to the tables of `spaces.md`, said again in the tests. A last-level table of the
table's region is worked out over the pages under its own entry of the middle table alone,
a run of page numbers in one block. The bound on a table's pages is one number for every
domain, and each page of it is a page of every domain's table and three of block 1, one in
each member's references, so it moves the layout it is counted on. It is the least bound
at which every table fits the layout it gives (`records/briefs/80`, decided 6, measured
again by `records/briefs/83`, decided 7, and `records/briefs/133`): nineteen. There a
member's table, the fullest, needs nineteen: it reads the real things in one 2 MiB of block
0, the four kernels' page tables, six of block 1, one of H0's and of H2's block and two of
H1's and of H3's, and two of the program's block 12. Each hart's kernel's table uses 13,
H2's 14, the coordinator's and each step's 5, and each of the program's pieces' 6. At a
bound of eighteen, seventeen or sixteen the layout moves and a member's table needs
nineteen. Boot builds the fifteen tables, the four harts' kernels', the six user domains'
and the program's five, and no other.

`routine` holds where the three places of the routine a hart begins at lie in every
kernel's image, each a distance from the image's start, written once (`harts.md`, "The
harts", how a hart begins): its start, `START`, 0, which boot adds to where a kernel's code
lies to start a hart in it; the stop just after its write of the table's word, `STOP`,
0x80; and the place it goes on at, `ON`, 0xc0, where the fault after that write comes and
where boot's image holds a stop. Each hart's kernel's own link holds all three, and boot's
link the stop at the third. The build fails on places outside a
kernel's code pages, out of order, or not on a multiple of four. One more distance,
`NUMBER`, 0xb0, is no place of the routine's acts: every kernel's image holds there a word,
the number of the machine's hart its routine compares, which its own link holds there and
boot reads in its pages and compares with the data. Just after it, at `COMPLEMENT`, 0xb8,
lies that number's complement, which boot holds to the word, so no run of one byte passes
for either. The build fails on a word or a complement not wholly between the stop after
the write and the place it goes on at, or not on a multiple of a word.

`page`'s `Page::of_kernel` and `Page::of_boot` and `address`'s `Page::kernel_address` are
`const fn`s for a hart's kernel's own pages, its code, page table and stack, and for
boot's: the one place such a page is placed, which `Page::of` uses too. So each hart's
kernel works out where its own pages lie, and every number its routine uses, as it is
compiled, from which hart it is.

`screen` is the screen as data, each thing said once (`edge.md`, "Output"): 80 columns and
24 rows; the terminal's code that places a row, the escape byte, `[`, the row's number at
two digits, `;`, the first column `01` and `H`; the codes that hide and show the cursor,
`HIDE`, `ESC[?25l`, and `SHOW`, `ESC[?25h`, neither naming a row; the code that clears the
screen, goes to its first cell and hides the cursor, `CLEAR`, `ESC[2J ESC[H ESC[?25l`,
which names no row; and the leaving, `LEAVING`, the code of the last row's first column,
then `SHOW`, then a carriage return and a newline, `NEXT_LINE`, which a send that asks the
end sends last (`records/briefs/115`, `122`). Each length is worked out from its parts,
`CLEAR_LEN` and `LEAVING_LEN`, and each code is laid out from them by name, so a part of
another length does not build. A run that does not end by the end key leaves the cursor
hidden, which is the terminal's. `screen::row` makes a row a
value before it is bytes: a `Place` is one of the screen's rows, each made with its code
when compiled and no other; a `Cell` holds a printing byte, and a byte that does not print
is shown as a dot; a `Row` is a place and a cell for every column. `Row::bytes` is the one
total function of its bytes, the place's code and then the cells, 88 of them every time and
no newline; `Row::read` is the way back, for the tool beside the machine, and takes
exactly a row's bytes, a place the screen has and cells that print. `screen::value` is
what the value's rows show of the kernel's part, as a table of fields said once, each a
row, a column, a width and what it shows (`records/briefs/121`): the first row the counter
at twenty digits; the second how many bytes were ever typed, at twenty digits, the last
thirty-two typed, oldest first, a byte that does not print and each zero before any was
typed a dot, and whether the end was chosen, `yes` or `no`; what is shown is not sent
(`records/briefs/138`, decided 9). Its cells are a total function
of the part's value, and the build fails on a field past the screen's width or two fields
that share a cell. `screen::shown` says where the send's rows lie: the status's, `rules`'
cells of it, from the first row down, and the value's two rows the ones below them; how
many of the value's rows a send sends, `ROWS_A_SEND`, two; and `scan`, `rules`' scan of a
period applied to those counts, which rows of the value a send sends and in what order.
The build fails on a status wider than the screen, on a status and value taller than it,
and on a send that would send none of the value's rows or more than it has.
`screen::lower` is the lower screen, the screen's rows below the status's and the value's
(`records/briefs/141`, decided 1, 3 and 5): `LOWER_ROWS`, eighteen, worked out from the
screen's rows and not written as a number, and their places; `Changed`, the rows that
changed, a type of its own over the eighteen, empty at boot, read by a total function for
which a bit past the eighteenth names no row; `CHANGED_A_SEND`, four, and `GROUP`, three,
the eighteen a whole number of groups when compiled; `group`, a period's group of the scan
by `rules`' one function; and `LowerSend`, the rows a send sends below the kernel's, those
it is handed, the lowest first and four at most, and then the period's group, a row of both
once. `menu::drawn` draws the menu on the lower screen from the kernel's value: `SOS OS`,
a blank row, then `> ` and each program's name in the table's order and `exit`, the choice
the mark is on followed by ` <`, and spaces below (`records/briefs/150`, decided 6).

`program` holds a program's things (`programs.md`; `records/briefs/130` and `133`), built
for the host and the machine alike: the machine's system is the one with bonk, `MACHINE`,
and its row `MACHINE_PROGRAM` (`records/briefs/141`, decided 8). `paged` gives each name of a program its page and
its place in the page on the machine, by the rules the kernel's scope's names lie by, and a
piece's code and page table and each OS member's reference of one their whole run. `map` gives
each stored thing of a program a name, a place in the program's own run of bytes, which the
simulator lays beside the kernel's for a system that has one, and its writers in each
phase: the value's two slots by the kernel of the step's hart in the work, a round number
and a vote by its hart, an answer of the program's ring by its observer and the OS members'
answers and references by that member, a piece's code and page table by nobody but the
hart that enters it in repair, and the stage, its period, its head and its body, as a
doing's is. `fixed` names its five pieces, the hart that enters each, `STEP_HART`, H2, for
its step, and their ten fixed things. `keys` writes and reads the stage's head, the period's
keys, by the one function an input copy is read by. `counter` is a counter of steps and
keys, which draws its two numbers in the first lower row, the simulator's program. `value`
is a program's value: its state, then its eighteen rows of eighty bytes, each a `Cell`, so
every byte of them prints; a slot is those bytes, then the rows that changed, then the
label (`records/briefs/141`, decided 2 and 3). `system` says a system with a program and
one without, each once, as data: `ALONE`, the kernel's scope alone, which the simulator's
runs without a program and the fault run are of; `WITH_A_COUNTER`, the simulator's for the
runs that have it; and `WITH_BONK`, the machine's, `MACHINE`, which the tool beside the
machine runs; a `ProgramRow` holds a program's name as the menu draws it, its state's
length, its step and its value at boot; `MACHINE_PROGRAM_AT` is the machine's one program's place in
its table, the menu's first choice; and `is_shown` is the one reading of a side's slot of the
kernel's value for whether that program is shown, its field of what is shown, read from
nowhere else (`records/briefs/138`, decided 4).

`program::bonk` is bonk, the game for two at one keyboard (`programs.md`, "bonk";
`records/briefs/139`), as code that reads no clock, no memory and no machine; the machine's
program, whose step `bonk::program` makes of it (`records/briefs/141`, decided 8). Its
state, `Bonk`, is eight bytes, `STATE_LEN`: the two paddles' top rows, the
ball's column and row, its two ways and the two scores, each a type of `court` that holds
only what the court has. `Bonk::read` is total: each byte is brought inside by its field's
remainder, a way by its lowest bit, so every run of bytes, the pattern among them, is a
state a game goes on from. `Bonk::next` is its step: the period's keys in their order, `w`
and `s` the left paddle, `o` and `l` the right, `n` a new game, then the ball one cell each
way, turning at the top and bottom rows and at a paddle, a point and a serve from the
middle past one, and still once a score is nine. At a paddle the row the ball meets it in
chooses its way up or down: above the paddle's middle row up, below it down, in it the way
it had (`records/briefs/150`, decided 3). `Bonk::rows` draws the lower screen,
`screen::lower`'s `LOWER_ROWS`, eighteen rows of eighty `Cell`s: the score's line, the
sixteen rows of the court, seventy-six columns between two walls in the middle of the
eighty, and the keys' line. The build holds the court's rows and the two lines to the lower
screen's rows, and holds a crossing of the court to no whole number of the rows the ball
goes from wall to wall, so that a paddle's meetings with the ball walk the court.

The crate is `no_std`, uses no `unsafe` and depends on `types` and `rules` only.
