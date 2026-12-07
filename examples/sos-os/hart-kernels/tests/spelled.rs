//! The kernels' build's rules of spellings, `build/`, each held to the faults it must refuse
//! and to sources it must take: the reading of a source as tokens, the paths a source names,
//! the rule of one hart, the rule of no time of a kernel's own, the rule of nothing made
//! from nothing (`records/briefs/71`, decided 2, 3 and 4), the rule that no stop reaches
//! the console (`records/briefs/101`, decided 3), and the rule of a kernel's assembly text
//! (`records/briefs/106`, item 3). The faults are those a check of the kernels made by hand,
//! written as a file of the kernels' would hold them, and more. Each test reads text it
//! holds itself, and nothing else.

#[path = "../build/assembly.rs"]
mod assembly;
#[path = "../build/console.rs"]
mod console;
#[path = "../build/hart.rs"]
mod hart;
#[path = "../build/nothing.rs"]
mod nothing;
#[path = "../build/paths.rs"]
mod paths;
#[path = "../build/time.rs"]
mod time;
#[path = "../build/tokens.rs"]
mod tokens;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::tokens::{tokens, Token};
    use super::{assembly, console, hart, nothing, paths, time};

    /// The rule of a kernel's assembly text, over `text` as the file `file`, with the names
    /// of the link's numbers of the first code page as the library gives them.
    fn assembly(file: &str, text: &str) -> Result<(), String> {
        let layout = sos_kernel::hart_layout::HartLayout::of().unwrap();
        let page = layout.symbols().map(|(name, _)| name);
        assembly::check(file, &tokens(text), &page)
    }

    /// The rule that no stop reaches the console, over `text` as the file `file`.
    fn console(file: &str, text: &str) -> Result<(), String> {
        console::check(file, &tokens(text))
    }

    /// The rule of one hart, over `text` as the file `file`.
    fn hart(file: &str, text: &str) -> Result<(), String> {
        hart::check(file, &tokens(text))
    }

    /// The rule of no time of a kernel's own, over `text` as the file `file`.
    fn time(file: &str, text: &str) -> Result<(), String> {
        time::check(file, &tokens(text))
    }

    /// The rule of nothing made from nothing, over `text` as the file `file`.
    fn nothing(file: &str, text: &str) -> Result<(), String> {
        nothing::check(file, &tokens(text))
    }

    /// What a file of the kernels' but `handed.rs` holds, as `acts.rs` did and does: it
    /// names of other packages only what the rule of one hart lists, and asks the machine
    /// which hart it is.
    const ACTS: &str = r#"
        //! Which hart: `Hart`, `Own`, `sos_types::Hart::H1`, in a comment, are no names.
        use super::handed::OWN;
        use super::interrupts::{self, Closed, Open};
        use core::fmt;
        use sos_clock::{EdgeAt, Reading};
        use sos_kernel::agreed::{self, Agreement};
        use sos_kernel::first_table::{self, Compared, Enters, Expected};
        use sos_kernel::loaded::{self, Entered};
        use sos_kernel::order::{Acts, Last, TimerRefused};
        use sos_kernel::routine::Whose;
        use sos_kernel::stop::Why;
        use sos_pages::store::{Memory, Stop};

        fn programs(&mut self, _closed: &Closed) -> Result<Entered, Why<'static>> {
            loaded::entered(self.reach, self.own().hart())
        }

        fn references(&mut self, _open: &Open, enters: &Enters) -> Agreement<Stop> {
            let text = "sos_types::Hart::H1 and Own::of";
            match agreed::compared(&Memory::without_device(self.reach), enters) {
                Agreement::Refused => Agreement::Refused,
                other => other,
            }
        }
    "#;

    #[test]
    fn a_name_in_a_comment_or_a_string_is_no_name_and_a_raw_one_is_its_name() {
        let read =
            tokens("a /* Hart /* nested */ Own */ b // Hart\n \"Hart\" r#\"Own\"# r#Hart 'x' 'a c");
        assert_eq!(
            read,
            [
                Token::Name("a"),
                Token::Name("b"),
                Token::Text("Hart"),
                Token::Literal,
                Token::Name("Hart"),
                Token::Literal,
                Token::Lifetime,
                Token::Name("c"),
            ]
        );
        assert_eq!(
            tokens("0..SLICES b'x' br\"y\" 1.5"),
            [
                Token::Literal,
                Token::Mark('.'),
                Token::Mark('.'),
                Token::Name("SLICES"),
                Token::Literal,
                Token::Literal,
                Token::Literal,
            ]
        );
    }

    #[test]
    fn a_path_is_read_whole_through_the_names_its_file_s_uses_bind() {
        let text = "
            use sos_kernel as k;
            use sos_kernel::order::{self, Acts as Done};
            use order::Last;
            fn f() { k::routine::Own::of(x); order::begun(m); Done::own(m); y.order::z; }
            fn g() { ::sos_clock::at::<u64>::f(sos_types::Hart::H0); Last::Wait(w); }
        ";
        let named = paths::named(&tokens(text), &hart::PACKAGES);
        assert_eq!(
            named,
            [
                "sos_kernel",
                "sos_kernel::order",
                "sos_kernel::order::Acts",
                "sos_kernel::order::Last",
                "sos_kernel::routine::Own::of",
                "sos_kernel::order::begun",
                "sos_kernel::order::Acts::own",
                "sos_clock::at::f",
                "sos_types::Hart::H0",
                "sos_kernel::order::Last::Wait",
            ]
        );
    }

    #[test]
    fn a_file_but_handed_rs_that_names_of_other_packages_what_the_rule_lists_builds() {
        assert_eq!(hart("machine/acts.rs", ACTS), Ok(()));
        let handed = "use sos_kernel::routine::{Handed, Own};\n\
                      pub const OWN: Own = match Own::of(crate::HART) { Some(o) => o, None => x };";
        assert_eq!(hart("machine/handed.rs", handed), Ok(()));
        assert_eq!(
            hart(
                "bin/h0.rs",
                "use sos_types::Hart; const HART: Hart = Hart::H0;"
            ),
            Ok(())
        );
    }

    /// The tries of the check of brief 67 that named another hart and built, and more ways
    /// to name a hart, a hart's number, an `Own` or a `Handed`, each refused in any file of
    /// the kernels' but `handed.rs`.
    #[test]
    fn every_way_to_name_a_hart_a_number_an_own_or_a_handed_outside_handed_rs_is_refused() {
        let tries = [
            // 02 and 11: an alias of `Own` and the constant of the hart that prints the line.
            "const O: Own = match <Own>::of(sos_period::LINE) { Some(o) => o, None => OWN };",
            // 03: the constant of the hart that ends the run.
            "use sos_kernel::stop::{self, Stops, Why}; fn f() { g(stop::ENDS_THE_RUN) }",
            // 05: a seat's hart, through another package.
            "fn f() { g(sos_types::Seat::Member(sos_types::Third::Two).hart()) }",
            // The type, by its name, raw or plain, or by a re-export.
            "use sos_types::Hart;",
            "fn f() { g(r#Hart::H1) }",
            "fn f() { let h = sos_kernel::routine::Handed { trap: 0 }; }",
            // A program's constant, or its import of the type, through the program's root.
            "fn f() { g(crate::machine::x) }",
            "fn f() { g(super::super::y) }",
            // Another hart's number.
            "use sos_kernel::harts::CARRIERS; fn f() { CARRIERS.number(h) }",
            "fn f() { sos_kernel::harts::Number(1) }",
            // A package by another name, a module, or a glob.
            "use sos_kernel as k; fn f() { k::begin::at_edge(h, r) }",
            "extern crate sos_kernel as k;",
            "use sos_kernel::routine::*;",
            "use sos_kernel::stop; fn f() { stop::ENDS_THE_RUN }",
            "use sos_kernel::first_table; fn f() { first_table::FROM_PARTS }",
            // Data that holds every hart: the schedule, the step table, the slices.
            "fn f() { for e in sos_period::schedule() {} }",
            "use sos_parts::tables::STEP_TABLE;",
            "use sos_kernel::loaded::entered_by;",
            "fn f() { sos_kernel::hart_layout::HartLayout::of_hart(h) }",
        ];
        for try_ in tries {
            assert!(hart("machine/acts.rs", try_).is_err(), "{try_}");
        }
        assert!(hart("machine/mod.rs", "use super::HART;").is_err());
        assert!(hart("machine/mod.rs", "fn f() { super::x() }").is_err());
    }

    #[test]
    fn a_reading_is_named_only_by_the_read_of_the_counter_and_no_time_by_any_file() {
        let read = "use sos_clock::Reading;\n\
                    pub fn read() -> Reading { Reading::from_counter(value) }";
        assert_eq!(time("machine/counter.rs", read), Ok(()));
        assert_eq!(time("machine/acts.rs", ACTS), Ok(()));
        let tries = [
            // 32 and 34: a time made from a number, through the library or the clock.
            "fn f() { Reading::from_counter(0) }",
            "use sos_clock as c; fn f() { c::at(r).ends }",
            "fn f() { sos_clock::start_after(r) }",
            "use sos_clock::{EdgeAt, Reading}; fn f() { EdgeAt::NEVER }",
            "use sos_clock::EdgeAt as E; fn f() { E::NEVER }",
            "fn f() { NEVER }",
            "use sos_clock::at;",
            "use sos_clock::*;",
        ];
        for try_ in tries {
            assert!(time("machine/acts.rs", try_).is_err(), "{try_}");
            assert!(time("machine/handed.rs", try_).is_err(), "{try_}");
        }
        assert!(time("machine/counter.rs", "fn f() { sos_clock::start_after(r) }").is_err());
    }

    /// The tries of the check of brief 67 that made a value by `transmute` and built, and
    /// more ways to make a value without its maker, each refused in every file of the
    /// kernels'.
    #[test]
    fn every_way_to_make_a_value_without_its_maker_is_refused_in_every_file() {
        let tries = [
            // 06, 17, 20, 26 and 34.
            "fn f() { unsafe { core::mem::transmute(1u8) } }",
            "use core::mem::transmute as t;",
            "fn f() { unsafe { core::mem::transmute_copy(&x) } }",
            "fn f() { unsafe { core::mem::zeroed() } }",
            "fn f() { core::mem::MaybeUninit::uninit() }",
            "union U { a: u64, b: Closed }",
            "fn f() { let p = &x as *const u64; }",
            "fn f() { let p: *mut u8 = y; }",
            "fn f() { let p = &raw const x; }",
            "fn f() { core::ptr::addr_of!(x) }",
            "fn f() { line.as_ptr().addr() }",
            "fn f() { core::ptr::NonNull::from(&x) }",
            "fn f() { unsafe { p.read_volatile() } }",
            "static mut X: u64 = 0;",
            "extern \"C\" { fn made() -> Closed; }",
            "unsafe extern \"C\" { safe fn made() -> Closed; }",
            "fn f() { unsafe { core::arch::asm!(\"li a0, 0\", out(\"a0\") x) } }",
            "core::arch::global_asm!(\"\");",
        ];
        for file in [
            "machine/acts.rs",
            "machine/handed.rs",
            "bin/h0.rs",
            "machine/wait.rs",
        ] {
            for try_ in tries {
                assert!(nothing(file, try_).is_err(), "{file}: {try_}");
            }
        }
        let naked = "core::arch::naked_asm!(\"ret\")";
        assert!(nothing("machine/acts.rs", naked).is_err());
        assert_eq!(nothing("machine/wait.rs", naked), Ok(()));
        let read = "unsafe { core::arch::asm!(\"rdtime {}\", out(reg) reading) }";
        assert_eq!(nothing("machine/counter.rs", read), Ok(()));
        assert!(nothing("machine/acts.rs", read).is_err());
        assert_eq!(nothing("machine/acts.rs", ACTS), Ok(()));
    }

    /// A pointer made from an address by `invalid` or `invalid_mut` is refused wherever it is
    /// made: called, named by its path, or brought in by a `use`, under its name or another
    /// (`records/briefs/83`, decided 8).
    #[test]
    fn a_pointer_made_by_invalid_is_refused_however_it_is_reached() {
        let tries = [
            "fn f() { let p = core::ptr::invalid::<u64>(8); }",
            "fn f() { let p = core::ptr::invalid_mut::<u64>(8); }",
            "use core::ptr::invalid;",
            "use core::ptr::invalid_mut as made;",
            "use core::ptr::{self, invalid};",
            "use core::ptr::{invalid as made};",
            "fn f() { let make = ptr::invalid; }",
            "fn f() { let p = invalid(8); }",
            "fn f() { let p = invalid::<u64>(8); }",
        ];
        for try_ in tries {
            assert!(nothing("machine/acts.rs", try_).is_err(), "{try_}");
        }
    }

    /// The rule refuses the making and not the name: a local variable, a field or an
    /// argument named `invalid` makes no value and builds (`records/briefs/83`, decided 8).
    #[test]
    fn a_local_variable_named_invalid_makes_nothing_and_builds() {
        let takes = [
            "fn f(x: u64) -> bool { let invalid = x > 7; invalid }",
            "fn f(x: u64) { let invalid = x == 0; if invalid { g(invalid) } }",
            "fn f(invalid: bool) -> bool { !invalid }",
            "fn f(s: S) -> bool { s.invalid }",
        ];
        for take in takes {
            assert_eq!(nothing("machine/acts.rs", take), Ok(()), "{take}");
        }
    }

    /// What the kernel's stop holds, as `stopping.rs` does: the library's stop over a machine
    /// that is no console, and the silent stop. It names no way to the console, and builds.
    const STOPPING: &str = r#"
        //! A hart that stops sends nothing: no `Console`, no `line`, in a comment.
        use super::firmware;
        use super::interrupts::Closed;
        use super::silent::silent;
        use sos_clock::EdgeAt;
        use sos_kernel::stop::{self, Stops, Why};

        pub struct Stopping;

        impl Stops for Stopping {
            type Closed = Closed;
            fn set_timer(&mut self, closed: &Closed, at: EdgeAt) {
                let _ = firmware::timer_set(closed, at);
            }
            fn shut_down(&mut self, _closed: &Closed) {
                firmware::end();
            }
        }

        pub fn stop(closed: Closed, why: Why) -> ! {
            let (closed, registers) = stop::stop_hart(&mut Stopping, closed, why).parts();
            silent(closed, registers)
        }
    "#;

    /// Every way a stop could reach the console, written as a file of the kernels' but the
    /// send's and the console's own would: a line written before the stop, the console
    /// named, the send's way out, the program's call that writes, and the first code page's
    /// routine that calls the firmware. Each is refused in the stop's file and the panic's;
    /// the send's file and the console's own name them and build.
    #[test]
    fn only_the_send_and_the_console_s_own_files_name_a_way_to_the_console() {
        assert_eq!(console("machine/stopping.rs", STOPPING), Ok(()));
        assert_eq!(console("machine/acts.rs", ACTS), Ok(()));
        let ways = [
            "use super::program::Console; fn f() { let _ = writeln!(Console::new(), \"x\"); }",
            "fn f() { let mut c = super::program::Console::new(); }",
            "use sos_kernel::send::{self, Lines}; fn f(o: Out) { send::send_asking(m, o, &mut w) }",
            "use sos_machine::program::Program; fn f() { unsafe { K::write(4, at) }; }",
            "use super::program::Kernel; fn f() { let _ = Kernel; }",
            "use super::firmware; fn f() { unsafe { firmware::line(4, at) }; }",
            "use super::firmware::{self, line}; fn f() {}",
            "fn f() { let _ = sos_machine::console::Console::<K>::new(); }",
            "use super::program::RowCall; fn f() { let _ = RowCall::new(); }",
            "use sos_kernel::send::{self, Screen}; fn f(o: Out) { send::send_asking(m, o, &mut Screen(c)) }",
            "fn f() { let _ = sos_machine::screen::Call::<K>::new(); }",
        ];
        for file in [
            "machine/stopping.rs",
            "machine/panic.rs",
            "machine/begun.rs",
        ] {
            for way in ways {
                assert!(console(file, way).is_err(), "{file}: {way}");
            }
        }
        for file in console::MAY_WRITE {
            for way in ways {
                assert_eq!(console(file, way), Ok(()), "{file}: {way}");
            }
        }
    }

    /// The read of the console is a way to it too (`records/briefs/113`): the first code
    /// page's routine that calls the firmware to read, the program's call that reads, the
    /// library's way in over it and this kernel's name for that way in are each refused in
    /// the stop's file, the panic's and the begun kernel's; the files that make the way in
    /// and the drain's, which reads by it, name them and build.
    #[test]
    fn only_the_drain_and_the_console_s_own_files_name_the_read_of_the_console() {
        let ways = [
            "use super::firmware; fn f(b: &mut [u8; 16]) { unsafe { firmware::typed(16, at, b) }; }",
            "use super::firmware::{self, typed}; fn f() {}",
            "use sos_machine::program::Reads; fn f(b: &mut [u8; 16]) { unsafe { K::read(16, at, b) }; }",
            "fn f() { let _ = sos_machine::typed::Typed::<K>::new(); }",
            "use super::program::TypedCall; fn f() { let _ = TypedCall::new(); }",
        ];
        for file in [
            "machine/stopping.rs",
            "machine/panic.rs",
            "machine/begun.rs",
        ] {
            for way in ways {
                assert!(console(file, way).is_err(), "{file}: {way}");
            }
        }
        for file in console::MAY_WRITE {
            for way in ways {
                assert_eq!(console(file, way), Ok(()), "{file}: {way}");
            }
        }
    }

    /// The drain's file names the store over the pages with the firmware's read as its way
    /// in, and the library's way in, and builds by the rule of one hart.
    #[test]
    fn the_drain_s_file_names_the_store_with_the_firmware_s_read_and_builds() {
        let drain = "use super::program::TypedCall;\n\
                     use sos_kernel::drain;\n\
                     use sos_pages::store::Memory;\n\
                     fn f(r: &mut Reach, leave: In) { \
                     drain::drain(&mut Memory::reading(r, TypedCall::new()), leave) }\n\
                     type T = sos_machine::typed::Typed<Kernel>;\n\
                     use sos_machine::program::Reads;";
        assert_eq!(hart("machine/acts.rs", drain), Ok(()));
    }

    /// A naked function lies in a section of the first code page, which `hart.ld` places
    /// in that page and boot's build reads byte for byte, so none makes a value of bits past
    /// the page, as one of my tries did: an edge at 0, from a routine of `firmware.rs`'s.
    #[test]
    fn a_naked_function_lies_only_in_a_section_of_the_first_code_page() {
        let timer = "#[unsafe(naked)]\n#[unsafe(link_section = \".text.timer\")]\n\
                     extern \"C\" fn timer(at: EdgeAt) -> Answer {\n\
                     core::arch::naked_asm!(\"ecall\", \"ret\")\n}";
        assert_eq!(nothing("machine/firmware.rs", timer), Ok(()));
        // The read's routine, at the read's place (`records/briefs/113`).
        let read = timer.replace(".text.timer", ".text.read");
        assert_eq!(nothing("machine/firmware.rs", &read), Ok(()));
        let past_the_page = [
            "#[unsafe(naked)]\nextern \"C\" fn zero() -> EdgeAt {\n\
             core::arch::naked_asm!(\"li a0, 0\", \"ret\")\n}",
            "#[unsafe(naked)]\n#[unsafe(link_section = \".text.zero\")]\n\
             extern \"C\" fn zero() -> EdgeAt {\n core::arch::naked_asm!(\"li a0, 0\", \"ret\")\n}",
            "#[unsafe(naked)]\n#[unsafe(link_section = \".text.at_trap\")]\n\
             extern \"C\" fn zero() -> EdgeAt {\n core::arch::naked_asm!(\"li a0, 0\", \"ret\")\n}",
            "#[unsafe(naked)]\nextern \"C\" fn timer() {}\n\
             #[unsafe(link_section = \".text.timer\")]\nfn other() {}",
        ];
        for try_ in past_the_page {
            assert!(nothing("machine/firmware.rs", try_).is_err(), "{try_}");
        }
    }

    /// The kernel's read of the counter, as `counter.rs` holds it.
    const COUNTER: &str = r#"
        use sos_clock::Reading;
        pub fn read() -> Reading {
            let reading: u64;
            unsafe { core::arch::asm!("rdtime {}", out(reg) reading, options(nomem, nostack)) }
            Reading::from_counter(reading)
        }
    "#;

    /// The wait, as `wait.rs` holds it: a naked function in a section of the first code page,
    /// with its convention, its section's name and its assembly text.
    const WAIT: &str = r#"
        #[unsafe(naked)]
        #[unsafe(link_section = ".text.wait")]
        extern "C" fn for_the_edge() -> ! {
            core::arch::naked_asm!(
                ".option push",
                ".option norvc",
                "li t0, {ordinary}",
                "csrw stvec, t0",
                "csrsi sstatus, {interrupts}",
                "1:",
                "wfi",
                "j 1b",
                ".option pop",
                ordinary = const HANDED.ordinary,
                interrupts = const SIE,
            )
        }
    "#;

    /// The reader's variant of step 3's check (`records/briefs/102-handback.md`, part 3):
    /// assembly in the counter's file that calls the write's place by the link's symbol. It
    /// built, and H0 wrote at every read of the counter. The rule refuses it, by the
    /// instruction and by the name, and takes the file as it is.
    #[test]
    fn the_counter_s_file_holds_its_one_instruction_and_names_no_place_of_the_first_code_page() {
        assert_eq!(assembly("machine/counter.rs", COUNTER), Ok(()));
        let calls = COUNTER.replace("\"rdtime {}\",", "\"rdtime {}\", \"call kernel_line\",");
        let refused = assembly("machine/counter.rs", &calls).unwrap_err();
        assert!(refused.contains("kernel_line"), "{refused}");
        let jumps = COUNTER.replace(
            "\"rdtime {}\",",
            "\"rdtime {}\", \"li t0, 0x80200780\", \"jalr t0\",",
        );
        let refused = assembly("machine/counter.rs", &jumps).unwrap_err();
        assert!(refused.contains("`li`"), "{refused}");
        let one_string = COUNTER.replace("\"rdtime {}\"", "\"rdtime {}\\n call {}\"");
        assert!(assembly("machine/counter.rs", &one_string).is_err());
        let after_a_label = COUNTER.replace("\"rdtime {}\"", "\"rdtime {}; 2: jal ra, 2b\"");
        assert!(assembly("machine/counter.rs", &after_a_label).is_err());
    }

    /// Only a word before a colon is a label: text of more than one word there is a
    /// statement, held by its first word, whatever follows the colon
    /// (`records/briefs/111-handback.md`, break 12).
    #[test]
    fn text_of_more_than_one_word_before_a_colon_is_held_by_its_first_word() {
        let labelled = COUNTER.replace("\"rdtime {}\"", "\"1: rdtime {}\"");
        assert_eq!(assembly("machine/counter.rs", &labelled), Ok(()));
        for spelled in ["\"jalr t0: rdtime {}\"", "\"call kernel_x, a: rdtime {}\""] {
            let words = COUNTER.replace("\"rdtime {}\"", spelled);
            let refused = assembly("machine/counter.rs", &words).unwrap_err();
            let first = spelled.trim_start_matches('"').split(' ').next().unwrap();
            assert!(refused.contains(&format!("holds `{first}`")), "{refused}");
        }
    }

    /// A string in the brackets of a macro that is not one of the rule's is no assembly text,
    /// even where its words are the file's own instructions: in a file that holds assembly it
    /// is refused (`records/briefs/111-handback.md`, break 13).
    #[test]
    fn a_string_in_the_brackets_of_another_macro_is_not_taken_as_assembly() {
        for other in ["concat!(\"rdtime\")", "format_args!(\"rdtime {}\", 1)"] {
            let text = COUNTER.replace(
                "Reading::from_counter(reading)",
                &format!("let _ = {other}; Reading::from_counter(reading)"),
            );
            let refused = assembly("machine/counter.rs", &text).unwrap_err();
            assert!(
                refused.contains("that is no assembly text"),
                "{other}: {refused}"
            );
        }
    }

    /// Each file that may hold assembly holds only the instructions it lists: the timer's
    /// flag's file is one `csrr`, and the wait holds no call; the wait as it is builds.
    #[test]
    fn each_file_holds_only_the_instructions_it_lists() {
        assert_eq!(assembly("machine/wait.rs", WAIT), Ok(()));
        let fired = "fn sip() -> u64 { let v: u64; unsafe { core::arch::asm!(\"csrr {}, sip\", \
                     out(reg) v) } v }";
        assert_eq!(assembly("machine/fired.rs", fired), Ok(()));
        for more in [
            "\"jalr t0\",",
            "\"ecall\",",
            "\".word 0x10500073\",",
            "\"sret\",",
        ] {
            let fired = fired.replace("\"csrr {}, sip\",", &format!("\"csrr {{}}, sip\", {more}"));
            assert!(assembly("machine/fired.rs", &fired).is_err(), "{more}");
        }
        let calls = WAIT.replace("\"wfi\",", "\"call {line}\",");
        assert!(assembly("machine/wait.rs", &calls).is_err());
    }

    /// No string of any file names a place of the first code page, but a label a routine of
    /// the page lays or goes to, in the file that lists it: in a foreign function's name, in a
    /// file that holds no assembly, or in another routine's file.
    #[test]
    fn no_string_names_a_place_of_the_first_code_page_but_the_page_s_own_labels() {
        let ways = [
            "unsafe extern \"C\" { #[link_name = \"kernel_line\"] fn w(len: usize); }",
            "fn f() { let _ = \"kernel_end\"; }",
            "fn f() { let _ = \"call kernel_silent\"; }",
            "fn f() { let _ = \"j routine_stop\"; }",
            "fn f() { let _ = \"j kernel_trap_stop\"; }",
        ];
        for file in ["machine/begun.rs", "machine/acts.rs", "bin/h1.rs"] {
            for way in ways {
                assert!(assembly(file, way).is_err(), "{file}: {way}");
            }
        }
        let jump = "fn f() { core::arch::naked_asm!(\"j kernel_trap_stop\") }";
        assert!(assembly("machine/wait.rs", jump).is_err());
        let afresh = "fn f() { sos_machine::with_entry_list!([\"li t0, 0\"], \
                      [\"call {at}\", \"j kernel_trap_stop\"]) }";
        assert_eq!(assembly("machine/afresh.rs", afresh), Ok(()));
    }

    /// A macro that takes or makes assembly text is named only in the files that may name it:
    /// the library for the machine's macros among them, which a kernel's file could otherwise
    /// hand any text; and in a file that holds assembly, a string that is no assembly text, as
    /// one handed to the language's macro under another name, is refused.
    #[test]
    fn assembly_is_handed_to_its_macros_only_in_the_files_that_may_name_them() {
        let ways = [
            "fn f() { unsafe { core::arch::asm!(\"rdtime {}\", out(reg) x) } }",
            "use core::arch::asm as a;",
            "#[unsafe(naked)] extern \"C\" fn f() { sos_machine::with_entry_list!([], []) }",
            "use sos_machine::{no_stack_stop, silent_stop};",
            "core::arch::global_asm!(\"\");",
        ];
        for way in ways {
            assert!(assembly("machine/begun.rs", way).is_err(), "{way}");
        }
        let renamed = "use core::arch::asm as a; fn read() { unsafe { a!(\"rdtime {}\", \
                       \"jal ra, kernel_line\", out(reg) x) } }";
        assert!(assembly("machine/counter.rs", renamed).is_err());
        let renamed = "use core::arch::asm as a; fn read() { unsafe { a!(\"call {}\", sym f) } }";
        assert!(assembly("machine/counter.rs", renamed).is_err());
    }
}
