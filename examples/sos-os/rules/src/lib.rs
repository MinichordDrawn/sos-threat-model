//! The rules of `protocol.md`, as pure functions: the looks, whether a look is made, the
//! gate, the kernel's check before a step, the vote, the record and the repair. Everything a
//! rule reads is an argument.
#![no_std]

pub mod gate;
pub mod looks;
pub mod numbers;
pub mod once;
pub mod read;
pub mod record;
pub mod repair;
pub mod row;
pub mod scan;
pub mod status;
pub mod view;
pub mod vote;
pub mod work;

// A program's rules, built for the host and the machine alike: the machine's system has a
// program (`records/briefs/133`, decided 1).
pub mod program;
