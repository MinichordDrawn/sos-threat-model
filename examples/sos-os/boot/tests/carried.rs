//! Boot's build's hold of every image to its own clock, `build/carried.rs`, held to the
//! images it must refuse and to those it must lay (`records/briefs/103`, decided 4;
//! `records/briefs/110-handback.md`, break 18): an image built with another clock is the one
//! thing that compare stops, and a build of matched images never shows it. Each test hands
//! it an ELF file made here, byte by byte, as the linker lays one, and nothing else.

#[path = "../build/carried.rs"]
mod carried;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::carried::{asked, flat, Own};
    use sos_clock::{Lengths, CARRIED, OPTIMISED, UNOPTIMISED};

    /// Where the image's one loaded section is loaded.
    const AT: u64 = 0x8020_0000;

    /// The bytes of the image's one loaded section.
    const CODE: [u8; 8] = [0x13, 0, 0, 0, 0x6F, 0, 0, 0];

    /// An ELF file of 64 bits, little-endian, for RISC-V, as the linker lays one: the header,
    /// the code, a table of symbols, one absolute global symbol for each of `symbols`, and its
    /// names; then the table of sections: the empty one, the code, loaded at [`AT`], the
    /// symbols and their names.
    fn elf(symbols: &[(&str, u64)]) -> Vec<u8> {
        let mut file = vec![0_u8; 64];
        file[..4].copy_from_slice(&[0x7F, b'E', b'L', b'F']);
        file[4] = 2;
        file[5] = 1;
        file[6] = 1;
        file[16..18].copy_from_slice(&2_u16.to_le_bytes());
        file[18..20].copy_from_slice(&0xF3_u16.to_le_bytes());
        let long = |bytes: &[u8]| u64::try_from(bytes.len()).unwrap();
        let code_at = long(&file);
        file.extend_from_slice(&CODE);
        let mut names = vec![0_u8];
        let mut table = vec![0_u8; 24];
        for (name, value) in symbols {
            let at = u32::try_from(names.len()).unwrap();
            names.extend_from_slice(name.as_bytes());
            names.push(0);
            table.extend_from_slice(&at.to_le_bytes());
            table.push(1 << 4);
            table.push(0);
            table.extend_from_slice(&0xFFF1_u16.to_le_bytes());
            table.extend_from_slice(&value.to_le_bytes());
            table.extend_from_slice(&0_u64.to_le_bytes());
        }
        let table_at = long(&file);
        file.extend_from_slice(&table);
        let names_at = long(&file);
        file.extend_from_slice(&names);
        while !file.len().is_multiple_of(8) {
            file.push(0);
        }
        let sections_at = long(&file);
        // Each section's kind, flags, address, offset, size and link.
        let sections = [
            (0_u32, 0_u64, 0_u64, 0_u64, 0_u64, 0_u32),
            (1, 2 | 4, AT, code_at, long(&CODE), 0),
            (2, 0, 0, table_at, long(&table), 3),
            (3, 0, 0, names_at, long(&names), 0),
        ];
        for (kind, flags, address, offset, size, link) in sections {
            file.extend_from_slice(&0_u32.to_le_bytes());
            file.extend_from_slice(&kind.to_le_bytes());
            file.extend_from_slice(&flags.to_le_bytes());
            file.extend_from_slice(&address.to_le_bytes());
            file.extend_from_slice(&offset.to_le_bytes());
            file.extend_from_slice(&size.to_le_bytes());
            file.extend_from_slice(&link.to_le_bytes());
            file.extend_from_slice(&[0; 20]);
        }
        file[0x28..0x30].copy_from_slice(&sections_at.to_le_bytes());
        file[0x34..0x36].copy_from_slice(&64_u16.to_le_bytes());
        file[0x3A..0x3C].copy_from_slice(&64_u16.to_le_bytes());
        file[0x3C..0x3E].copy_from_slice(&4_u16.to_le_bytes());
        file
    }

    /// An image's file that carries `lengths`, each by its symbol's name.
    fn carrying(lengths: &Lengths) -> Vec<u8> {
        elf(&lengths.by_name())
    }

    /// Boot's own clock: the optimised build's lengths, the variable unset.
    fn own() -> Own<'static> {
        Own {
            lengths: OPTIMISED.lengths(),
            set: None,
        }
    }

    #[test]
    fn an_image_that_carries_boot_s_own_lengths_is_laid_as_its_loaded_bytes() {
        let laid = flat("h2", "hart-kernels", &carrying(&own().lengths), own());
        assert_eq!(laid, Ok(CODE.to_vec()));
    }

    /// Every length of another clock, each one count off, the other build's lengths, and the
    /// lengths of a period asked for otherwise: each is refused, saying both clocks.
    #[test]
    fn an_image_that_carries_any_other_lengths_is_refused_saying_both() {
        let ours = own().lengths;
        let mut others = vec![UNOPTIMISED.lengths()];
        for (name, _) in ours.by_name() {
            let off = Lengths::carried(|asked| {
                let value = ours.by_name().iter().find(|(n, _)| *n == asked)?.1;
                Some(if asked == name { value + 1 } else { value })
            })
            .unwrap();
            others.push(off);
        }
        assert_eq!(others.len(), 1 + CARRIED.len());
        for other in others {
            let refused = flat("h2", "hart-kernels", &carrying(&other), own()).unwrap_err();
            assert_eq!(
                refused,
                format!(
                    "the image of h2, built by `cargo hart-kernels`, holds a clock of lengths \
                     {other:?}, and this build of boot's clock, for SOS_PERIOD unset, which is \
                     the preset cautious, is of lengths {ours:?}: the image's clock is not \
                     boot's"
                )
            );
        }
    }

    #[test]
    fn an_image_that_carries_no_lengths_or_is_no_elf_file_is_refused() {
        let mut most = own().lengths.by_name().to_vec();
        most.pop();
        let refused = flat("step-a", "user", &elf(&most), own()).unwrap_err();
        assert_eq!(
            refused,
            "the image of step-a, built by `cargo user`, carries no lengths of a clock"
        );
        let refused = flat("step-a", "user", b"no file of the machine's", own()).unwrap_err();
        assert_eq!(
            refused,
            "the image of step-a, built by `cargo user`, is no ELF file of the machine's"
        );
    }

    /// The words name what the variable was: unset is said as unset, which is the cautious
    /// preset, and a text set as itself, never the one as the other
    /// (`records/briefs/110-handback.md`, part 3).
    #[test]
    fn the_refusal_says_what_the_variable_was_set_to_or_that_it_was_unset() {
        assert_eq!(
            asked(None),
            "SOS_PERIOD unset, which is the preset cautious"
        );
        assert_eq!(asked(Some("cautious")), "SOS_PERIOD \"cautious\"");
        assert_eq!(asked(Some("1000")), "SOS_PERIOD \"1000\"");
        let set = Own {
            set: Some("1000"),
            ..own()
        };
        let refused =
            flat("h0", "hart-kernels", &carrying(&UNOPTIMISED.lengths()), set).unwrap_err();
        assert!(
            refused.contains(", for SOS_PERIOD \"1000\", is of lengths"),
            "{refused}"
        );
    }
}
