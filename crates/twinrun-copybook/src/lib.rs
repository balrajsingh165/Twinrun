//! Deterministic COBOL copybook parser that resolves record layouts.
//! Produces every field's type, offset and size; refuses anything it cannot lay out exactly.

mod entry;
mod error;
mod layout;
mod lexer;
mod picture;

pub use entry::{MAX_ENTRIES, Occurs, SignPosition, Usage};
pub use error::{ParseError, ParseErrorKind};
pub use layout::{
    Elementary, Field, FieldId, FieldKind, Layout, LookupError, MAX_RECORD_BYTES, NumericStorage,
    parse,
};
pub use lexer::{MAX_SOURCE_BYTES, SourceFormat};
pub use picture::{MAX_DIGITS, Picture};
