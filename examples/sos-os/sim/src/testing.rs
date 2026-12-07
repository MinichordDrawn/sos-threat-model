//! Helpers for the tests: a machine brought to a given point of a clean run.

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
pub(crate) mod tests {
    use crate::outcome::{Limit, Outcome};
    use crate::{schedule, Machine, Phase};

    /// Runs every entry of the schedule whose phase is `phase` or after it, whole, and
    /// gives back what each did.
    pub(crate) fn run_phases_from(machine: &mut Machine, phase: Phase) -> Vec<Outcome> {
        schedule()
            .into_iter()
            .filter(|entry| entry.phase() >= phase)
            .map(|entry| machine.run(entry, Limit::Whole))
            .collect()
    }

    /// Runs every entry of the schedule whose phase is before `phase`, whole.
    pub(crate) fn run_phases_before(machine: &mut Machine, phase: Phase) {
        for entry in schedule() {
            if entry.phase() < phase {
                machine.run(entry, Limit::Whole);
            }
        }
    }

    /// A machine booted and run whole through `periods` clean periods, then moved on to the
    /// next period and run through every phase before `phase`.
    pub(crate) fn at(periods: u64, phase: Phase) -> Machine {
        let mut machine = Machine::boot().unwrap();
        for _ in 0..periods {
            machine.tick().unwrap();
            for entry in schedule() {
                machine.run(entry, Limit::Whole);
            }
        }
        machine.tick().unwrap();
        run_phases_before(&mut machine, phase);
        machine
    }
}
