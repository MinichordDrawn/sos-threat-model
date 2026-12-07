//! The orders of writes the page gives more than one piece, each written once.
//! `protocol.md`, "One period": "Copies of an answer or a vote are written in the order
//! H0, H1, H2, H3. Every copy of a slot writes its bytes first and then its label." And the
//! copy of one instance's slot into another's, read once and written bytes then label,
//! which a member's second look makes. Repair writes a slot by [`slot`] from the copy its
//! rule was handed, which it read already.

use crate::run::Running;
use crate::store::write;
use crate::wanted::Take;
use crate::{read, Store};
use sos_parts::map::Name;
use sos_parts::tables::Row;
use sos_types::{Hart, Instance, SlotId, LABEL_LEN};

/// Writes slot `slot` of `instance` of `row`'s part as the piece `running` is: `bytes`
/// first, then `label`.
pub(crate) fn slot<S: Store>(
    store: &mut S,
    running: &Running,
    (row, instance, slot): (Row, Instance, SlotId),
    bytes: &[u8],
    label: &[u8; LABEL_LEN],
) -> Result<(), S::Stop> {
    write(
        store,
        running,
        Name::Bytes {
            row,
            instance,
            slot,
        },
        bytes,
    )?;
    write(
        store,
        running,
        Name::Label {
            row,
            instance,
            slot,
        },
        label,
    )
}

/// Copies slot `slot` of `from`'s instance of `row`'s part into the same slot of `to`'s,
/// as the piece `running` is: the source's label and bytes copied out, then written bytes
/// first and the label second, both as stored. A source not there is not copied: nothing
/// is written.
pub(crate) fn copy_slot<S: Store>(
    store: &mut S,
    running: &Running,
    (row, slot): (Row, SlotId),
    from: Instance,
    to: Instance,
) -> Result<(), S::Stop> {
    let source = read::slot(store, (row, from, slot), Take::Whole)?;
    let Some((label, bytes)) = source.there() else {
        return Ok(());
    };
    self::slot(store, running, (row, to, slot), bytes, label)
}

/// The hart whose copy [`to_each_hart`] writes last: the last of `Hart::ALL`. A look reads
/// its own answer's copy for this hart to know whether it was made whole in this period.
pub(crate) const LAST: Hart = {
    let [.., last] = Hart::ALL;
    last
};

/// Writes `bytes` as the piece `running` is to each hart's copy, `copy` naming the place
/// of each, in the order H0, H1, H2, H3.
pub(crate) fn to_each_hart<S: Store>(
    store: &mut S,
    running: &Running,
    copy: impl Fn(Hart) -> Name,
    bytes: &[u8],
) -> Result<(), S::Stop> {
    for hart in Hart::ALL {
        write(store, running, copy(hart), bytes)?;
    }
    Ok(())
}
