//! The symbols boot and each hart's kernel carry their clock's lengths by, made once, here,
//! by the clock's own macro, which the library re-exports: each length of the clock the
//! program runs by, an absolute number in no section, which the program's file carries and
//! its bytes in memory do not. `records/briefs/103`, decided 4 and 5: boot's build reads
//! each kernel's from its file and refuses one not its own, boot's link holds boot's own to
//! the one its build held every image to, and the tool beside the machine reads boot's.
//! Each program's link asks for the symbols by name, so this is linked into it.

sos_kernel::carry!();
