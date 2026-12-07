//! Bonk, a game of our own for two people at one keyboard, as code that reads no clock, no
//! memory and no machine. `programs.md`, "Bonk"; `records/briefs/139`. Since
//! `records/briefs/141` it is the machine's program, in the counter's place: [`program`] is
//! its row's step and value at boot.
//!
//! - [`court`]: the court's sizes, and each field of the state as a type that holds only
//!   what the court has, brought inside from any byte by one function of its own.
//! - [`state`]: the state, [`Bonk`], its bytes, [`STATE_LEN`], and [`Bonk::read`], total.
//! - [`step`]: [`Bonk::next`], the state after a period's keys: the keys in their order,
//!   then the ball one cell each way.
//! - [`rows`]: [`Bonk::rows`], the lower screen as Bonk draws it, the screen's own
//!   [`LOWER_ROWS`](crate::screen::lower::LOWER_ROWS) rows of printing cells.
//! - [`program`]: Bonk as a program of the system's table, its name, step and start.

pub mod court;
pub mod program;
pub mod rows;
pub mod state;
pub mod step;

pub use court::{
    Across, BallColumn, BallRow, Paddle, Score, UpDown, COURT_COLUMNS, COURT_ROWS, PADDLE_LEN, WIN,
};
pub use rows::Rows;
pub use state::{Bonk, STATE_LEN};

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests;
