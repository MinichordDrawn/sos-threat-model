# sos-pages

The stored things as the pages of `parts`, and `period`'s store over them, written once for
the kernel and the user programs. `spaces.md`, "Pages", "Addresses" and "A write that is
cut part-way"; "Code and page tables become real": a user piece reaches its stored things
by the kernel's own code for it, the place of a name in its page, the store over the pages
and the one write routine, in a crate both use; `harts.md`, "No reference into the pages".

`place` says where things lie. A `Place` is some bytes of the pages: a name's, from
`parts`, the whole of a page of a page table, or the whole of a hart's kernel's
instructions, the first 112 of its 128 code pages, on which no name lies but that kernel's
code, a real thing (`harts.md`, "How it is built, in order", steps 5 and 8).
A name's place is inside one page, but a real thing's and a member's reference of one, which
is the thing's whole run of pages (`spaces.md`, "Code and page tables become real"). Every place lies inside the pages of the
order, so where it lies, its span, is a number with no case past the numbers, and two
places meet exactly where they share a byte. Nothing else has one, so no place
is the page below the kernel's stack or a stack. A place is a small thing or a large one
(`Place::thing`): a real thing, a reference of one, a page of a page table and a hart's
kernel's code are large, every other name small. A `View` says at which addresses the pages are reached: `Machine`,
the machine's own, which boot uses with translation off throughout, and `Table`, each
page's one address in the table's region, which is the same in every domain, so every
hart's kernel and every user program reach a place at the same address, each through its
own page table. The pages lie in blocks (`harts.md`, "A stray write, on four harts";
`records/briefs/73`, `80`, `83` and `133`), so a view's places are in eight stretches of
memory, one for each block that holds places: `Stretch::TABLES`, block 0's pages past boot's,
the four harts' kernels' page tables; `Stretch::STORED`, block 1's pages; one for each hart's
block, its kernel's code, the page below its stack and its stack, and the code and page
table of each user domain and each of the machine's program's pieces that hart enters; and
two for the program, block 12, its stored things and its references, and block 13, its
value alone. `Place::of_program` is where a name of the program lies, as `Place::of` is a
name of the kernel's scope. A `Stretch` is made only from a block that holds
places, and runs from its block's first page that is not boot's to the end of its last:
every block's pages are one run of numbers, and boot's are block 0's first, so nothing lies
between a stretch's pages and no stretch spans a page of boot's. `Each` keeps one value for
each stretch, by the stretch, which the stretches of a view and the tests' memories hold. A
place lies in its page's block's stretch, at its span from `View::first` of that stretch,
in each view: its page's number in pages past its stretch's first, and its offset. A place
is held to a page of the order by its type, and not by a length alone: it is made only from
a name, a page of a page table or a hart's kernel's instructions, all of pages of the
order, and its stretch and its span are its page's. No place lies on boot's pages, which
are in no domain and lie in block 0 before its stretch begins. A view gives every place an
address to read but, through the table's region, a kernel's code and its page table where
they are no real thing. Whether a thing is real is `parts`'
`real::is_real`, asked in one place, and it says yes of every owner (`harts.md`, step 8):
the code and page table of each of the four harts' kernels are real things, which the
members read and compare through the table's region, and which boot reads at the machine's
own addresses, where it looks at the four kernels in their pages, builds their tables and
copies each to the references. A view gives none to write a hart's
kernel's code, in either view, nor a hart's kernel's page table through the table's
region, where a hart's machine walks its own kernel's while that kernel runs.

`pages` is the memory laid out as the pages, which lends no memory. Whoever has the memory
makes `write`'s `Shared`, re-exported here, for each stretch of its view, held as
`Stretches`. `Stretches::of` is the one way to make them: it is handed a function from a
stretch to its `Shared` and asks it for each, so each `Shared` is tied to its block by the
stretch it is made from, never by the order of arguments, and no two can be swapped.
The trait `Pages` gives, for a place, a `Lying`: the `Shared` of the place's own
stretch, and the place. Only `Stretches::lying` makes a `Lying`, so no `Shared` is ever asked
for anything but a place, in its own stretch: never a stack or the page below a kernel's
stack, which a kernel's block's stretch spans. Two places of a comparison or a copy may lie
in two stretches, a member's reference in block 1 and its real thing in a hart's block, or,
for a hart's kernel's page table, in block 0.
That is no reference into the pages: only `write`'s routines reach their bytes. It gives a
place to read to anyone, and to write only to `put`, the one way to write a place, and to
`copy`, the one way to write a place from another: the methods that give a place to write
take a `Key`, which only that module makes. A reader is handed copies and answers: `word`, a
thing of one word read once; `twice`, a small thing copied out twice into memory the reader
owns, there or not there; and `equal`, `equal_to` and `starts_with`, comparisons where a
large thing lies. Every thing that is compared or copied is large on the machine, a piece of
code, a page table or a reference of one, so no small thing is compared or copied. Each
holds its place to its kind before its length: a large place is
refused to `word` and `twice`, and a small one to the three comparisons, by
`Refused::NotItsKind`, before anything is loaded. No place is compared with itself or with
one it shares a byte with. `put` hands `write` the bytes and the place, small or large, so
the routine asks the machine for its stores' order as `harts.md` says. A copy is handed both
places at once, by `Pages::pair`, which takes an `Apart`: two places that share no byte,
made only by `apart`, after asking whether they meet. A copy of a small place, from or to,
is refused by its kind. A large thing is copied where both lie, a word at a time. So a real
thing, up to 128 pages, is copied back whole in one call, with nothing of it on a stack.

`store` is `Memory`, `period`'s `Store` over any `Pages`, in `parts`' layout `Paged`: a round
number or a stage's period read once, every other small thing copied out twice, two pieces
of code, page tables or references compared where they lie, a write handed its bytes, a
copy made where both
lie, with its `Stop` for a place the memory does not have or one `write` refused. Who may
write is `period`'s one-writer check, before the store is reached, and so is the length of
a write's bytes, which `put` refuses again below the store. Its way in, which H0's drain asks
once a period (`edge.md`, "Input"), is a `WayIn` the store is made with
(`records/briefs/113`): H0's drain's store on the machine by `Memory::reading`, with the
firmware's read of its debug console, the library for the machine's `typed::Typed`, which
the store hands the drain's own bytes and whose count it answers as it was given; a way in
that gives no count, `Unanswered`, stops the piece, as the store's `Stop::Unanswered`.
Every other store is made by `Memory::without_device`, with `NoDevice` behind it: it
makes no call and answers that nothing was typed, writing nothing. No piece but the drain
asks a way in. `NoDevice` is no `WayIn`: what may be behind a store, `Behind`, is sealed
to the two, so a place that asks a way in to the device, the kernel's drain, cannot be
handed a store with none (`records/briefs/115`, decided 4). `Memory` is also
`period::program`'s `ProgramStore`, over the program's places the same way: a word read
once, any other small thing copied out twice, large things compared or copied where they
lie, a write handed its bytes, with its own four stops (`records/briefs/133`).

Whoever has the machine's memory implements `Pages` over it, in its own crate, by making a
`Shared` for its view: boot and the four kernels in `machine/src/memory.rs`, the library
for the machine, each in the one view it runs in, a user program
in its own machine half. This crate holds no `unsafe`. On the host the tests' double is `fake`: memory laid out
as the pages in the eight stretches a view's places lie in, each every byte from its block's
first page that is not boot's to the end of its last, as long as `parts` says, as the
machine's memory has
them, as atomic words, each reached through a `Shared` made over it for its stretch, so
the tests run the machine's own routines. A test reads and changes a name by hand by
copying it out and putting it back (`Kept::name`, `Kept::edit`), and compares two memories
whole by `Kept::same`. `Short` is memory too short for most places, which the routines
refuse. This crate's tests have the double by `cfg(test)`; another crate's tests have it by
turning on this crate's feature `fake` in their `[dev-dependencies]`, which turns on
`write`'s feature `host`, so it is built only for tests on the host and never for the
machine. The feature adds the double and turns no check off. Those bytes are some megabytes,
more than a test's stack holds, so the double keeps them on the heap of the test's process:
the double alone, built only for the tests on the host, takes `alloc`, which the crate
itself never does.

`logged`, for this crate's tests alone, is the same memory over `write`'s double of the
machine, which keeps every load, store and request for order and lets another writer's
stores land between any two of them. Its tests are the tests above `write`: that `put`, and
`period`'s pieces through the store, ask for order after every store of a small thing and
once when a large thing is whole; and that a store landing between the two copies of a
small thing is a thing not there to the store, and to each piece that reads one what
`harts.md` says it is: an answer or a vote absent, a look made again, a slot that holds no
round, a result missing.

The crate is `no_std`, with no heap. It depends on `parts`, `period` and `write`, and its
tests on `types` as well. Its modules were the kernel's until the user programs needed
them too.
