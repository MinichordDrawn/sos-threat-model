//! The emulator's own way to stop the machine, read and write its memory and let it go on:
//! the remote protocol of its debug stub, as plain logic. Only what this program says is
//! here: a packet framed with its checksum, a reply taken from what the stub sent, bytes
//! as hex and back, and the few commands the program sends.
//!
//! A packet is `$`, its body, `#` and two hex digits of the body's sum. The stub
//! acknowledges each packet with a `+`, which is skipped before a reply; the program
//! acknowledges each reply the same way.

use crate::failure::Failure;

/// The digits of hex, in order.
const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// How many bytes a register's reply gives: one word of the machine.
const WORD: usize = 8;

/// The sum of a body's bytes, as the protocol counts it: modulo 256.
fn sum(body: &[u8]) -> u8 {
    body.iter().fold(0_u8, |all, byte| all.wrapping_add(*byte))
}

/// A body framed as a packet.
pub fn packet(body: &str) -> Vec<u8> {
    let mut framed = Vec::with_capacity(body.len().saturating_add(4));
    framed.push(b'$');
    framed.extend_from_slice(body.as_bytes());
    framed.push(b'#');
    framed.extend_from_slice(hex(&[sum(body.as_bytes())]).as_bytes());
    framed
}

/// The body of the first whole reply in `buffer`, taken out of it with everything before
/// it; `None` while no whole reply is there. A reply whose checksum is not its body's sum
/// is a failure, never passed over.
pub fn take(buffer: &mut Vec<u8>) -> Option<Result<Vec<u8>, Failure>> {
    let start = buffer.iter().position(|byte| *byte == b'$')?;
    let hash = start.checked_add(buffer.get(start..)?.iter().position(|byte| *byte == b'#')?)?;
    let end = hash.checked_add(3)?;
    let checksum = buffer.get(hash.checked_add(1)?..end)?;
    let body = buffer.get(start.checked_add(1)?..hash)?.to_vec();
    let said = unhex(checksum).and_then(|digits| digits.first().copied());
    buffer.drain(..end);
    Some(match said {
        Some(said) if said == sum(&body) => Ok(body),
        _ => Err(Failure::Stub(format!(
            "a reply whose checksum is not its sum: {}",
            String::from_utf8_lossy(&body)
        ))),
    })
}

/// Bytes as hex, two digits each.
pub fn hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().saturating_mul(2));
    for byte in bytes {
        for digit in [byte >> 4, byte & 0x0f] {
            if let Some(shown) = DIGITS.get(usize::from(digit)) {
                text.push(char::from(*shown));
            }
        }
    }
    text
}

/// The value of one hex digit, or `None`.
fn digit(byte: u8) -> Option<u8> {
    char::from(byte)
        .to_digit(16)
        .and_then(|value| u8::try_from(value).ok())
}

/// Hex back to bytes, or `None` if it is not an even run of hex digits.
pub fn unhex(text: &[u8]) -> Option<Vec<u8>> {
    let pairs = text.chunks(2);
    let mut bytes = Vec::with_capacity(pairs.len());
    for pair in pairs {
        let [high, low] = pair else { return None };
        bytes.push((digit(*high)? << 4) | digit(*low)?);
    }
    Some(bytes)
}

/// The command that reads `length` bytes from `at`.
pub fn read(at: usize, length: usize) -> String {
    format!("m{at:x},{length:x}")
}

/// The command that writes `bytes` at `at`.
pub fn write(at: usize, bytes: &[u8]) -> String {
    format!("M{at:x},{:x}:{}", bytes.len(), hex(bytes))
}

/// A register's value from its reply, which gives its bytes in the machine's order, the
/// lowest first; `None` if it is not a word.
pub fn word(reply: &[u8]) -> Option<u64> {
    let bytes: [u8; WORD] = unhex(reply)?.try_into().ok()?;
    Some(u64::from_le_bytes(bytes))
}

/// Every register a reply of `g` gives, in its order, each a word, lowest byte first; `None`
/// if it is not whole words.
pub fn words(reply: &[u8]) -> Option<Vec<u64>> {
    let bytes = unhex(reply)?;
    let (words, rest) = bytes.as_chunks::<WORD>();
    rest.is_empty()
        .then(|| words.iter().map(|word| u64::from_le_bytes(*word)).collect())
}

/// Whether a reply says the machine has stopped: a stop reply begins `T` or `S`.
pub fn is_stop(reply: &[u8]) -> bool {
    matches!(reply.first(), Some(b'T' | b'S'))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    #[test]
    fn a_packet_is_its_body_framed_with_the_body_s_sum_in_two_hex_digits() {
        assert_eq!(packet("g"), b"$g#67".to_vec());
        assert_eq!(packet("qSupported"), b"$qSupported#37".to_vec());
        assert_eq!(packet(""), b"$#00".to_vec());
    }

    #[test]
    fn a_reply_is_taken_whole_with_acknowledgements_before_it_skipped() {
        let mut buffer = b"+$OK#9a$T05#b9".to_vec();
        assert_eq!(take(&mut buffer), Some(Ok(b"OK".to_vec())));
        assert_eq!(buffer, b"$T05#b9".to_vec());
        assert_eq!(take(&mut buffer), Some(Ok(b"T05".to_vec())));
        assert!(buffer.is_empty());
        assert_eq!(take(&mut buffer), None);
    }

    #[test]
    fn a_reply_not_yet_whole_is_left_where_it_is() {
        for part in [&b"$O"[..], b"$OK", b"$OK#", b"$OK#9"] {
            let mut buffer = part.to_vec();
            assert_eq!(take(&mut buffer), None, "{part:?}");
            assert_eq!(buffer, part.to_vec());
        }
    }

    #[test]
    fn a_reply_whose_sum_is_wrong_is_a_failure() {
        let mut buffer = b"$OK#9b".to_vec();
        assert!(matches!(take(&mut buffer), Some(Err(_))));
        let mut buffer = b"$OK#zz".to_vec();
        assert!(matches!(take(&mut buffer), Some(Err(_))));
    }

    #[test]
    fn bytes_go_to_hex_and_back() {
        let bytes = [0x00, 0x01, 0xa5, 0xff, 0x7e];
        assert_eq!(hex(&bytes), "0001a5ff7e");
        assert_eq!(unhex(b"0001a5ff7e"), Some(bytes.to_vec()));
        assert_eq!(unhex(b"0001A5FF7E"), Some(bytes.to_vec()));
        assert_eq!(unhex(b"abc"), None);
        assert_eq!(unhex(b"zz"), None);
        assert_eq!(unhex(b""), Some(Vec::new()));
    }

    #[test]
    fn a_read_and_a_write_name_the_address_and_the_length_in_hex() {
        assert_eq!(read(0x8420_3000, 0x1000), "m84203000,1000");
        assert_eq!(write(0x8420_3018, &[0xa5, 0x01]), "M84203018,2:a501");
    }

    #[test]
    fn a_register_s_reply_is_read_lowest_byte_first() {
        assert_eq!(word(b"9803208000000000"), Some(0x8020_0398));
        assert_eq!(word(b"98032080"), None);
        assert_eq!(word(b"E01"), None);
    }

    #[test]
    fn a_reply_of_every_register_is_read_a_word_at_a_time_lowest_byte_first() {
        assert_eq!(
            words(b"00000000000000009803208000000000"),
            Some(vec![0, 0x8020_0398])
        );
        assert_eq!(words(b""), Some(vec![]));
        assert_eq!(words(b"980320800000"), None);
        assert_eq!(words(b"zz"), None);
    }

    #[test]
    fn a_stop_reply_begins_t_or_s() {
        assert!(is_stop(b"T02thread:p01.01;"));
        assert!(is_stop(b"S05"));
        assert!(!is_stop(b"OK"));
        assert!(!is_stop(b""));
    }
}
