//! Streams fixed-length records from any byte source through one reused buffer.
//! Memory use is one record, whatever the size of the file.

use std::io::{ErrorKind, Read};

use crate::error::ReadError;

/// Most consecutive interrupted reads tolerated before giving up.
/// Bounds the retry loop so a misbehaving source cannot spin forever.
const MAX_INTERRUPTS: u32 = 64;

/// Reader of consecutive fixed-length records.
/// Each call to `next_record` overwrites the previous record's bytes.
#[derive(Debug)]
pub struct FixedRecords<R> {
    /// The byte source.
    source: R,
    /// Buffer holding the current record.
    buffer: Vec<u8>,
    /// Number of complete records returned so far.
    count: u64,
}

impl<R: Read> FixedRecords<R> {
    /// Creates a reader of records of `record_length` bytes from `source`.
    /// Fails with `ZeroLength` when the length is zero, since no record could be read.
    pub fn new(source: R, record_length: usize) -> Result<Self, ReadError> {
        if record_length == 0 {
            return Err(ReadError::ZeroLength);
        }
        Ok(Self {
            source,
            buffer: vec![0; record_length],
            count: 0,
        })
    }

    /// Returns the number of complete records read so far.
    /// After an error it is the number of the last good record.
    #[must_use]
    pub const fn records_read(&self) -> u64 {
        self.count
    }

    /// Reads the next record, or returns `None` at a clean end of input.
    /// Fails with `TruncatedRecord` when the input ends partway through a record.
    pub fn next_record(&mut self) -> Result<Option<&[u8]>, ReadError> {
        let mut filled = 0_usize;
        let mut interrupts = 0_u32;
        while filled < self.buffer.len() {
            let target = self.buffer.get_mut(filled..).unwrap_or_default();
            match self.source.read(target) {
                Ok(0) if filled == 0 => return Ok(None),
                Ok(0) => return Err(ReadError::TruncatedRecord { length: filled }),
                Ok(read) => {
                    filled = filled.saturating_add(read);
                    interrupts = 0;
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => {
                    interrupts = interrupts.saturating_add(1);
                    if interrupts > MAX_INTERRUPTS {
                        return Err(ReadError::TooManyInterrupts);
                    }
                }
                Err(error) => return Err(ReadError::Io(error.kind())),
            }
        }
        self.count = self.count.saturating_add(1);
        Ok(Some(&self.buffer))
    }
}
