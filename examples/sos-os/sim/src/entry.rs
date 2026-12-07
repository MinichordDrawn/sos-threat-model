//! Entries and the schedule of one period, as the simulator gives them. `protocol.md`, "One
//! period". The entries, their phases and harts, and their order are `period`'s, written
//! once for the simulator and the kernel; the simulator gives the schedule as a list.

pub use sos_period::Entry;

/// Every entry of one period, in the order of the phases, and within a phase in its fixed
/// order: observers in seat order, doings in table order and then side order, harts in
/// hart order.
pub fn schedule() -> Vec<Entry> {
    sos_period::schedule().collect()
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;
    use sos_parts::tables::{Doing, Row};
    use sos_types::{Hart, Phase, Seat};
    use sos_types::{Side, Third};

    #[test]
    fn the_schedule_is_every_entry_in_the_order_of_the_phases() {
        let row = Row::all().next().unwrap();
        let seats = [
            Seat::Coordinator,
            Seat::Member(Third::Zero),
            Seat::Member(Third::One),
            Seat::Member(Third::Two),
        ];
        let harts = [Hart::H0, Hart::H1, Hart::H2, Hart::H3];
        let mut want = Vec::new();
        want.push(Entry::Drain);
        want.extend(seats.map(Entry::FirstLook));
        want.push(Entry::Doing(Doing::new(row, Side::A)));
        want.push(Entry::Doing(Doing::new(row, Side::B)));
        want.push(Entry::Send);
        want.extend(seats.map(Entry::SecondLook));
        want.extend(harts.map(Entry::Vote));
        want.extend(harts.map(Entry::Record));
        want.extend(harts.map(Entry::Repair));
        assert_eq!(schedule(), want);
    }

    #[test]
    fn the_phases_of_the_schedule_run_in_order() {
        let phases: Vec<Phase> = schedule().into_iter().map(Entry::phase).collect();
        let mut seen: Vec<Phase> = phases.clone();
        seen.dedup();
        assert_eq!(seen, Phase::ALL.to_vec());
    }

    #[test]
    fn each_entry_runs_on_the_hart_the_page_gives() {
        let row = Row::all().next().unwrap();
        assert_eq!(Entry::FirstLook(Seat::Coordinator).hart(), Hart::H0);
        assert_eq!(Entry::SecondLook(Seat::Member(Third::Two)).hart(), Hart::H3);
        assert_eq!(Entry::FirstLook(Seat::Member(Third::Zero)).hart(), Hart::H1);
        assert_eq!(Entry::Doing(Doing::new(row, Side::A)).hart(), Hart::H0);
        assert_eq!(Entry::Doing(Doing::new(row, Side::B)).hart(), Hart::H2);
        assert_eq!(Entry::Vote(Hart::H1).hart(), Hart::H1);
        assert_eq!(Entry::Record(Hart::H2).hart(), Hart::H2);
        assert_eq!(Entry::Repair(Hart::H3).hart(), Hart::H3);
    }
}
