# sos-write

Every load and every store of the pages, written once: the one write routine every write of
the machine goes through, and the routines that copy a small thing out, compare where two
things lie and copy one large thing to another. `spaces.md`, "A write that is cut
part-way"; `harts.md`, "No reference into the pages". The kernel and the user programs both
reach their pages only through it, by way of `pages`.

`Shared` is one stretch of the pages of one view. The pages lie in blocks (`harts.md`, "A
stray write, on four harts"), so a view's pages are more than one stretch, and a stretch
spans memory that is no place: block 0's holds the kernel's stack and the page below it
between its code and its page tables, and both hold the places of other blocks' pages.
Whoever has the machine's memory makes one for each stretch of its view wherever it needs
the pages, at boot, at every trap and at every piece, from where the stretch begins and how
long it is: the `unsafe` call a memory makes, which says where the pages lie, and whose
contract binds the maker to ask it only for places, to store a place only through these
routines, and to store one only while nothing reads it otherwise. Making one is two sums and
loads nothing. Every method checks the place it is asked for: on a word, and inside the
stretch. None hands out a reference into the pages. A reader is handed:

- `word`: a thing of one word, a round number, a stage's period or a stand-in, loaded once,
  whole;
- `twice`: any other small thing, copied into memory the reader owns twice, the second
  begun after the first has ended with the machine asked for that order between them, and
  each word of the second compared with the first: `Seen::There` or `Seen::NotThere`. A
  thing of one word is refused here;
- `equal`, `equal_to` and `starts_with`: a large thing compared with another where both lie,
  in one stretch or in two, with bytes the reader owns, or its first bytes with a few the
  reader owns. `Shared` does not know a place's kind: `pages` refuses a small place to all
  three, by its kind (`Refused::NotItsKind`). `equal` itself refuses two places that share a
  byte, a place with itself among them, by where each lies in the view, as `copy` does.

A writer hands `write` its bytes and the place, and says whether the thing is small or
large, `Thing`. The routine stores a word at a time while a whole word is left and then a
byte at a time, in rising order of address, and asks the machine for order after every
store of a small thing, and once when a large thing is whole. `write_word` writes a thing of
one word, one store and order after it, which is the same for either kind, so a caller has
no kind to choose. `copy` copies a large thing where both lie, in one stretch or from one to
another, a word at a time, and asks for order once at the end; it refuses two places that
meet.

Every load and store is the machine's atomic word, for a thing's whole words, or its atomic
byte, for the bytes past its last whole word: so a racing load of a word gives the old word
or the new, whole, and every byte of a thing is reached at one width by every routine. On
the machine a word's load is `ld` and the request for order is `fence rw, rw`, each written
out as its one instruction, so what the machine is asked is what the source says: the
language's fence of another ordering is another instruction there, `fence r, rw` for an
acquiring one. On the host the request is the language's `fence(SeqCst)`.

The routines are written once over a trait of the machine's loads, stores and requests for
order (`machine`), so the tests run them over a double, `double`, that keeps every load,
store and request in order and lets another writer's stores land between any two of them:
after a count of asks, or between the two copies of a place. A `Shared` reaches its pages by
the machine's own loads and stores, and in the tests on the host it may reach the double
instead, by `Shared::recorded` (`way`); in a build for the machine the double does not exist
and the machine's way is the only one. This crate's tests hold where order is asked, that a
store between the two copies gives a thing not there, and that one write under way, landing
every way it can among a reader's loads, never gives two agreeing copies of what memory did
not hold. `pages` runs its own routines, its store and `period`'s pieces over the double
too, and holds the same from above. On the host order cannot fail, so that the machine keeps
the order asked rests on its rules and the language's.

The crate is `no_std` and depends on nothing. Its `unsafe` built for the machine is in
`machine`: the machine's atomic word and byte at a checked offset, two blocks, and on the
machine the `ld` and the `fence` written out, two more; and the call that makes a `Shared`
on the machine. For the tests on the host alone, built only with the
feature `host`, which only a `[dev-dependencies]` entry turns on: `host`, a test's own
atomic words read as plain words where it holds them alone, one block; `Shared::over`, pages
of the host's memory; and `double` with `Shared::recorded`. Its lint table, in `Cargo.toml`,
is the kernel's.
