//! The tests of the four rows of the harts' kernels: `harts.md`, "What each kernel can
//! touch", held to the one writer `protocol.md`, "Everything that is stored", names for each
//! thing. Who carries and who does what is written out here, from `protocol.md`, "Who is
//! where", and the step table for the counter, and not taken from the code.

use super::*;
use crate::page::ProgramStored;
use crate::tables::Doing;
use sos_types::{Hart, Instance, Seat, Side, Third};

/// The hart that does a doing's step, as the step table has it for the counter, the one
/// step: H0 for side A, H2 for side B.
fn does(doing: Doing) -> Hart {
    match doing.side() {
        Side::A => Hart::H0,
        Side::B => Hart::H2,
    }
}

/// The hart that carries an observer: `protocol.md`, "Who is where".
fn carries(seat: Seat) -> Hart {
    match seat {
        Seat::Coordinator => Hart::H0,
        Seat::Member(Third::Zero) => Hart::H1,
        Seat::Member(Third::One) => Hart::H2,
        Seat::Member(Third::Two) => Hart::H3,
    }
}

/// The one hart that enters a user domain, `harts.md`: an observer by the hart that carries
/// it, a step by the hart that does it. `None` for a kernel.
fn enters(domain: Domain) -> Option<Hart> {
    match domain {
        Domain::Observer(seat) => Some(carries(seat)),
        Domain::Step(doing) => Some(does(doing)),
        // A program's observer by the hart that carries its seat, its step by H2
        // (`records/briefs/130`, decided 8).
        Domain::Program(crate::program::Piece::Observer(seat)) => Some(carries(seat)),
        Domain::Program(crate::program::Piece::Step) => Some(Hart::H2),
        Domain::HartKernel(_) => None,
    }
}

/// The hart `protocol.md`, "Everything that is stored", names the one writer of what a page
/// holds, for a thing a hart writes; `None` for one an observer writes, or nobody, or a
/// stack, whose owner alone writes it.
///
/// - "The round number | its hart".
/// - "A vote | its hart".
/// - "A part's value | a side's instance: the hart of that side that the step table names
///   for the part".
/// - "A stage's period | the hart the step table names for that side", and its bytes "that
///   kernel and that step".
/// - "An observer's code and page table | its hart, in repair"; "A step's code and page
///   table | the hart the step table names for that side, in repair".
/// - "A hart's kernel code and page table | nobody".
/// - `edge.md`, "Input": an input copy's "one writer is H0's kernel, in the in slice".
/// - `programs.md`, "Everything stored for a program": "Its round number | its hart"; "A
///   vote for it | its hart"; "The program's value | the kernel of the step's hart"; "Its
///   step's stage ... and the stage's period | the kernel"; "Its step's and its observers'
///   code and page tables | its hart, in repair".
fn protocol_writer(holds: Holds) -> Option<Hart> {
    match holds {
        Holds::Stored(Stored::Round(hart)) => Some(hart),
        Holds::Stored(Stored::Vote { by, .. }) => Some(by),
        Holds::Stored(Stored::Instance {
            row,
            instance: Instance::Side(side),
        }) => Some(does(Doing::new(row, side))),
        Holds::Stored(Stored::StagePeriod(doing) | Stored::Stage(doing)) => Some(does(doing)),
        Holds::Stored(Stored::Input(_)) => Some(Hart::H0),
        Holds::Code { domain, .. } | Holds::PageTable { domain, .. } => enters(domain),
        Holds::Program(ProgramStored::Round(hart)) => Some(hart),
        Holds::Program(ProgramStored::Vote { by, .. }) => Some(by),
        Holds::Program(
            ProgramStored::StagePeriod
            | ProgramStored::Head
            | ProgramStored::Body
            | ProgramStored::Value,
        ) => Some(Hart::H2),
        _ => None,
    }
}

/// A hart's kernel's row of "What each kernel can touch", said again here apart from the
/// code: its leave on what a page holds in the table's region.
///
/// - Reads: "its own copies of every answer and of every vote; the four round numbers;
///   every instance of every part; every reference; the code and page table of the
///   observer it carries and of the steps it does".
/// - Writes: "its own round number; its own votes; the side's instance of each part it
///   does; the bytes and the period of each of its stages; the code and page table of the
///   observer it carries and of the steps it does".
/// - And from `edge.md`, "What this page changes", for `harts.md`: "H0's alone writes the
///   copies"; brief 104, decided 2: no other kernel's table maps them.
/// - And for the program, `records/briefs/133`, decided 4: "each hart's kernel reads what
///   its entries for the program read and writes its own round number for the program and
///   its own votes; the kernel of the step's hart also writes the stage and its period and,
///   alone of every domain, the value's block; and in repair a kernel writes the code and
///   page table of each piece of the program that it enters". What its entries read: its own
///   copies of the program's ring's answers, of the OS members' answers and of the votes
///   about it; the four round numbers for it; every OS member's reference of its things;
///   and, for the step's hart, the three input copies, whose taking it writes in the head.
/// - And `records/briefs/141`, decided 4: "H0's kernel maps the value's pages, to be read",
///   for its send; and decided 11: of the OS members' references of the program's things,
///   "only those of the pieces its own hart enters", which its repair and its check before
///   an entry read.
pub(super) fn row(hart: Hart, holds: Holds) -> Leave {
    let mine = |domain: Domain| enters(domain) == Some(hart);
    let writes = match holds {
        Holds::Stored(Stored::Round(of)) => of == hart,
        Holds::Stored(Stored::Vote { by, .. }) => by == hart,
        Holds::Stored(Stored::Instance {
            row,
            instance: Instance::Side(side),
        }) => does(Doing::new(row, side)) == hart,
        Holds::Stored(Stored::Stage(doing) | Stored::StagePeriod(doing)) => does(doing) == hart,
        Holds::Stored(Stored::Input(_)) => hart == Hart::H0,
        Holds::Code { domain, .. } | Holds::PageTable { domain, .. } => mine(domain),
        Holds::Program(ProgramStored::Round(of)) => of == hart,
        Holds::Program(ProgramStored::Vote { by, .. }) => by == hart,
        Holds::Program(
            ProgramStored::StagePeriod
            | ProgramStored::Head
            | ProgramStored::Body
            | ProgramStored::Value,
        ) => hart == Hart::H2,
        _ => false,
    };

    let reads = match holds {
        Holds::Stored(Stored::Answers { copy, .. } | Stored::Vote { copy, .. }) => copy == hart,
        Holds::Stored(Stored::Round(_) | Stored::Instance { .. }) | Holds::Reference { .. } => true,
        Holds::Code { domain, .. } | Holds::PageTable { domain, .. } => mine(domain),
        Holds::Stored(Stored::Input(_)) => hart == Hart::H2,
        Holds::Program(
            ProgramStored::Answers { copy, .. }
            | ProgramStored::About { copy, .. }
            | ProgramStored::Vote { copy, .. },
        ) => copy == hart,
        Holds::Program(ProgramStored::Round(_)) => true,
        Holds::ProgramReference { of, .. } => of.hart() == hart,
        Holds::Program(ProgramStored::Value) => hart == Hart::H0,
        _ => false,
    };
    if writes {
        Leave::ReadWrite
    } else if reads {
        Leave::Read
    } else {
        Leave::None
    }
}

/// Whether `domain` may write `page`: its leave in the table's region, or its own stack.
fn writes(domain: Domain, page: Page) -> bool {
    domain.leave(page).writes() || domain.own(page).is_some_and(Own::writes)
}

/// Whose page `holds` is, of the pages of boot and of the kernels: a hart's kernel's code,
/// page table, stack or the page below its stack, by its kernel; boot's code, stack or the
/// page below it, by `None`. Not one of them at all, for every other page.
fn kernel_s(holds: Holds) -> Option<Option<Domain>> {
    match holds {
        Holds::Code { domain, .. }
        | Holds::PageTable { domain, .. }
        | Holds::Stack { domain, .. }
            if !domain.is_user() =>
        {
            Some(Some(domain))
        }
        Holds::Boot(_) => Some(None),
        Holds::HartGuard(hart) => Some(Some(Domain::HartKernel(hart))),
        _ => None,
    }
}

#[test]
fn each_hart_s_kernel_s_leave_on_every_page_is_its_row_and_it_has_its_own_code_and_stack() {
    for hart in Hart::ALL {
        let kernel = Domain::HartKernel(hart);
        let mut own = [0; 3];
        for page in Page::all() {
            let holds = page.holds();
            assert_eq!(kernel.leave(page), row(hart, holds), "{hart:?} {page:?}");
            // Its instructions, its first 112 code pages, and its read-only data, the 16
            // after them (`records/briefs/63`, and `135`, which gave the instructions 16
            // pages more).
            let want = match holds {
                Holds::Code { domain, nth } if domain == kernel && nth < 112 => Some(Own::Code),
                Holds::Code { domain, .. } if domain == kernel => Some(Own::ReadOnly),
                Holds::Stack { domain, .. } if domain == kernel => Some(Own::Stack),
                _ => None,
            };
            assert_eq!(kernel.own(page), want, "{hart:?} {page:?}");
            match want {
                Some(Own::Code) => own[0] += 1,
                Some(Own::ReadOnly) => own[1] += 1,
                Some(Own::Stack) => own[2] += 1,
                None => {}
            }
        }
        assert_eq!(own, [112, 16, 32], "{hart:?}");
    }
}

/// How many pages each hart's kernel reads alone and writes, counted by hand. Every hart's
/// kernel reads four answers, three votes that are not its own, three round numbers, every
/// reference, 3 * 798 of the twenty real things, and every instance it does not write. H0
/// and H2 each carry an observer and do a step: they write their round number, four votes,
/// their side's instance, their stage's period and bytes, and two codes and page tables of
/// 16 + 19; H1 and H3 carry a member and do no step. H0, the device's hart, writes the three
/// input copies as well.
///
/// And for the program (`records/briefs/133`, decided 4) every hart's kernel reads its own
/// copies of the four answers of the program's ring and of the OS members' three about it,
/// the three votes for it that are not its own, the three round numbers for it that are not
/// its own, and each OS member's reference of the code and page table of each piece of the
/// program it enters, 3 * (16 + 19) for each such piece (`records/briefs/141`, decided 11):
/// 13 + 105 for one piece. It writes its own round number for it and its own four votes, and
/// the code and page table of each piece it enters: the coordinator's on H0, a member's on
/// H1, H2 and H3, and the step's on H2. H2, the step's hart, writes the stage's period, head
/// and body and the value, and reads the three input copies. H0 reads the value's one page,
/// for its send (`records/briefs/141`, decided 4).
#[test]
fn each_hart_s_kernel_reads_and_writes_as_many_pages_as_counted_by_hand() {
    let references = 3 * (4 * (128 + 19) + 6 * (16 + 19));
    let doing = (4 + 3 + 3 + references + 4, 1 + 4 + 1 + 2 + 2 * (16 + 19));
    let none = (4 + 3 + 3 + references + 5, 1 + 4 + (16 + 19));
    let device = (doing.0, doing.1 + 3);
    assert_eq!((doing, none, device), ((2408, 78), (2409, 40), (2408, 81)));
    let piece = 16 + 19;
    let program = |pieces: usize| (4 + 3 + 3 + 3 + 3 * pieces * piece, 1 + 4);
    assert_eq!((program(1), program(2)), ((118, 5), (223, 5)));
    let value = crate::program::paged::VALUE_PAGES;
    let h0 = (
        device.0 + program(1).0 + value,
        device.1 + program(1).1 + piece,
    );
    let h1 = (none.0 + program(1).0, none.1 + program(1).1 + piece);
    let h2 = (
        doing.0 + program(2).0 + 3,
        doing.1 + program(2).1 + 4 + 2 * piece,
    );
    assert_eq!((h0, h1, h2), ((2527, 121), (2527, 80), (2634, 157)));
    for (hart, want) in [
        (Hart::H0, h0),
        (Hart::H1, h1),
        (Hart::H2, h2),
        (Hart::H3, h1),
    ] {
        let kernel = Domain::HartKernel(hart);
        let leaves = || Page::all().map(|page| kernel.leave(page));
        let reads = leaves().filter(|leave| *leave == Leave::Read).count();
        let writes = leaves().filter(|leave| leave.writes()).count();
        assert_eq!((reads, writes), want, "{hart:?}");
    }
}

#[test]
fn no_page_is_writable_to_two_harts_kernels() {
    let mut written = 0;
    for page in Page::all() {
        let kernels = Domain::hart_kernels().filter(|kernel| writes(*kernel, page));
        let count = kernels.count();
        assert!(count <= 1, "{page:?} is writable to {count}");
        written += count;
    }
    assert_eq!(written, 121 + 80 + 157 + 80 + 4 * 32);
}

/// No page is writable to a hart's kernel and a user domain but a stage's bytes, each of the
/// kernel's scope's and the program's stage's body: its hart's kernel fills it and its step
/// writes it.
#[test]
fn no_page_is_writable_to_a_hart_s_kernel_and_a_user_domain_but_a_stage_s_bytes() {
    let mut shared = 0;
    for page in Page::all() {
        for kernel in Domain::hart_kernels() {
            for user in Domain::entered() {
                if !(writes(kernel, page) && writes(user, page)) {
                    continue;
                }
                // Its hart's kernel and its step, alone.
                let its_own = match page.holds() {
                    Holds::Stored(Stored::Stage(doing)) => {
                        kernel == Domain::HartKernel(does(doing)) && user == Domain::Step(doing)
                    }
                    Holds::Program(ProgramStored::Body) => {
                        kernel == Domain::HartKernel(Hart::H2)
                            && user == Domain::Program(crate::program::Piece::Step)
                    }
                    _ => false,
                };
                assert!(its_own, "{kernel:?} and {user:?} both write {page:?}");
                shared += 1;
            }
        }
    }
    assert_eq!(shared, 3, "each stage's bytes once");
}

#[test]
fn each_page_a_hart_s_kernel_writes_is_of_a_thing_protocol_md_names_that_hart_the_writer_of() {
    for hart in Hart::ALL {
        let kernel = Domain::HartKernel(hart);
        let mut written = 0;
        for page in Page::all() {
            let protocol = protocol_writer(page.holds()) == Some(hart);
            assert_eq!(kernel.leave(page).writes(), protocol, "{hart:?} {page:?}");
            written += usize::from(protocol);
        }
        assert!(written >= 30, "{hart:?}");
    }
}

/// The four rows' writes together are every thing `protocol.md` names a hart the one writer
/// of, page for page, and no other.
#[test]
fn the_four_rows_writes_together_are_every_thing_protocol_md_names_a_hart_the_writer_of() {
    let mut written = 0;
    for page in Page::all() {
        let any = Domain::hart_kernels().any(|kernel| kernel.leave(page).writes());
        let named = protocol_writer(page.holds()).is_some();
        assert_eq!(any, named, "{page:?}");
        written += usize::from(any);
    }
    // Rounds 4, votes 16, the sides' instances 2, stages' periods and bytes 4, the three
    // input copies, and the user domains' code and page tables 6 * (16 + 19); and the
    // program's rounds 4, votes 16, its stage's period, head and body 3, its value 1, and its
    // five pieces' code and page tables 5 * (16 + 19).
    assert_eq!(
        written,
        4 + 16 + 2 + 4 + 3 + 6 * (16 + 19) + 4 + 16 + 3 + 1 + 5 * (16 + 19)
    );
}

#[test]
fn a_hart_s_kernel_has_nothing_of_another_hart_s_kernel_nor_of_boot_s() {
    let mut seen = 0;
    for hart in Hart::ALL {
        let me = Domain::HartKernel(hart);
        for page in Page::all() {
            let Some(whose) = kernel_s(page.holds()) else {
                continue;
            };
            assert_eq!(me.leave(page), Leave::None, "{hart:?} {page:?}");
            if whose != Some(me) {
                assert_eq!(me.own(page), None, "{hart:?} {page:?}");
                seen += 1;
            }
        }
    }
    // Boot's code, the page below its stack and its stack of 48; each other hart's kernel's
    // code, page table, page below its stack and stack.
    assert_eq!(seen, 4 * ((128 + 1 + 48) + 3 * (128 + 19 + 1 + 32)));
}
