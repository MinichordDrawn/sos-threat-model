//! What each domain may do with each page: the table of `spaces.md`, "What each domain can
//! touch", and the four rows of `harts.md`, "What each kernel can touch". `protocol.md`,
//! "Everything that is stored", the column "Its one writer".
//!
//! [`Domain::leave`] is that table: a domain's leave on a page where the table's region
//! maps it, none, read, or read and write. Nothing there may be run, by anyone, so a leave
//! has no value for it. Apart from it, [`Domain::own`] says which pages a domain has in
//! its own region, or for a kernel in the kernel's: its own code, to run and to read and
//! not to write, and its own stack, to read and to write. A stack is in no domain's table's
//! region. Only a member has a page of its own a second time, in the table's region: its
//! own code, which it reads there as it reads every real thing. Every other domain has its
//! own pages once.
//!
//! Each hart's kernel's row is cut by the one writer `protocol.md` names for each thing:
//! what it reads is the same for all four, and what it writes is its own hart's. Nothing of
//! another kernel is in it, nor its own page table, nor its own code in the table's region:
//! a kernel reads nothing of its own code or table as a stored thing, nor of another's.
//!
//! A member reads every real thing and nothing else of any kernel: whether a page of code
//! or of a page table is a real thing's is `real`'s `is_real`, asked once here, and it says
//! yes of every owner, so the code and page table of every hart's kernel are read by the
//! members (`harts.md`, step 8 of "How it is built, in order"), and by no other domain.
//!
//! Boot's pages are in no domain: no domain has leave on one nor has one as its own.
//!
//! The page table does not know the phase: a member's copy and its references are writable
//! to it in every phase, and holding a write to its phase stays the check in code. So is a
//! hart's kernel's code and page table of the user domains it enters, which it writes only
//! in repair.

use crate::domain::Domain;
use crate::fixed::Owner;
use crate::input::DEVICE;
use crate::page::{Holds, Page, ProgramStored, Stored, KERNEL_INSTRUCTION_PAGES};
use crate::program::{Piece, STEP_HART};

use crate::real::is_real;
use crate::tables::Doing;
use sos_types::{Instance, Seat};

/// A domain's leave on a page of the table's region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leave {
    /// Not mapped for the domain at all.
    None,
    /// Mapped to read only.
    Read,
    /// Mapped to read and to write.
    ReadWrite,
}

impl Leave {
    /// Whether the domain may read the page.
    pub const fn reads(self) -> bool {
        matches!(self, Leave::Read | Leave::ReadWrite)
    }

    /// Whether the domain may write the page.
    pub const fn writes(self) -> bool {
        matches!(self, Leave::ReadWrite)
    }
}

/// A page a domain has as its own, mapped in its own region: a user domain's at the one
/// address every user domain's code or stack has, a hart's kernel's at the address where
/// boot's page of the same lies. Only a member's own code is also mapped for it in the table's
/// region. The region a user domain has these pages in is `address`' `Region::Own`, a
/// region and not a page: the two share a word and are two things.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own {
    /// A page of its own code: to run and to read, and not to write. A user domain's code
    /// pages are all this, and a hart's kernel's first run of them, its instructions.
    Code,
    /// A page of a hart's kernel's read-only data, the second run of its code pages
    /// (`page::KERNEL_INSTRUCTION_PAGES`): to read, and not to run nor to write.
    ReadOnly,
    /// A page of its own stack: to read and to write, and not to run.
    Stack,
}

impl Own {
    /// Which of its own code pages page `nth` of `domain`'s code is: for a hart's kernel,
    /// its instructions up to `page::KERNEL_INSTRUCTION_PAGES` and its read-only data from
    /// there, the one place that number divides them; for a user domain, its code, all of
    /// it.
    const fn of_code(domain: Domain, nth: usize) -> Own {
        match domain {
            Domain::HartKernel(_) if nth >= KERNEL_INSTRUCTION_PAGES => Own::ReadOnly,
            Domain::HartKernel(_) | Domain::Observer(_) | Domain::Step(_) | Domain::Program(_) => {
                Own::Code
            }
        }
    }

    /// Whether the domain may run what the page holds.
    pub const fn runs(self) -> bool {
        matches!(self, Own::Code)
    }

    /// Whether the domain may read the page: its code, its read-only data and its stack
    /// alike.
    pub const fn reads(self) -> bool {
        true
    }

    /// Whether the domain may write the page.
    pub const fn writes(self) -> bool {
        matches!(self, Own::Stack)
    }
}

impl Domain {
    /// This domain's leave on `page` where the table's region maps it: its row of the table
    /// of "What each domain can touch".
    pub fn leave(self, page: Page) -> Leave {
        match page.holds() {
            Holds::Stored(stored) => self.leave_on(stored),
            Holds::Program(stored) => self.leave_on_program(stored),
            // "Every piece of code and every page table", to each member to read, of every
            // real thing: whether its owner's are real is `real`'s, asked here once. So a
            // member reads every hart's kernel's code and table; and the code and page
            // table of each of the program's pieces, which an OS member checks
            // (`records/briefs/133`, decided 4). A hart's kernel: "the code and page table of
            // the observer it carries and of the steps it does", to read and write, the user
            // domains its hart enters, and the program's pieces it enters, which it writes in
            // repair. It reads nothing of any kernel's code or table, its own among them.
            Holds::Code { domain: owner, .. } | Holds::PageTable { domain: owner, .. } => {
                let real = Owner::of(owner).is_none_or(is_real);
                match self {
                    Domain::Observer(Seat::Member(_)) if real => Leave::Read,
                    Domain::HartKernel(hart) if owner.entered_by() == Some(hart) => {
                        Leave::ReadWrite
                    }
                    Domain::HartKernel(_)
                    | Domain::Observer(Seat::Member(_) | Seat::Coordinator)
                    | Domain::Step(_)
                    | Domain::Program(_) => Leave::None,
                }
            }
            // A stack is in no domain's table's region, and the page below every kernel's is
            // mapped for nobody. Boot's pages are in no domain.
            Holds::Stack { .. } | Holds::HartGuard(_) | Holds::Boot(_) => Leave::None,
            // A member's reference of a real thing: "every member's references" to each
            // member to read and "its own references" to write; "every reference" to every
            // kernel to read.
            Holds::Reference { member, .. } => match self {
                Domain::Observer(Seat::Member(me)) if me == member => Leave::ReadWrite,
                Domain::Observer(Seat::Member(_)) | Domain::HartKernel(_) => Leave::Read,
                Domain::Observer(Seat::Coordinator) | Domain::Step(_) | Domain::Program(_) => {
                    Leave::None
                }
            },
            // An OS member's reference of a program's thing alike: "writes its references of
            // the program's things"; and a kernel reads what its repair and its check before
            // an entry read (`records/briefs/133`, decided 4), the references of the pieces
            // its own hart enters and no other's (`records/briefs/141`, decided 11).
            Holds::ProgramReference { member, of, .. } => match self {
                Domain::Observer(Seat::Member(me)) if me == member => Leave::ReadWrite,
                Domain::Observer(Seat::Member(_)) => Leave::Read,
                Domain::HartKernel(hart) if of.hart() == hart => Leave::Read,
                Domain::HartKernel(_)
                | Domain::Observer(Seat::Coordinator)
                | Domain::Step(_)
                | Domain::Program(_) => Leave::None,
            },
        }
    }

    /// This domain's leave on the page of a stored thing of the program: what each domain
    /// maps of a program's things, `records/briefs/133`, decided 4, the table of it said
    /// once. No program's table maps anything of the kernel's scope, an input copy among
    /// them; and no user domain's entry writes by the value's page, which H0's kernel reads
    /// for its send (`records/briefs/141`, decided 4).
    fn leave_on_program(self, stored: ProgramStored) -> Leave {
        match (self, stored) {
            // An observer of the program's ring writes its own answers and reads the
            // program's four round numbers and the labels of the value's slots, which lie in
            // the value's one page.
            (Domain::Program(Piece::Observer(seat)), ProgramStored::Answers { by, .. })
                if by == seat =>
            {
                Leave::ReadWrite
            }
            (
                Domain::Program(Piece::Observer(_)),
                ProgramStored::Round(_) | ProgramStored::Value,
            ) => Leave::Read,
            // The program's step reads the slot for the round, in the value's page, the round
            // its hart holds, by which it knows that slot, and the head of its stage; and
            // writes the body of its stage.
            (Domain::Program(Piece::Step), ProgramStored::Body) => Leave::ReadWrite,
            (Domain::Program(Piece::Step), ProgramStored::Value | ProgramStored::Head) => {
                Leave::Read
            }
            (Domain::Program(Piece::Step), ProgramStored::Round(hart)) if hart == STEP_HART => {
                Leave::Read
            }
            // An OS member writes its answers about the program, and reads its own hart's
            // round number for the program.
            (Domain::Observer(Seat::Member(me)), ProgramStored::About { by, .. }) if by == me => {
                Leave::ReadWrite
            }
            (Domain::Observer(Seat::Member(me)), ProgramStored::Round(hart))
                if hart == Seat::Member(me).hart() =>
            {
                Leave::Read
            }
            // Each hart's kernel writes its own round number for the program and its own
            // votes, and reads every round number for it and its own copies of the answers,
            // the OS members' answers and the votes about it; the kernel of the step's hart
            // also writes the stage, its period, and, alone of every domain, the value.
            (Domain::HartKernel(hart), ProgramStored::Round(of)) if of == hart => Leave::ReadWrite,
            (Domain::HartKernel(hart), ProgramStored::Vote { by, .. }) if by == hart => {
                Leave::ReadWrite
            }
            (
                Domain::HartKernel(STEP_HART),
                ProgramStored::StagePeriod
                | ProgramStored::Head
                | ProgramStored::Body
                | ProgramStored::Value,
            ) => Leave::ReadWrite,
            (
                Domain::HartKernel(hart),
                ProgramStored::Answers { copy, .. }
                | ProgramStored::About { copy, .. }
                | ProgramStored::Vote { copy, .. },
            ) if copy == hart => Leave::Read,
            (Domain::HartKernel(_), ProgramStored::Round(_)) => Leave::Read,
            // H0's kernel reads the value: its send reads the slot for the round it holds of
            // the program shown, its label, its bytes and its rows that changed
            // (`records/briefs/141`, decided 4). The step's hart's kernel stays its one writer.
            (Domain::HartKernel(DEVICE), ProgramStored::Value) => Leave::Read,
            // Nothing else is mapped for anyone.
            (
                Domain::HartKernel(_) | Domain::Observer(_) | Domain::Step(_) | Domain::Program(_),
                _,
            ) => Leave::None,
        }
    }

    /// This domain's leave on the page of a stored thing of the map.
    fn leave_on(self, stored: Stored) -> Leave {
        match (self, stored) {
            // A hart's kernel: "its own copies of every answer and of every vote; the four
            // round numbers; every instance of every part; every reference" to read; "its own
            // round number; its own votes; the side's instance of each part it does; the bytes
            // and the period of each of its stages" to write. Which part it does on which side
            // is the step table's, `Doing::hart`. Every reference is a real thing's, a run of
            // pages of its own (`Holds::Reference`).
            (Domain::HartKernel(hart), Stored::Round(of)) if of == hart => Leave::ReadWrite,
            (Domain::HartKernel(hart), Stored::Vote { by, .. }) if by == hart => Leave::ReadWrite,
            (
                Domain::HartKernel(hart),
                Stored::Instance {
                    row,
                    instance: Instance::Side(side),
                },
            ) if Doing::new(row, side).hart() == hart => Leave::ReadWrite,
            (Domain::HartKernel(hart), Stored::Stage(doing) | Stored::StagePeriod(doing))
                if doing.hart() == hart =>
            {
                Leave::ReadWrite
            }
            // The device's hart's kernel: the input copies, to read and to write, and no other
            // kernel's table maps them (`edge.md`, "Input"; brief 104, decided 2). The step
            // of the kernel's part reads them, below.
            (Domain::HartKernel(hart), Stored::Input(_)) if hart == DEVICE => Leave::ReadWrite,
            // The kernel of a program's step's hart reads the three input copies, which its
            // entry for the program takes the period's keys from, by the one taking, and
            // writes in the stage's head (`programs.md`, "Keys"; `records/briefs/133`, decided
            // 4: each hart's kernel reads what its entries for the program read).
            (Domain::HartKernel(STEP_HART), Stored::Input(_)) => Leave::Read,
            (
                Domain::HartKernel(hart),
                Stored::Answers { copy, .. } | Stored::Vote { copy, .. },
            ) if copy == hart => Leave::Read,
            (Domain::HartKernel(_), Stored::Round(_) | Stored::Instance { .. }) => Leave::Read,
            // Every observer: "the four round numbers; every instance of every part" to
            // read, and "its own first and second answers" to write. A member writes its
            // own copy too.
            (Domain::Observer(seat), Stored::Answers { by, .. }) if by == seat => Leave::ReadWrite,
            (Domain::Observer(Seat::Member(me)), Stored::Instance { instance, .. })
                if instance == Instance::Member(me) =>
            {
                Leave::ReadWrite
            }
            (Domain::Observer(_), Stored::Round(_) | Stored::Instance { .. }) => Leave::Read,
            // A step: "its side's instance of every part; the round number of the hart that
            // does it" to read, "its stage's bytes" to write.
            (Domain::Step(doing), Stored::Instance { instance, .. })
                if instance == Instance::Side(doing.side()) =>
            {
                Leave::Read
            }
            (Domain::Step(doing), Stored::Round(hart)) if hart == doing.hart() => Leave::Read,
            (Domain::Step(doing), Stored::Stage(stage)) if stage == doing => Leave::ReadWrite,
            // The step of the kernel's part, and no other step: its own stage's period and
            // the three input copies, to read and never to write (`edge.md`, "Taking it";
            // `records/briefs/105`, decided 7). Whether a step is it is its row's, said once
            // in the step table.
            (Domain::Step(doing), Stored::StagePeriod(own))
                if own == doing && doing.row().step_row().takes() =>
            {
                Leave::Read
            }
            (Domain::Step(doing), Stored::Input(_)) if doing.row().step_row().takes() => {
                Leave::Read
            }
            // "Nothing else is mapped for it at all." And no program's piece maps any stored
            // thing of the kernel's scope.
            (
                Domain::HartKernel(_) | Domain::Observer(_) | Domain::Step(_) | Domain::Program(_),
                _,
            ) => Leave::None,
        }
    }

    /// Whether `page` is this domain's own code or its own stack, which it has in its own
    /// region, or for a kernel in the kernel's, and which of the two. `None` for every other
    /// page, boot's among them.
    pub fn own(self, page: Page) -> Option<Own> {
        match page.holds() {
            Holds::Code { domain, nth } if domain == self => Some(Own::of_code(domain, nth)),
            Holds::Stack { domain, .. } if domain == self => Some(Own::Stack),
            Holds::Code { .. }
            | Holds::Stack { .. }
            | Holds::PageTable { .. }
            | Holds::Boot(_)
            | Holds::HartGuard(_)
            | Holds::Reference { .. }
            | Holds::Stored(_)
            | Holds::Program(_)
            | Holds::ProgramReference { .. } => None,
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod hart_kernels;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::hart_kernels;
    use super::*;
    use crate::map::{Name, Writer};
    use crate::page::REAL_PAGES;
    use crate::program::paged::PROGRAM_REAL_PAGES;
    use crate::tables::{Doing, Row, PARTS};
    use sos_types::{Hart, Phase, Side, Third, HARTS, MEMBERS};

    /// The hart whose round number a doing's step reads, written out as the step table
    /// has it for the counter, the one step, and not taken from `Doing::hart`: H0 for
    /// side A, H2 for side B.
    fn round_read_by(doing: Doing) -> Hart {
        match doing.side() {
            Side::A => Hart::H0,
            Side::B => Hart::H2,
        }
    }

    /// Whether `doing` is a doing of the kernel's part, written out here as its part's id:
    /// part 0, the one part.
    fn kernel_s_part(doing: Doing) -> bool {
        doing.row().part_row().part() == sos_types::PartId::of::<0>()
    }

    /// The table of "What each domain can touch", row by row, as `spaces.md` has it, said
    /// again here apart from the code: a domain's leave on what a page holds.
    fn row(domain: Domain, holds: Holds) -> Leave {
        let (writes, reads) = match domain {
            // "the coordinator | the four round numbers; every instance of every part | its
            // own first and second answers"
            Domain::Observer(Seat::Coordinator) => (
                matches!(
                    holds,
                    Holds::Stored(Stored::Answers {
                        by: Seat::Coordinator,
                        ..
                    })
                ),
                matches!(
                    holds,
                    Holds::Stored(Stored::Round(_) | Stored::Instance { .. })
                ),
            ),
            // "a member | the four round numbers; every instance of every part; every piece
            // of code and every page table, the kernel's among them; every member's
            // references | its own first and second answers; its own copy of every part;
            // its own references"; and for the program, `records/briefs/133`, decided 4: "an
            // OS member, in its own table, reads the code and page table of each of the
            // program's pieces and its round number for the program, and writes its answers
            // about the program and its references of the program's things", with every
            // other member's references of them, which its look and its repair compare.
            Domain::Observer(Seat::Member(me)) => (
                match holds {
                    Holds::Stored(Stored::Answers { by, .. }) => by == Seat::Member(me),
                    Holds::Stored(Stored::Instance { instance, .. }) => {
                        instance == Instance::Member(me)
                    }
                    Holds::Reference { member, .. } | Holds::ProgramReference { member, .. } => {
                        member == me
                    }
                    Holds::Program(ProgramStored::About { by, .. }) => by == me,
                    _ => false,
                },
                match holds {
                    Holds::Program(ProgramStored::Round(hart)) => hart == Seat::Member(me).hart(),
                    _ => matches!(
                        holds,
                        Holds::Stored(Stored::Round(_) | Stored::Instance { .. })
                            | Holds::Reference { .. }
                            | Holds::ProgramReference { .. }
                        // Every real thing: every user domain's code and page table, every
                        // hart's kernel's (`harts.md`, step 8 of "How it is built, in
                        // order"), and every piece of the program's.
                            | Holds::Code { .. }
                            | Holds::PageTable { .. }
                    ),
                },
            ),
            // `records/briefs/133`, decided 4: "a program's observer writes its own answers
            // and reads the program's four round numbers and the labels of the value's
            // slots", which lie in the value's one page.
            Domain::Program(Piece::Observer(seat)) => (
                matches!(holds, Holds::Program(ProgramStored::Answers { by, .. }) if by == seat),
                matches!(
                    holds,
                    Holds::Program(ProgramStored::Round(_) | ProgramStored::Value)
                ),
            ),
            // "the program's step reads the slot for the round and the head of its stage, and
            // writes the body of its stage"; and the round its hart holds, by which it knows
            // the slot.
            Domain::Program(Piece::Step) => (
                holds == Holds::Program(ProgramStored::Body),
                matches!(
                    holds,
                    Holds::Program(
                        ProgramStored::Value | ProgramStored::Head | ProgramStored::Round(Hart::H2)
                    )
                ),
            ),
            // "a step | its side's instance of every part; the round number of the hart that
            // does it | its stage's bytes"; and `edge.md`, "Taking it": "The step of the
            // kernel's part, and no other step, can read two things more than now: its own
            // stage's period ... and the three input copies".
            Domain::Step(doing) => (
                holds == Holds::Stored(Stored::Stage(doing)),
                match holds {
                    Holds::Stored(Stored::Instance { instance, .. }) => {
                        instance == Instance::Side(doing.side())
                    }
                    Holds::Stored(Stored::Round(hart)) => hart == round_read_by(doing),
                    Holds::Stored(Stored::StagePeriod(own)) => own == doing && kernel_s_part(doing),
                    Holds::Stored(Stored::Input(_)) => kernel_s_part(doing),
                    _ => false,
                },
            ),
            // A hart's kernel: its row of `harts.md`, "What each kernel can touch".
            Domain::HartKernel(hart) => {
                let leave = hart_kernels::row(hart, holds);
                (leave.writes(), leave.reads())
            }
        };
        if writes {
            Leave::ReadWrite
        } else if reads {
            Leave::Read
        } else {
            Leave::None
        }
    }

    #[test]
    fn no_leave_neither_reads_nor_writes_read_reads_only_and_read_and_write_does_both() {
        let each = [Leave::None, Leave::Read, Leave::ReadWrite];
        let said = each.map(|leave| (leave.reads(), leave.writes()));
        assert_eq!(said, [(false, false), (true, false), (true, true)]);
    }

    #[test]
    fn every_domain_s_leave_on_every_page_is_its_row_of_the_table() {
        let mut given = 0;
        for domain in Domain::all() {
            for page in Page::all() {
                let leave = domain.leave(page);
                assert_eq!(leave, row(domain, page.holds()), "{domain:?} {page:?}");
                given += usize::from(leave != Leave::None);
            }
        }
        assert!(given > 0);
    }

    /// Every writer there is but nobody.
    fn writers() -> impl Iterator<Item = Writer> {
        Hart::ALL
            .map(Writer::Kernel)
            .into_iter()
            .chain(Seat::ALL.map(Writer::Observer))
            .chain(Doing::all().map(Writer::Step))
    }

    #[test]
    fn in_every_phase_each_writer_of_a_name_has_leave_to_write_its_page() {
        let mut met = 0;
        for name in Name::all() {
            let page = name.in_page().page();
            for phase in Phase::ALL {
                for by in writers().filter(|by| name.written_by(phase, *by)) {
                    let domain = Domain::of(by).unwrap();
                    assert!(
                        domain.leave(page).writes(),
                        "{name:?} {phase:?} {by:?} {domain:?}"
                    );
                    // A hart's kernel writes from its own kernel.
                    if let Writer::Kernel(hart) = by {
                        assert_eq!(domain, Domain::HartKernel(hart), "{name:?} {phase:?}");
                    }
                    met += 1;
                }
            }
        }
        assert!(met > 0);
    }

    #[test]
    fn no_page_is_writable_to_two_user_domains() {
        for page in Page::all() {
            let writers = Domain::entered().filter(|domain| {
                domain.leave(page).writes() || domain.own(page).is_some_and(Own::writes)
            });
            assert!(writers.count() <= 1, "{page:?}");
        }
    }

    /// The domain a writer of a program's name writes from: a hart's kernel from its own, an
    /// OS member from its own domain, an observer of the program's ring and its step from
    /// their own.
    fn writes_from(by: crate::program::Writer) -> Option<Domain> {
        use crate::program::Writer as By;
        match by {
            By::Kernel(hart) => Some(Domain::HartKernel(hart)),
            By::Member(member) => Some(Domain::Observer(Seat::Member(member))),
            By::Observer(seat) => Some(Domain::Program(Piece::Observer(seat))),
            By::Step => Some(Domain::Program(Piece::Step)),
            By::Nobody => None,
        }
    }

    /// Every page a program's name lies on: its one page, or a large thing's whole run.
    fn pages_of(name: crate::program::Name) -> impl Iterator<Item = Page> {
        let at = name.in_page();
        let first = at.page().number();
        let pages = at.length().div_ceil(crate::page::PAGE_LEN);
        (first..first + pages).map(|number| Page::at(number).unwrap())
    }

    /// Every writer of a program's name there is but nobody.
    fn program_writers() -> impl Iterator<Item = crate::program::Writer> {
        use crate::program::Writer as By;
        Hart::ALL
            .map(By::Kernel)
            .into_iter()
            .chain(Third::ALL.map(By::Member))
            .chain(Seat::ALL.map(By::Observer))
            .chain([By::Step])
    }

    /// The one table of what each domain maps of a program's things agrees with the program's
    /// map: in every phase each writer of a program's name has leave to write its page, from
    /// its own domain; and a domain that may write a page of the program's has a name there
    /// it writes in some phase. So no domain may write a program's thing it is not the
    /// writer of.
    #[test]
    fn each_writer_of_a_program_s_name_and_no_other_domain_has_leave_to_write_its_page() {
        let mut met = 0;
        for name in crate::program::Name::all() {
            for page in pages_of(name) {
                for phase in Phase::ALL {
                    for by in program_writers().filter(|by| name.written_by(phase, *by)) {
                        let domain = writes_from(by).unwrap();
                        assert!(domain.leave(page).writes(), "{name:?} {phase:?} {by:?}");
                        met += 1;
                    }
                }
            }
        }
        assert!(met > 0);
        for page in Page::all() {
            if !matches!(
                page.holds(),
                Holds::Program(_) | Holds::ProgramReference { .. }
            ) {
                continue;
            }
            for domain in Domain::all().filter(|domain| domain.leave(page).writes()) {
                let a_writer = crate::program::Name::all()
                    .filter(|name| pages_of(*name).any(|of| of == page))
                    .any(|name| {
                        Phase::ALL.into_iter().any(|phase| {
                            program_writers().any(|by| {
                                name.written_by(phase, by) && writes_from(by) == Some(domain)
                            })
                        })
                    });
                assert!(a_writer, "{domain:?} may write {page:?}");
            }
        }
    }

    /// `records/briefs/133`, decided 4: no program's table maps anything of the kernel's
    /// scope, an input copy among them; and no entry a user domain writes by is of the value's
    /// page, which the kernel of the step's hart alone writes.
    #[test]
    fn no_program_s_table_maps_the_kernel_s_scope_and_only_the_step_s_hart_writes_the_value() {
        for page in Page::all() {
            let of_the_kernel_s_scope = matches!(
                page.holds(),
                Holds::Stored(_) | Holds::Reference { .. }
            ) || matches!(page.holds(), Holds::Code { domain, .. } | Holds::PageTable { domain, .. } if !matches!(domain, Domain::Program(_)));
            for piece in Piece::ALL {
                let domain = Domain::Program(piece);
                if of_the_kernel_s_scope {
                    assert_eq!(domain.leave(page), Leave::None, "{domain:?} {page:?}");
                }
            }
        }
        let value = Page::of_program_stored(ProgramStored::Value);
        for domain in Domain::all() {
            let want = domain == Domain::HartKernel(Hart::H2);
            assert_eq!(domain.leave(value).writes(), want, "{domain:?}");
        }
        // `records/briefs/141`, decided 4: H0's kernel reads the value, whose slot for the
        // round it holds its send reads; no other kernel but the step's hart's maps it.
        assert_eq!(Domain::HartKernel(Hart::H0).leave(value), Leave::Read);
        for hart in [Hart::H1, Hart::H3] {
            assert_eq!(
                Domain::HartKernel(hart).leave(value),
                Leave::None,
                "{hart:?}"
            );
        }
    }

    /// `protocol.md`'s row for each hart's kernel: no kernel writes an answer, a member's
    /// copy or a reference,
    /// reads every reference and every member's copy, and has nothing in the table's region
    /// of any kernel's code or page table, its own among them.
    #[test]
    fn no_hart_s_kernel_writes_an_answer_copy_or_reference_nor_has_any_kernel_s_code_or_table() {
        for kernel in Domain::hart_kernels() {
            for page in Page::all() {
                let leave = kernel.leave(page);
                match page.holds() {
                    Holds::Stored(Stored::Answers { .. }) => {
                        assert!(!leave.writes(), "{kernel:?} {page:?}");
                    }
                    Holds::Stored(Stored::Instance {
                        instance: Instance::Member(_),
                        ..
                    })
                    | Holds::Reference { .. } => {
                        assert_eq!(leave, Leave::Read, "{kernel:?} {page:?}");
                    }
                    Holds::Code {
                        domain: Domain::HartKernel(_),
                        ..
                    }
                    | Holds::PageTable {
                        domain: Domain::HartKernel(_),
                        ..
                    } => assert_eq!(leave, Leave::None, "{kernel:?} {page:?}"),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn a_step_reads_its_side_s_instances_its_hart_s_round_and_for_the_kernel_s_part_its_stage_s_period_and_the_copies(
    ) {
        for doing in Doing::all() {
            let step = Domain::Step(doing);
            let (mut reads, mut writes) = (0, 0);
            for page in Page::all() {
                match step.leave(page) {
                    Leave::None => {}
                    Leave::Read => {
                        reads += 1;
                        let mine = match page.holds() {
                            Holds::Stored(Stored::Instance { instance, .. }) => {
                                instance == Instance::Side(doing.side())
                            }
                            Holds::Stored(Stored::Round(hart)) => hart == round_read_by(doing),
                            Holds::Stored(Stored::StagePeriod(own)) => {
                                own == doing && kernel_s_part(doing)
                            }
                            Holds::Stored(Stored::Input(_)) => kernel_s_part(doing),
                            _ => false,
                        };
                        assert!(mine, "{doing:?} reads {page:?}");
                    }
                    Leave::ReadWrite => {
                        writes += 1;
                        assert_eq!(page.holds(), Holds::Stored(Stored::Stage(doing)));
                    }
                }
            }
            // Its side's instance of every part, its hart's round, and, the step of the
            // kernel's part, its stage's period and the three copies.
            assert!(kernel_s_part(doing));
            assert_eq!((reads, writes), (PARTS + 1 + 1 + 3, 1), "{doing:?}");
            let period = Page::of_stored(Stored::StagePeriod(doing));
            assert_eq!(step.leave(period), Leave::Read, "its stage's period");
            for other in Doing::all().filter(|other| *other != doing) {
                let theirs = Page::of_stored(Stored::StagePeriod(other));
                assert_eq!(step.leave(theirs), Leave::None, "{doing:?} {other:?}");
            }
        }
    }

    /// `edge.md`, "Taking it": "No program's step is given either." No observer has any leave
    /// on a copy or on a stage's period, and no step leave to write one.
    #[test]
    fn no_observer_has_a_copy_or_a_stage_s_period_and_no_step_writes_one() {
        for page in Page::all() {
            if !matches!(
                page.holds(),
                Holds::Stored(Stored::Input(_) | Stored::StagePeriod(_))
            ) {
                continue;
            }
            for seat in Seat::ALL {
                assert_eq!(Domain::Observer(seat).leave(page), Leave::None, "{page:?}");
            }
            for doing in Doing::all() {
                assert!(!Domain::Step(doing).leave(page).writes(), "{page:?}");
            }
        }
    }

    /// How many pages a domain has each leave on: none, read, and read and write.
    fn tally(domain: Domain) -> [usize; 3] {
        let mut tally = [0; 3];
        for page in Page::all() {
            let at = match domain.leave(page) {
                Leave::None => 0,
                Leave::Read => 1,
                Leave::ReadWrite => 2,
            };
            tally[at] += 1;
        }
        tally
    }

    #[test]
    fn the_coordinator_reads_the_round_numbers_and_every_instance_and_writes_its_answers() {
        let instances = PARTS * sos_types::INSTANCES;
        let [_, reads, writes] = tally(Domain::Observer(Seat::Coordinator));
        assert_eq!((reads, writes), (HARTS + instances, HARTS));
    }

    #[test]
    fn a_member_reads_what_its_row_gives_and_writes_its_answers_its_copy_and_its_references() {
        let instances = PARTS * sos_types::INSTANCES;
        // A member's references of every real thing take as many pages as the thing: of
        // each hart's kernel's code and page table, 128 + 19, and of each user domain's,
        // 16 + 19.
        let references = 4 * (128 + 19) + 6 * (16 + 19);
        assert_eq!(references, REAL_PAGES);
        // And of the program's five pieces' code and page tables, 16 + 19 each.
        let program = 5 * (16 + 19);
        assert_eq!(program, PROGRAM_REAL_PAGES);
        let real_pages = Page::all()
            .filter(|page| matches!(page.holds(), Holds::Code { .. } | Holds::PageTable { .. }))
            .count();
        // Every page of code and every page of a page table is a real thing's, every hart's
        // kernel's among them, or a program's piece's.
        assert_eq!(real_pages, REAL_PAGES + PROGRAM_REAL_PAGES);
        for me in Third::ALL {
            let member = Domain::Observer(Seat::Member(me));
            let [_, reads, writes] = tally(member);
            // Its answers about the program, one for each hart, and its references of the
            // program's things.
            let own = HARTS + PARTS + references + HARTS + program;
            assert_eq!(writes, own, "{me:?}");
            // Its hart's round number for the program, and the other members' references of
            // the program's things.
            let others = HARTS
                + (instances - PARTS)
                + (MEMBERS - 1) * references
                + 1
                + (MEMBERS - 1) * program;
            assert_eq!(reads, others + real_pages, "{me:?}");
        }
    }

    /// `records/briefs/133`, decided 4, counted by hand: each observer of the program's ring
    /// reads the four round numbers for the program and the value's one page and writes its
    /// own answers, one page for each hart; the program's step reads the value's page, its
    /// hart's round number and the stage's head, and writes the stage's body.
    #[test]
    fn a_program_s_piece_reads_and_writes_what_its_row_gives() {
        for seat in Seat::ALL {
            let [_, reads, writes] = tally(Domain::Program(Piece::Observer(seat)));
            assert_eq!((reads, writes), (HARTS + 1, HARTS), "{seat:?}");
        }
        let [_, reads, writes] = tally(Domain::Program(Piece::Step));
        assert_eq!((reads, writes), (3, 1));
    }

    /// `harts.md`, steps 6 and 8: each member reads every real thing, and nothing else of
    /// any kernel. So it reads the code and page table of each of the four harts' kernels,
    /// and nothing else of theirs, nor of boot's.
    #[test]
    fn a_member_reads_every_page_of_every_real_thing_and_no_other_page_of_any_kernel() {
        let real = |holds: Holds| {
            crate::real::Real::all()
                .any(|real| (0..real.pages()).any(|nth| real.holds(nth) == holds))
        };
        for me in Third::ALL {
            let member = Domain::Observer(Seat::Member(me));
            let mut kernel_s = 0;
            for page in Page::all() {
                let holds = page.holds();
                let of_a_kernel = matches!(
                    holds,
                    Holds::Code {
                        domain: Domain::HartKernel(_),
                        ..
                    } | Holds::PageTable {
                        domain: Domain::HartKernel(_),
                        ..
                    } | Holds::Stack {
                        domain: Domain::HartKernel(_),
                        ..
                    } | Holds::HartGuard(_)
                        | Holds::Boot(_)
                );
                if real(holds) {
                    assert_eq!(member.leave(page), Leave::Read, "{me:?} {page:?}");
                    kernel_s += usize::from(of_a_kernel);
                } else if of_a_kernel {
                    assert_eq!(member.leave(page), Leave::None, "{me:?} {page:?}");
                }
            }
            // Each hart's kernel's 128 pages of code and 19 of page table.
            assert_eq!(kernel_s, 4 * (128 + 19), "{me:?}");
        }
    }

    #[test]
    fn a_domain_s_own_code_may_be_run_and_read_and_not_written_and_its_stack_read_and_written() {
        assert!(Own::Code.runs() && Own::Code.reads() && !Own::Code.writes());
        assert!(!Own::Stack.runs() && Own::Stack.reads() && Own::Stack.writes());
        for domain in Domain::all() {
            let mut own = [0; 3];
            for page in Page::all() {
                // A hart's kernel's code pages from its 113th on are its read-only data
                // (`records/briefs/63`, and `135`); a user domain's are all its code.
                let want = match page.holds() {
                    Holds::Code {
                        domain: owner @ Domain::HartKernel(_),
                        nth,
                    } if owner == domain && nth >= 112 => Some(Own::ReadOnly),
                    Holds::Code { domain: owner, .. } if owner == domain => Some(Own::Code),
                    Holds::Stack { domain: owner, .. } if owner == domain => Some(Own::Stack),
                    _ => None,
                };
                assert_eq!(domain.own(page), want, "{domain:?} {page:?}");
                match want {
                    Some(Own::Code) => own[0] += 1,
                    Some(Own::ReadOnly) => own[1] += 1,
                    Some(Own::Stack) => own[2] += 1,
                    None => {}
                }
            }
            assert!(own[0] > 0 && own[2] > 0, "{domain:?}");
            assert_eq!(own[1] > 0, !domain.is_user(), "{domain:?}");
        }
    }

    #[test]
    fn a_stack_is_its_owner_s_to_read_and_write_and_no_one_else_s_the_kernel_among_them() {
        for page in Page::all() {
            let Holds::Stack { domain: owner, .. } = page.holds() else {
                continue;
            };
            for domain in Domain::all() {
                assert_eq!(domain.leave(page), Leave::None, "{domain:?} {page:?}");
                let own = domain.own(page);
                if domain == owner {
                    assert_eq!(own, Some(Own::Stack), "{page:?}");
                } else {
                    assert_eq!(own, None, "{domain:?} {page:?}");
                }
            }
        }
    }

    /// Boot's code, the page below its stack and its stack are in no domain: no domain has
    /// leave on one, nor has one as its own.
    #[test]
    fn boot_s_pages_have_no_leave_for_anyone_and_are_no_one_s_own() {
        let mut seen = 0;
        for page in Page::all() {
            if !matches!(page.holds(), Holds::Boot(_)) {
                continue;
            }
            for domain in Domain::all() {
                assert_eq!(domain.leave(page), Leave::None, "{domain:?} {page:?}");
                assert_eq!(domain.own(page), None, "{domain:?} {page:?}");
            }
            seen += 1;
        }
        assert_eq!(seen, 128 + 1 + 48);
    }

    /// The hart `protocol.md`'s step table names for side A of the counter is H0.
    #[test]
    fn the_counter_s_side_a_instance_is_h0_s_kernel_s_and_read_by_side_a_s_step_and_not_b_s() {
        let row = Row::all().next().unwrap();
        let page = Page::of_stored(Stored::Instance {
            row,
            instance: Instance::Side(sos_types::Side::A),
        });
        assert_eq!(Domain::HartKernel(Hart::H0).leave(page), Leave::ReadWrite);
        let a = Domain::Step(Doing::new(row, sos_types::Side::A));
        let b = Domain::Step(Doing::new(row, sos_types::Side::B));
        assert_eq!((a.leave(page), b.leave(page)), (Leave::Read, Leave::None));
    }
}
