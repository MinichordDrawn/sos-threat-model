//! The run of every single fault of a system with a program: the system with the counter,
//! the kernel's scope as built and the program beside it. `records/briefs/132`;
//! `simulator.md`, "The system with a program".
//!
//! It is a second run beside the run of the system without a program, which is as it is, and
//! is built on the machine's face and the run without a program's own functions for a fault
//! of the kernel's scope.
//!
//! - [`one`] and [`place`]: a fault of a system with a program as a typed value, a fault of
//!   the kernel's scope's things or of the program's, where it lands, and which of
//!   `programs.md`'s claims its run is held to.
//! - [`kinds`]: every fault of each kind, as a list read by index.
//! - [`trial`]: the one function that runs one fault from boot, and the same run without
//!   the fault, each giving back a [`note::ScopedRun`].
//! - [`judge`]: the kernel's scope by the judge as built, and the program by `programs.md`'s
//!   claims, each a rule of its own.
//! - [`count`]: what is counted and not judged.
//! - [`sweep`] and [`words`]: the run of a whole kind over threads, and what is printed.

pub mod count;
pub mod judge;
pub mod kinds;
pub mod note;
pub mod one;
pub mod place;
pub mod sweep;
pub mod trial;
pub mod words;
