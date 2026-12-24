//! Deterministic decoders for the mainframe data encodings Twinrun compares.
//! Covers EBCDIC code pages, packed decimal, zoned decimal and binary integers.
//! Every decoder is total: malformed input yields a typed error, never a panic.

mod binary;
mod decimal;
mod digits;
mod ebcdic;
mod error;
mod packed;
mod tolerance;
mod wide;
mod zoned;
mod zoned_sign;

pub use binary::{ByteOrder, Signedness, decode_binary, decode_binary_ordered};
pub use decimal::{Decimal, MAX_SCALE};
pub use ebcdic::CodePage;
pub use error::DecodeError;
pub use packed::{MAX_PACKED_BYTES, decode_packed};
pub use zoned::{MAX_ZONED_BYTES, decode_zoned};
pub use zoned_sign::{ZonedSign, decode_zoned_signed};
