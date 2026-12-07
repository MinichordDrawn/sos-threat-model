//! Tests of the seven words the way into user mode is handed: each is the register of its
//! own name, each is laid in the register the first code page as designed reads it from,
//! and that register is the one its place in the way in's type gives it.

use super::*;
use crate::first_page::{self, Is, Part};
use crate::harts::CARRIERS;
use crate::hypervisor::Hypervisor;
use crate::instruction::{Csr, CsrOp, Instruction, Set, Source};
use crate::mode::User;
use crate::routine::Handed;
use crate::way_in::Registers;
use sos_types::Hart;

#[test]
fn each_word_an_admission_gives_is_the_register_of_its_own_name_for_every_user_domain() {
    for user in User::all() {
        let registers = Registers::of(user).unwrap();
        let admitted = Admitted { registers };
        assert_eq!(admitted.satp().get(), registers.satp(), "{user:?}");
        assert_eq!(admitted.status().get(), registers.status(), "{user:?}");
        assert_eq!(
            admitted.counteren().get(),
            registers.counteren(),
            "{user:?}"
        );
        assert_eq!(admitted.envcfg().get(), registers.envcfg(), "{user:?}");
        assert_eq!(admitted.begin_at().get(), registers.begin_at(), "{user:?}");
        assert_eq!(
            admitted.stack_top().get(),
            registers.stack_top(),
            "{user:?}"
        );
        assert_eq!(admitted.hstatus().get(), registers.hstatus(), "{user:?}");
    }
}

/// The register the first code page's way in, as designed, reads `csr` from, of what it was
/// handed, by every kernel's page: `None` if it reads it from none, or from two. A write
/// from `t0` is of a number of the page's own, as every entry writes its own table's word
/// and the one list, and not of what the way in was handed.
fn read_from(csr: Csr) -> Option<Register> {
    let mut found = None;
    for hart in Hart::ALL {
        let handed = Handed::of(&CARRIERS, hart).unwrap();
        for step in first_page::page(&handed, Hypervisor::Present) {
            let Is::Instruction(Instruction::Csr {
                csr: written,
                op: CsrOp::Write,
                source: Source::Register(from),
                ..
            }) = step.is
            else {
                continue;
            };
            if step.part == Part::WayIn && written == csr && from != Register::T0 {
                match found {
                    None => found = Some(from),
                    Some(was) if was == from => {}
                    Some(_) => return None,
                }
            }
        }
    }
    found
}

/// The register the first code page's way in, as designed, copies the stack pointer from.
fn stack_from() -> Option<Register> {
    let handed = Handed::of(&CARRIERS, Hart::H1).unwrap();
    first_page::page(&handed, Hypervisor::Present).find_map(|step| match step.is {
        Is::Instruction(Instruction::Set {
            rd: Register::SP,
            how: Set::AddNumber(from, 0),
        }) if step.part == Part::WayIn => Some(from),
        _ => None,
    })
}

#[test]
fn each_word_is_laid_in_the_register_the_first_code_page_reads_it_from() {
    assert_eq!(read_from(Csr::SATP), Some(Satp::REGISTER));
    assert_eq!(read_from(Csr::SSTATUS), Some(Status::REGISTER));
    assert_eq!(read_from(Csr::SCOUNTEREN), Some(Counteren::REGISTER));
    assert_eq!(read_from(Csr::SENVCFG), Some(Envcfg::REGISTER));
    assert_eq!(read_from(Csr::SEPC), Some(BeginAt::REGISTER));
    assert_eq!(stack_from(), Some(StackTop::REGISTER));
    assert_eq!(read_from(Csr::HSTATUS), Some(Hstatus::REGISTER));
}

/// The way in with its words named by the registers the C convention gives their places:
/// never called, its type alone is held to [`WayIn`].
extern "C" fn by_place(
    _a0: Satp,
    _a1: Status,
    _a2: Counteren,
    _a3: Envcfg,
    _a4: BeginAt,
    _a5: StackTop,
    _a6: Hstatus,
) -> ! {
    unreachable!("held for its type alone")
}

#[test]
fn each_word_s_place_in_the_way_in_s_type_is_the_register_it_says() {
    let _: WayIn = by_place;
    let said = [
        Satp::REGISTER,
        Status::REGISTER,
        Counteren::REGISTER,
        Envcfg::REGISTER,
        BeginAt::REGISTER,
        StackTop::REGISTER,
        Hstatus::REGISTER,
    ];
    let places = [
        Register::A0,
        Register::A1,
        Register::A2,
        Register::A3,
        Register::A4,
        Register::A5,
        Register::A6,
    ];
    assert_eq!(said, places);
}
