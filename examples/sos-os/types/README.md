# sos-types

The types of `design.md`, "The types". Every other crate builds on them. Nothing here
decides anything: the looks, the gate, the vote, the record and the repair are in `rules`.

The counts are in one place, the module `count`: two sides, two harts to a side and so
four harts, three members, four observers, five instances, two slots, six phases of a
period, and a piece of code and a page table for each thing that has them. Harts,
observers and instances are worked out from the others. The small enums (`Side`, `Hart`,
`Third`, `Seat`, `Instance`, `SlotId`, `Phase`) each size an `ALL` array by their count,
so a count that changes without its enum does not build. Each has `pick` and `pick_mut`,
which read an array of its count at a value with nothing that can fail. The facts the
design fixes are functions on them, both ways: which side a hart does and which harts do a
side, which observer a hart carries in the kernel's ring and which hart carries a seat,
and which member a member checks and which member checks it.

`Phase` names the phases of a period in its order, first look to repair, and its `Ord`
follows that order. The simulator and the kernel both run by it.

`Tick` and `Round` are each one word, and neither can stand for the other or for a bare
number. A round gives the next round, refused at the largest, and the slot that holds it.

Every stored type has `encode` to a fixed-size array and a total `decode` from one,
little-endian, with its length as a named constant. There is one byte form for each value,
so bytes that are not exactly a value's form decode to `None`. Of the tagged forms, all
zero bytes are a value only for `Label::Empty`, the label of a slot never written. A round,
a tick and an id are numbers, and all zero is round 0, tick 0 and id 0. Each stored kind
begins with its own tag, at least four bits from every other tag of its place, from zero,
from `0xFF` and from the pattern, and a test holds every tag to that. The finding tags are
held only to being different and not zero, since no rule acts on which finding it was.
`First` and `Second` are two types with one shape. A `Slot` is stored as two arrays, its
label's form and its bytes, because they are two writes. `Label::names` says whether a
label is for a round, whatever period it names. The layouts are fixed by tests with
literal bytes.

An answer and a vote have their period last, low byte first. A write cut part-way leaves
the first so many bytes new and the rest old, so the bytes name the new period only once
the last byte that differs is written, and by then the rest is whole. A test tries every
cut of an older value by a newer one, from a spread of periods across byte carries, and
of all zero bytes by each, which is what an answer or a vote holds at boot.

The ids are typed indexes below fixed limits. A part's id converts to its step's id and
back without failing, and an id's byte form is public, for a part that refers to another.

`Part` is the trait a row of the part table implements. `PATTERN` is the byte the kernel
fills a stage with, and no part's value may be the pattern throughout.

Two scopes (`programs.md`; `records/briefs/130`). The types at the top are the kernel's
scope's. A program's ring has a shape, `Shape`, whose one variant now is `Bare`; the
kernel's ring is the one built and has none to choose. A
program's things are types of their own in `program`: its `Round`, a `Label` of its slot, a
`Verdict` and a `Finding` of its scope, its ring's `First` and `Second`, the OS members'
`About`, and its `Vote`, so none can be handed where the kernel's is taken. Each has the
kernel's of its kind's length and shape, and a tag of its own, four bits from every tag of
either scope that can stand in its place. A program has five pieces, its step and four
observers, and ten fixed things, named by `program::FixedId`. The kernel's types are left
as they were, and the program's are types of their own beside them, built for the host and
the machine alike since a program is put in the machine's images (`records/briefs/133`): a
generic round over both, tried, changed the kernel's own images; `scope` says so. A
program's round and the kernel's are crossed, where a rule said once for the kernel's
round reads a program's, by two functions of `program::Round` alone: `as_kernel` and
`of_kernel`, the same number in the other scope's type.

The crate is `no_std`, uses no `unsafe` and has no dependencies.
