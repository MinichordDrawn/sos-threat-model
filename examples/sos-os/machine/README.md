# sos-machine

The library for the machine: what boot, `sos-boot` (`boot/`), and the four harts' kernels,
`sos-hart-kernels` (`hart-kernels/`), both need of the machine, written once. `harts.md`,
"The harts": what boot and the kernels share is a library whose build builds nothing. Both
programs use it as they use the library of plain logic, `sos-kernel` (`kernel/`). It holds
what both run and no more: what only boot runs is boot's, and what only a kernel runs is the
kernels'. No file of either program is taken from another package: boot's build holds what
the compiler says it read for each program, and for boot, to that program's own folders
(`own_files::listed`). The text of each program's source, and of this library's, is read by
its build too, which refuses a file taken by the attribute `path` in a spelling that reading
takes, the attribute on anything but a module of a file of its own, any of the three include
macros, and assembly text that names a file (`own_files`). The library's macros are expanded
in the compiler's list and not in that reading.

Its modules, one idea to each:

- `carried`: the symbols boot and each kernel carry their clock's lengths by, made once by
  the clock's macro `carry!`, which the library re-exports: absolute numbers in no section,
  which each program's file carries and its bytes in memory do not; boot's build reads each
  kernel's and refuses one not its own, and the tool beside the machine reads boot's
  (`records/briefs/103`, decided 4 and 5).
- `program`: three traits, so that each program says what it uses and no more; the third,
  `Reads`, is said under `typed` below. `Program`:
  where bytes on its stack lie in the machine's memory (boot, with translation off, at
  their own address; a hart's kernel, from where its stack lies, by `Handed::line_at`), and
  its call of the firmware that writes them (boot by its own instructions, a kernel by the
  routine at the write's place of its first code page, a stop in every kernel but H0's).
  It is an `unsafe` trait: the firmware reads the bytes a program says lie there. And
  `Halts`, what the library's stop of a program over its console needs: how it turns
  interrupts off, and its calls that set the timer and shut the machine down. Boot alone
  says it; a hart's kernel says `Program` and `Reads`, and not `Halts`, so it has no
  console of whole lines and no stop but the silent stop (`records/briefs/106`, item 4). The firmware's `Answer` is
  its error, then its value, as `a0` and `a1` give it back: a check the compiler makes
  when it builds the library for the machine refuses the two fields in any other place
  (`records/briefs/111-handback.md`, break 20), since the library is empty on the host and
  no test reaches it.
- `console`: `Console<P>`, boot's console, for a program that says `Halts`: a line held
  until its newline by `sos_kernel::whole` and handed to the firmware whole, in one call,
  by the program `P`'s own call, where `P` says it lies; or ended by a code of the
  terminal in its newline's place, as boot's last line is.
- `screen`: `Call<P>`, the firmware's call for a row of the screen: its bytes, where they
  lie on the program's stack, handed to the firmware in one call by `P`'s own call, all of
  them or refused. H0's send hands it each row, and the leaving where it asks the end;
  it uses nothing of `console`.
- `typed`: `Typed<P>`, H0's drain's way in, the pages' `WayIn`: the drain's sixteen bytes,
  where they lie on the program's stack, handed to the firmware in one call by `P`'s
  `Reads::read`, which takes the bytes and their place and no count, so it asks for as many
  as they hold, sixteen by their type, a copy's length (`records/briefs/125`, item 5); the
  count it answered given back as it gave it, or no count where they
  have no place or the firmware refused, by `sos_kernel::firmware::read_count`
  (`records/briefs/113`). `Reads: Program` is the program's call that reads: every hart's
  kernel says it, by the routine at the read's place of its first code page, a stop in
  every kernel but H0's; boot does not, and reads nothing. The bytes are borrowed by the
  call, so the compiler takes them as written by it.
- `halt`: `Console<P>` as `sos_kernel::stop`'s `Halt` and `Machine`, boot's stop:
  interrupts off as `P` closes them, the timer set to never and the shutdown, each by
  `P`'s `Halts`, and its line by `P`'s `Program::write`, which `Halts` requires. A hart's
  kernel stops by the library's `stop::stop_hart`, over a
  machine that is no console, and ends in the silent stop, which leaves no line.

This library makes no call of the firmware itself (`records/briefs/63`, decided 3): every
`ecall` of boot's is in boot's own `firmware` and `hsm`, and every one of a kernel's in its
first code page.
- `cause`: why a hart trapped, read from the registers the machine fills at a trap.
- `memory`: `Reach`, the pages in one view, made only by `Reach::of`, with the module's one
  `unsafe` block, which says where the pages lie. Boot makes it in the machine's view, the
  one it runs in, by its own `memory::lend`; a kernel in the table's view, by its own
  `memory::with`.
- `entry_list`: the one list of registers every entry writes, as assembly, by the macro
  `with_entry_list!`, with its values from `sos_kernel::at_entry`.
- `no_stack`: a stop on no stack, as assembly, by the macro `no_stack_stop!`.
- `silent`: the silent stop, the one routine every stop a kernel's own code makes on its
  stack ends in, as assembly, by the macro `silent_stop!`, written once: it copies the four
  words it is handed in `a0` to `a3` into the four registers `sos_kernel::silent::REGISTERS`
  names, `t3` to `t6`, by their numbers, then closes every interrupt and waits for ever as a
  stop on no stack does (`edge.md`, "A hart that stops sends nothing"). A hart's kernel lays
  it at `hart_layout::SILENT`; boot uses it not.

The library has no wait for ever of its own: a park, which waited with interrupts closed
and no reason left, was where a kernel's ask to turn interrupts off with no value ended,
and boot's stops. It is gone (`records/briefs/106`, items 2 and 4): a kernel's every stop
on its stack ends in the silent stop, and boot's every stop at the stop of boot's first
code page, which the tool beside the machine knows.

The three macros are exported from the library's top, `sos_machine::with_entry_list`,
`sos_machine::no_stack_stop` and `sos_machine::silent_stop`, so a kernel's first code page
is assembled from the same text as before: boot's build reads every kernel's first code
page as built, byte for byte.

Everything here is the machine's alone, built only for it: its build sets the `machine`
cfg for a RISC-V target with no operating system under it, and on the host the library is
empty, so that the workspace builds there with it in it. Its build builds nothing. For the
host and the machine alike it refuses sources that name any of `period`'s ways to run a
piece, by `program_runner`, or take a file by its path from outside `src/`, by `own_files`.

## Its lints

It is one of the packages that may hold `unsafe`, with boot, the four kernels, `write` and
`user`. Its lint table, in `Cargo.toml`, allows `unsafe_code`, repeats every other lint of
the workspace, and adds two: every `unsafe` block has a `SAFETY` comment that says why it is
sound, and does one unsafe thing. Before a change, the four commands of `standards.md` must
pass from the top of the repository; the fourth checks it for the machine.
