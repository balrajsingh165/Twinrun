//! EBCDIC code page conversion driven by generated lookup tables.
//! Each supported page is a bijection between 256 bytes and 256 characters.

mod tables;

use crate::digits::{BYTE_VALUES, lookup};
use crate::error::DecodeError;

/// Byte for each Latin-1 character of a code page, or `None` when absent.
/// Indexed by code point, it makes encoding one load per character.
type ReverseTable = [Option<u8>; BYTE_VALUES];

/// Reverse table for code page 037, derived from its forward table.
/// Computed at compile time so the two directions cannot drift apart.
static REVERSE_CP037: ReverseTable = invert(&tables::CP037);

/// Reverse table for code page 500, derived from its forward table.
/// Computed at compile time so the two directions cannot drift apart.
static REVERSE_CP500: ReverseTable = invert(&tables::CP500);

/// Reverse table for code page 1047, derived from its forward table.
/// Computed at compile time so the two directions cannot drift apart.
static REVERSE_CP1047: ReverseTable = invert(&tables::CP1047);

/// Reverse table for code page 1140, derived from its forward table.
/// Computed at compile time so the two directions cannot drift apart.
static REVERSE_CP1140: ReverseTable = invert(&tables::CP1140);

/// Inverts a forward table for the characters below U+0100.
/// Characters above that range are resolved by a bounded scan when encoding.
#[expect(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::as_conversions,
    reason = "constant evaluation rejects out-of-bounds indexing and overflow at compile time"
)]
const fn invert(forward: &[char; BYTE_VALUES]) -> ReverseTable {
    let mut table: ReverseTable = [None; BYTE_VALUES];
    let mut byte = u8::MIN;
    loop {
        let code = forward[byte as usize] as usize;
        if code < BYTE_VALUES {
            table[code] = Some(byte);
        }
        if byte == u8::MAX {
            break;
        }
        byte += 1;
    }
    table
}

/// EBCDIC code page used to interpret text fields.
/// The set matches the pages named by requirement CMP-002.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CodePage {
    /// IBM-037: United States, Canada, Netherlands, Portugal, Brazil, Australia.
    Cp037,
    /// IBM-500: international Latin-1.
    Cp500,
    /// IBM-1047: Latin-1 for open systems, the z/OS UNIX default.
    Cp1047,
    /// IBM-1140: code page 037 with the euro sign replacing the currency sign.
    Cp1140,
}

impl CodePage {
    /// Every supported code page, in ascending numeric order.
    /// Lets callers and tests iterate without naming each variant.
    pub const ALL: [Self; 4] = [Self::Cp037, Self::Cp500, Self::Cp1047, Self::Cp1140];

    /// Returns the conventional name of the page, such as `CP037`.
    /// This is the spelling accepted in mapping files and on the command line.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cp037 => "CP037",
            Self::Cp500 => "CP500",
            Self::Cp1047 => "CP1047",
            Self::Cp1140 => "CP1140",
        }
    }

    /// Returns the byte-to-character table for the page.
    /// Tables are generated from ICU mapping data and never edited by hand.
    const fn forward(self) -> &'static [char; BYTE_VALUES] {
        match self {
            Self::Cp037 => &tables::CP037,
            Self::Cp500 => &tables::CP500,
            Self::Cp1047 => &tables::CP1047,
            Self::Cp1140 => &tables::CP1140,
        }
    }

    /// Returns the Latin-1 character-to-byte table for the page.
    /// It is derived from the forward table at compile time.
    const fn reverse(self) -> &'static ReverseTable {
        match self {
            Self::Cp037 => &REVERSE_CP037,
            Self::Cp500 => &REVERSE_CP500,
            Self::Cp1047 => &REVERSE_CP1047,
            Self::Cp1140 => &REVERSE_CP1140,
        }
    }

    /// Decodes one byte to its character.
    /// Total: every byte value is assigned in every supported page.
    #[must_use]
    pub fn decode_byte(self, byte: u8) -> char {
        lookup(self.forward(), byte)
    }

    /// Encodes one character to its byte, or `None` when the page lacks it.
    /// Latin-1 characters take one table load; others take a bounded scan.
    #[must_use]
    pub fn encode_char(self, character: char) -> Option<u8> {
        match u8::try_from(character) {
            Ok(latin) => lookup(self.reverse(), latin),
            Err(_) => self
                .forward()
                .iter()
                .position(|&candidate| candidate == character)
                .and_then(|index| u8::try_from(index).ok()),
        }
    }

    /// Appends the decoded text of `bytes` to `output`.
    /// Reuses the caller's buffer so record loops do not allocate per field.
    pub fn decode_into(self, bytes: &[u8], output: &mut String) {
        let forward = self.forward();
        output.reserve(bytes.len());
        output.extend(bytes.iter().map(|&byte| lookup(forward, byte)));
    }

    /// Decodes `bytes` into a new string.
    /// Convenience wrapper over `decode_into` for callers without a buffer.
    #[must_use]
    pub fn decode(self, bytes: &[u8]) -> String {
        let mut output = String::with_capacity(bytes.len());
        self.decode_into(bytes, &mut output);
        output
    }

    /// Encodes `text` into the bytes of the page.
    /// Fails with `Unmappable` on the first character the page does not contain.
    pub fn encode(self, text: &str) -> Result<Vec<u8>, DecodeError> {
        text.chars()
            .map(|character| {
                self.encode_char(character)
                    .ok_or(DecodeError::Unmappable { character })
            })
            .collect()
    }
}

/// Unit tests for code page conversion.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::CodePage;
    use crate::error::DecodeError;

    /// Guards CMP-002: every code point of every page survives a round trip.
    /// Exhaustive over all 256 bytes of all supported pages.
    #[test]
    fn every_byte_round_trips_in_every_page() {
        for page in CodePage::ALL {
            for byte in u8::MIN..=u8::MAX {
                let character = page.decode_byte(byte);
                assert_eq!(
                    page.encode_char(character),
                    Some(byte),
                    "{} {byte:#04X}",
                    page.name()
                );
            }
        }
    }

    /// Guards CMP-002: letters, digits and space share positions across pages.
    /// These invariant characters carry almost all business data.
    #[test]
    fn invariant_characters_agree_across_pages() {
        let anchors = [
            (0x40, ' '),
            (0xC1, 'A'),
            (0xE9, 'Z'),
            (0x81, 'a'),
            (0xA9, 'z'),
            (0xF0, '0'),
        ];
        for page in CodePage::ALL {
            for (byte, character) in anchors {
                assert_eq!(page.decode_byte(byte), character, "{}", page.name());
            }
            assert_eq!(page.decode(&[0xC8, 0xC5, 0xD3, 0xD3, 0xD6]), "HELLO");
        }
    }

    /// Guards CMP-002: variant characters sit where each page defines them.
    /// Brackets and the euro sign are the classic sources of silent corruption.
    #[test]
    fn variant_characters_differ_by_page() {
        let expected = [
            (CodePage::Cp037, 0xBA, '['),
            (CodePage::Cp037, 0xBB, ']'),
            (CodePage::Cp037, 0x9F, '\u{00A4}'),
            (CodePage::Cp500, 0x4A, '['),
            (CodePage::Cp500, 0x5A, ']'),
            (CodePage::Cp1047, 0xAD, '['),
            (CodePage::Cp1047, 0xBD, ']'),
            (CodePage::Cp1140, 0xBA, '['),
            (CodePage::Cp1140, 0xBB, ']'),
            (CodePage::Cp1140, 0x9F, '\u{20AC}'),
        ];
        for (page, byte, character) in expected {
            assert_eq!(
                page.decode_byte(byte),
                character,
                "{} {byte:#04X}",
                page.name()
            );
        }
    }

    /// Guards CMP-002: text encodes to bytes that decode back to the same text.
    /// Uses a buffer-reusing decode to cover the allocation-free path.
    #[test]
    fn text_round_trips_through_a_reused_buffer() {
        let mut buffer = String::new();
        for page in CodePage::ALL {
            let bytes = page
                .encode("ACCT-NO [42] {ok}")
                .expect("all characters are mapped");
            buffer.clear();
            page.decode_into(&bytes, &mut buffer);
            assert_eq!(buffer, "ACCT-NO [42] {ok}", "{}", page.name());
        }
    }

    /// Guards CMP-002: characters outside a page are rejected, not substituted.
    /// The euro sign exists only in code page 1140.
    #[test]
    fn unmappable_characters_are_rejected() {
        let euro = '\u{20AC}';
        assert_eq!(CodePage::Cp1140.encode_char(euro), Some(0x9F));
        for page in [CodePage::Cp037, CodePage::Cp500, CodePage::Cp1047] {
            assert_eq!(page.encode_char(euro), None, "{}", page.name());
            let expected = Err(DecodeError::Unmappable { character: euro });
            assert_eq!(page.encode("10 \u{20AC}"), expected, "{}", page.name());
        }
    }
}
