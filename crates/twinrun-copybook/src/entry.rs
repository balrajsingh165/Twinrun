//! Turns tokens into data description entries: level, name and clauses.
//! Clauses that change storage are captured; those that cannot affect offsets are skipped.

use crate::error::{ParseError, ParseErrorKind};
use crate::lexer::{Token, TokenKind};
use crate::picture::{Picture, parse_picture};

/// Largest number of entries accepted in one copybook.
/// Bounds memory and time for hostile input; real copybooks are far smaller.
pub const MAX_ENTRIES: usize = 65_536;

/// Level number of a condition-name entry, which has no storage.
/// These entries are skipped.
const CONDITION_LEVEL: u8 = 88;

/// Level number of a `RENAMES` entry, which is not supported.
/// It names storage of other items and cannot be resolved without more work.
const RENAMES_LEVEL: u8 = 66;

/// Level number of an independent elementary item.
/// It starts a record of its own and cannot have subordinates.
pub(crate) const STANDALONE_LEVEL: u8 = 77;

/// Storage format declared by a `USAGE` clause.
/// `Binary` and `NativeBinary` differ in truncation, not in layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Usage {
    /// `DISPLAY`: one byte per character or digit.
    Display,
    /// `COMP`, `COMP-4`, `BINARY`: binary truncated to picture digits.
    Binary,
    /// `COMP-5`: binary using the full width of its storage.
    NativeBinary,
    /// `COMP-3`, `PACKED-DECIMAL`: two digits per byte with a sign nibble.
    Packed,
    /// `COMP-1`: four-byte floating point.
    Float32,
    /// `COMP-2`: eight-byte floating point.
    Float64,
    /// `NATIONAL`: two bytes per character.
    National,
}

/// Where the sign of a signed display numeric item is stored.
/// The COBOL default is trailing and embedded in the zone of the last digit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignPosition {
    /// In the zone of the last digit.
    TrailingEmbedded,
    /// In the zone of the first digit.
    LeadingEmbedded,
    /// In an extra byte after the digits.
    TrailingSeparate,
    /// In an extra byte before the digits.
    LeadingSeparate,
}

impl SignPosition {
    /// Reports whether the sign takes a byte of its own.
    /// A separate sign adds one byte to the item.
    #[must_use]
    pub const fn is_separate(self) -> bool {
        matches!(self, Self::TrailingSeparate | Self::LeadingSeparate)
    }
}

/// Repetition declared by an `OCCURS` clause.
/// Storage is always reserved for the maximum count.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Occurs {
    /// Smallest number of occurrences.
    pub min: u32,
    /// Largest number of occurrences; storage is sized for this many.
    pub max: u32,
    /// Name of the field holding the actual count, from `DEPENDING ON`.
    pub depending_on: Option<String>,
}

/// One data description entry as written, before the tree is built.
/// Names are stored in upper case because COBOL names are case-insensitive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    /// Level number from 1 to 49, or 77.
    pub(crate) level: u8,
    /// One-based line where the entry starts.
    pub(crate) line: u32,
    /// Data name in upper case, or `None` for `FILLER` or an unnamed entry.
    pub(crate) name: Option<String>,
    /// Picture clause.
    pub(crate) picture: Option<Picture>,
    /// Usage clause.
    pub(crate) usage: Option<Usage>,
    /// Sign clause.
    pub(crate) sign: Option<SignPosition>,
    /// Occurs clause.
    pub(crate) occurs: Option<Occurs>,
    /// Name of the redefined item, in upper case.
    pub(crate) redefines: Option<String>,
}

/// Clause that a keyword introduces.
/// Keywords that introduce no clause are not represented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Clause {
    /// `PIC` or `PICTURE`.
    Picture,
    /// `USAGE`.
    UsageKeyword,
    /// A usage word written without `USAGE`.
    BareUsage,
    /// `SIGN`.
    Sign,
    /// `LEADING` or `TRAILING` written without `SIGN`.
    BareSign,
    /// `OCCURS`.
    Occurs,
    /// `REDEFINES`.
    Redefines,
    /// `VALUE` or `VALUES`.
    Value,
    /// `JUSTIFIED` or `JUST`.
    Justified,
    /// `BLANK`.
    Blank,
    /// `GLOBAL` or `EXTERNAL`.
    Scope,
    /// `SYNC`, `SYNCHRONIZED` or `RENAMES`, which are not supported.
    Unsupported,
}

/// Returns the clause that `word` introduces, ignoring case.
/// Returns `None` for any other word.
fn clause_of(word: &str) -> Option<Clause> {
    let upper = word.to_ascii_uppercase();
    let clause = match upper.as_str() {
        "PIC" | "PICTURE" => Clause::Picture,
        "USAGE" => Clause::UsageKeyword,
        "SIGN" => Clause::Sign,
        "LEADING" | "TRAILING" => Clause::BareSign,
        "OCCURS" => Clause::Occurs,
        "REDEFINES" => Clause::Redefines,
        "VALUE" | "VALUES" => Clause::Value,
        "JUSTIFIED" | "JUST" => Clause::Justified,
        "BLANK" => Clause::Blank,
        "GLOBAL" | "EXTERNAL" => Clause::Scope,
        "SYNC" | "SYNCHRONIZED" | "RENAMES" => Clause::Unsupported,
        _ if usage_of(&upper).is_some() => Clause::BareUsage,
        _ => return None,
    };
    Some(clause)
}

/// Returns the usage that an upper-case word names, if any.
/// Valid usages that the layout cannot size reliably map to an error.
fn usage_of(upper: &str) -> Option<Result<Usage, ParseErrorKind>> {
    let usage = match upper {
        "DISPLAY" => Usage::Display,
        "COMP" | "COMPUTATIONAL" | "COMP-4" | "COMPUTATIONAL-4" | "BINARY" => Usage::Binary,
        "COMP-5" | "COMPUTATIONAL-5" => Usage::NativeBinary,
        "COMP-3" | "COMPUTATIONAL-3" | "PACKED-DECIMAL" => Usage::Packed,
        "COMP-1" | "COMPUTATIONAL-1" => Usage::Float32,
        "COMP-2" | "COMPUTATIONAL-2" => Usage::Float64,
        "NATIONAL" => Usage::National,
        "INDEX" | "POINTER" | "POINTER-32" | "PROCEDURE-POINTER" | "FUNCTION-POINTER"
        | "DISPLAY-1" | "COMP-6" | "COMPUTATIONAL-6" | "COMP-X" | "COMPUTATIONAL-X" => {
            return Some(Err(ParseErrorKind::UnsupportedClause));
        }
        _ => return None,
    };
    Some(Ok(usage))
}

/// Reports whether a token starts a clause.
/// Used to find where a list of operands such as `VALUE` literals ends.
fn starts_clause(token: &Token<'_>) -> bool {
    token.kind == TokenKind::Word && clause_of(token.text).is_some()
}

/// Read position within the tokens of one entry.
/// Every read advances, so loops over a cursor are bounded by the entry length.
#[derive(Debug)]
struct Cursor<'tokens, 'source> {
    /// Tokens of the entry, without the terminating period.
    tokens: &'tokens [Token<'source>],
    /// Index of the next unread token.
    position: usize,
    /// Line of the entry, used when no token is available.
    line: u32,
}

impl<'source> Cursor<'_, 'source> {
    /// Returns the next token without consuming it.
    /// Returns `None` at the end of the entry.
    fn peek(&self) -> Option<Token<'source>> {
        self.tokens.get(self.position).copied()
    }

    /// Consumes and returns the next token.
    /// Returns `None` at the end of the entry.
    fn advance(&mut self) -> Option<Token<'source>> {
        let token = self.peek()?;
        self.position = self.position.saturating_add(1);
        Some(token)
    }

    /// Consumes the next token if it is the word `keyword`.
    /// Returns whether a token was consumed.
    fn accept(&mut self, keyword: &str) -> bool {
        let matched = self.peek().is_some_and(|token| token.is_word(keyword));
        if matched {
            self.position = self.position.saturating_add(1);
        }
        matched
    }

    /// Consumes the next token, which must be a word, and returns its text.
    /// Fails with `MissingOperand` at the end of the entry or on a literal.
    fn word(&mut self) -> Result<&'source str, ParseError> {
        match self.advance() {
            Some(token) if token.kind == TokenKind::Word => Ok(token.text),
            Some(token) => Err(ParseError::new(token.line, ParseErrorKind::MissingOperand)),
            None => Err(self.error(ParseErrorKind::MissingOperand)),
        }
    }

    /// Consumes the next token, which must be an unsigned integer word.
    /// Fails with `MissingOperand` when it is absent or not a number.
    fn integer(&mut self) -> Result<u32, ParseError> {
        let text = self.word()?;
        text.parse()
            .map_err(|_| self.error(ParseErrorKind::MissingOperand))
    }

    /// Consumes tokens until the next clause keyword or the end of the entry.
    /// Returns how many tokens were skipped.
    fn skip_operands(&mut self) -> usize {
        let start = self.position;
        while self.peek().is_some_and(|token| !starts_clause(&token)) {
            self.position = self.position.saturating_add(1);
        }
        self.position.saturating_sub(start)
    }

    /// Builds an error of `kind` at the line of the current token or the entry.
    /// Keeps error construction uniform across clause parsers.
    fn error(&self, kind: ParseErrorKind) -> ParseError {
        let line = self.peek().map_or(self.line, |token| token.line);
        ParseError::new(line, kind)
    }
}

/// Splits tokens into period-terminated sentences and parses each into an entry.
/// Condition-name entries are dropped; the result is in source order.
pub(crate) fn parse_entries(tokens: &[Token<'_>]) -> Result<Vec<Entry>, ParseError> {
    let mut entries = Vec::new();
    let mut rest = tokens;
    while let Some(end) = rest
        .iter()
        .position(|token| token.kind == TokenKind::Period)
    {
        let (sentence, tail) = rest.split_at_checked(end).unwrap_or((rest, &[]));
        let line = tail.first().map_or(0, |period| period.line);
        if let Some(entry) = parse_entry(sentence, line)? {
            if entries.len() >= MAX_ENTRIES {
                return Err(ParseError::new(entry.line, ParseErrorKind::TooManyEntries));
            }
            entries.push(entry);
        }
        rest = tail.get(1..).unwrap_or_default();
    }
    match rest.first() {
        Some(token) => Err(ParseError::new(token.line, ParseErrorKind::MissingPeriod)),
        None => Ok(entries),
    }
}

/// Parses one sentence into an entry, or `None` for a condition-name entry.
/// `period_line` locates errors in a sentence that has no tokens.
fn parse_entry(sentence: &[Token<'_>], period_line: u32) -> Result<Option<Entry>, ParseError> {
    let line = sentence.first().map_or(period_line, |token| token.line);
    let mut cursor = Cursor {
        tokens: sentence,
        position: 0,
        line,
    };
    let level = parse_level(&mut cursor)?;
    if level == CONDITION_LEVEL {
        return Ok(None);
    }
    if level == RENAMES_LEVEL {
        return Err(ParseError::new(line, ParseErrorKind::UnsupportedClause));
    }
    let mut entry = Entry {
        level,
        line,
        name: parse_name(&mut cursor),
        picture: None,
        usage: None,
        sign: None,
        occurs: None,
        redefines: None,
    };
    while let Some(token) = cursor.advance() {
        parse_clause(&mut cursor, &mut entry, token)?;
    }
    Ok(Some(entry))
}

/// Reads the level number that starts an entry.
/// Accepts 1 to 49, 66, 77 and 88, written with one or two digits.
fn parse_level(cursor: &mut Cursor<'_, '_>) -> Result<u8, ParseError> {
    let invalid = cursor.error(ParseErrorKind::InvalidLevel);
    let token = cursor.advance().ok_or(invalid)?;
    let digits = token.kind == TokenKind::Word
        && (1..=2).contains(&token.text.len())
        && token.text.bytes().all(|byte| byte.is_ascii_digit());
    let level: u8 = if digits {
        token.text.parse().map_err(|_| invalid)?
    } else {
        0
    };
    match level {
        1..=49 | RENAMES_LEVEL | STANDALONE_LEVEL | CONDITION_LEVEL => Ok(level),
        _ => Err(invalid),
    }
}

/// Reads the optional data name that follows the level number.
/// `FILLER` and an absent name both yield `None`.
fn parse_name(cursor: &mut Cursor<'_, '_>) -> Option<String> {
    let token = cursor.peek()?;
    if token.kind != TokenKind::Word || starts_clause(&token) {
        return None;
    }
    cursor.advance();
    (!token.text.eq_ignore_ascii_case("FILLER")).then(|| token.text.to_ascii_uppercase())
}

/// Stores `value` in `slot`, failing if the clause was already given.
/// Each clause may appear at most once per entry.
fn set_once<T>(slot: &mut Option<T>, value: T, line: u32) -> Result<(), ParseError> {
    if slot.is_some() {
        return Err(ParseError::new(line, ParseErrorKind::DuplicateClause));
    }
    *slot = Some(value);
    Ok(())
}

/// Parses the clause that `token` introduces into `entry`.
/// Fails on a token that starts no clause and on unsupported clauses.
fn parse_clause(
    cursor: &mut Cursor<'_, '_>,
    entry: &mut Entry,
    token: Token<'_>,
) -> Result<(), ParseError> {
    let at = |kind| ParseError::new(token.line, kind);
    let clause = (token.kind == TokenKind::Word)
        .then(|| clause_of(token.text))
        .flatten()
        .ok_or_else(|| at(ParseErrorKind::UnexpectedToken))?;
    match clause {
        Clause::Picture => set_once(
            &mut entry.picture,
            parse_picture_clause(cursor)?,
            token.line,
        ),
        Clause::UsageKeyword => {
            cursor.accept("IS");
            let usage = usage_word(cursor.word()?, token.line)?;
            set_once(&mut entry.usage, usage, token.line)
        }
        Clause::BareUsage => set_once(
            &mut entry.usage,
            usage_word(token.text, token.line)?,
            token.line,
        ),
        Clause::Sign => {
            cursor.accept("IS");
            let edge = cursor.word()?;
            set_once(
                &mut entry.sign,
                parse_sign(cursor, edge, token.line)?,
                token.line,
            )
        }
        Clause::BareSign => set_once(
            &mut entry.sign,
            parse_sign(cursor, token.text, token.line)?,
            token.line,
        ),
        Clause::Occurs => set_once(
            &mut entry.occurs,
            parse_occurs(cursor, token.line)?,
            token.line,
        ),
        Clause::Redefines => {
            let target = cursor.word()?.to_ascii_uppercase();
            set_once(&mut entry.redefines, target, token.line)
        }
        Clause::Value => parse_value(cursor, token.line),
        Clause::Justified => {
            cursor.accept("RIGHT");
            Ok(())
        }
        Clause::Blank => parse_blank(cursor, token.line),
        Clause::Scope => Ok(()),
        Clause::Unsupported => Err(at(ParseErrorKind::UnsupportedClause)),
    }
}

/// Parses the operand of a `PICTURE` clause.
/// Errors from picture analysis are reported at the picture's line.
fn parse_picture_clause(cursor: &mut Cursor<'_, '_>) -> Result<Picture, ParseError> {
    cursor.accept("IS");
    let line = cursor.peek().map_or(cursor.line, |token| token.line);
    let text = cursor.word()?;
    parse_picture(text).map_err(|kind| ParseError::new(line, kind))
}

/// Maps a usage word to its usage.
/// Fails with `UnexpectedToken` for a word that names no usage.
fn usage_word(word: &str, line: u32) -> Result<Usage, ParseError> {
    match usage_of(&word.to_ascii_uppercase()) {
        Some(result) => result.map_err(|kind| ParseError::new(line, kind)),
        None => Err(ParseError::new(line, ParseErrorKind::UnexpectedToken)),
    }
}

/// Parses `LEADING` or `TRAILING` and an optional `SEPARATE CHARACTER`.
/// `edge` is the already consumed `LEADING` or `TRAILING` word.
fn parse_sign(
    cursor: &mut Cursor<'_, '_>,
    edge: &str,
    line: u32,
) -> Result<SignPosition, ParseError> {
    let leading = if edge.eq_ignore_ascii_case("LEADING") {
        true
    } else if edge.eq_ignore_ascii_case("TRAILING") {
        false
    } else {
        return Err(ParseError::new(line, ParseErrorKind::MissingOperand));
    };
    let separate = cursor.accept("SEPARATE");
    if separate {
        cursor.accept("CHARACTER");
    }
    Ok(match (leading, separate) {
        (true, true) => SignPosition::LeadingSeparate,
        (true, false) => SignPosition::LeadingEmbedded,
        (false, true) => SignPosition::TrailingSeparate,
        (false, false) => SignPosition::TrailingEmbedded,
    })
}

/// Parses `n [TO m] [TIMES] [DEPENDING ON name]` and skips key and index phrases.
/// A range requires `DEPENDING ON`, and `DEPENDING ON` requires a range.
fn parse_occurs(cursor: &mut Cursor<'_, '_>, line: u32) -> Result<Occurs, ParseError> {
    let invalid = ParseError::new(line, ParseErrorKind::InvalidOccurs);
    let first = cursor.integer()?;
    let (min, max, ranged) = if cursor.accept("TO") {
        (first, cursor.integer()?, true)
    } else {
        (first, first, false)
    };
    cursor.accept("TIMES");
    let depending_on = if cursor.accept("DEPENDING") {
        cursor.accept("ON");
        Some(cursor.word()?.to_ascii_uppercase())
    } else {
        None
    };
    if max == 0 || min > max || ranged != depending_on.is_some() {
        return Err(invalid);
    }
    skip_table_phrases(cursor);
    Ok(Occurs {
        min,
        max,
        depending_on,
    })
}

/// Skips `ASCENDING`/`DESCENDING KEY IS names` and `INDEXED BY names` phrases.
/// These name keys and indexes and do not change storage.
fn skip_table_phrases(cursor: &mut Cursor<'_, '_>) {
    let mut remaining = cursor.tokens.len();
    while remaining > 0 {
        remaining = remaining.saturating_sub(1);
        let key = cursor.accept("ASCENDING") || cursor.accept("DESCENDING");
        if key {
            cursor.accept("KEY");
            cursor.accept("IS");
        } else if cursor.accept("INDEXED") {
            cursor.accept("BY");
        } else {
            return;
        }
        while cursor.peek().is_some_and(|token| {
            !starts_clause(&token)
                && !token.is_word("ASCENDING")
                && !token.is_word("DESCENDING")
                && !token.is_word("INDEXED")
        }) {
            cursor.advance();
        }
    }
}

/// Skips the operands of a `VALUE` clause.
/// Values do not affect storage; at least one operand must be present.
fn parse_value(cursor: &mut Cursor<'_, '_>, line: u32) -> Result<(), ParseError> {
    if !cursor.accept("IS") {
        cursor.accept("ARE");
    }
    if cursor.skip_operands() == 0 {
        return Err(ParseError::new(line, ParseErrorKind::MissingOperand));
    }
    Ok(())
}

/// Parses `BLANK [WHEN] ZERO`, which does not affect storage.
/// Fails when the operand is missing.
fn parse_blank(cursor: &mut Cursor<'_, '_>, line: u32) -> Result<(), ParseError> {
    cursor.accept("WHEN");
    let zero = cursor.accept("ZERO") || cursor.accept("ZEROS") || cursor.accept("ZEROES");
    if zero {
        Ok(())
    } else {
        Err(ParseError::new(line, ParseErrorKind::MissingOperand))
    }
}

/// Unit tests for entry parsing.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{Entry, Occurs, SignPosition, Usage, parse_entries};
    use crate::error::{ParseError, ParseErrorKind};
    use crate::lexer::{SourceFormat, tokenize};
    use crate::picture::Picture;

    /// Parses free-format source into entries.
    /// Lexer errors are passed through unchanged.
    fn entries(source: &str) -> Result<Vec<Entry>, ParseError> {
        parse_entries(&tokenize(source, SourceFormat::Free)?)
    }

    /// Parses source that must yield exactly one entry.
    /// Panics with the error otherwise, which fails the test.
    fn single(source: &str) -> Entry {
        let mut parsed = entries(source).expect("source parses");
        assert_eq!(parsed.len(), 1, "exactly one entry");
        parsed.remove(0)
    }

    /// Guards CMP-001: level, name and every storage clause are captured.
    /// Keywords and names are case-insensitive and names are stored in upper case.
    #[test]
    fn captures_storage_clauses() {
        let entry = single("05 acct-bal pic is s9(11)v99 usage is comp-3.");
        assert_eq!(entry.level, 5);
        assert_eq!(entry.name.as_deref(), Some("ACCT-BAL"));
        assert_eq!(
            entry.picture,
            Some(Picture::Numeric {
                digits: 13,
                scale: 2,
                signed: true
            })
        );
        assert_eq!(entry.usage, Some(Usage::Packed));
        let entry = single("10 AMT PIC S9(5) SIGN IS LEADING SEPARATE CHARACTER.");
        assert_eq!(entry.sign, Some(SignPosition::LeadingSeparate));
        assert_eq!(
            single("10 AMT PIC S9 TRAILING.").sign,
            Some(SignPosition::TrailingEmbedded)
        );
        assert_eq!(single("10 N BINARY PIC 9(4).").usage, Some(Usage::Binary));
        assert_eq!(
            single("10 N COMP-5 PIC 9(4).").usage,
            Some(Usage::NativeBinary)
        );
    }

    /// Guards CMP-001: `FILLER` and unnamed entries have no name.
    /// Both reserve storage like any other item.
    #[test]
    fn filler_and_unnamed_entries() {
        assert_eq!(single("05 FILLER PIC X(3).").name, None);
        assert_eq!(single("05 PIC X(3).").name, None);
        assert_eq!(single("01 REC.").picture, None);
    }

    /// Guards CMP-001: occurs bounds, depending-on and table phrases are parsed.
    /// Key and index names are skipped because they take no storage.
    #[test]
    fn occurs_clauses() {
        let fixed = single("05 T OCCURS 12 TIMES INDEXED BY I1 I2 PIC X.");
        assert_eq!(
            fixed.occurs,
            Some(Occurs {
                min: 12,
                max: 12,
                depending_on: None
            })
        );
        assert!(fixed.picture.is_some());
        let variable = single("05 T OCCURS 0 TO 50 DEPENDING ON CNT ASCENDING KEY IS K1.");
        let expected = Occurs {
            min: 0,
            max: 50,
            depending_on: Some("CNT".into()),
        };
        assert_eq!(variable.occurs, Some(expected));
    }

    /// Guards CMP-001: values, justification, blank-when-zero and scope are accepted.
    /// They do not change storage, so nothing is recorded for them.
    #[test]
    fn storage_neutral_clauses_are_skipped() {
        let entry = single("05 F PIC X(4) VALUE IS 'A B.' JUSTIFIED RIGHT GLOBAL.");
        assert_eq!(entry.picture, Some(Picture::Alphanumeric { length: 4 }));
        let entry = single("05 N PIC 9(3) VALUE ZERO BLANK WHEN ZERO.");
        assert!(entry.picture.is_some());
        assert_eq!(
            entries("88 IS-OPEN VALUE 'O' 'P' THRU 'R'."),
            Ok(Vec::new())
        );
        assert_eq!(
            single("01 R REDEFINES OTHER-REC.").redefines.as_deref(),
            Some("OTHER-REC")
        );
    }

    /// Guards CMP-001: constructs that would change offsets unpredictably are refused.
    /// Each error carries the line of the offending entry.
    #[test]
    fn unsupported_constructs_are_refused() {
        let error = |line, kind| Err(ParseError::new(line, kind));
        let unsupported = ParseErrorKind::UnsupportedClause;
        assert_eq!(entries("05 N PIC S9(4) COMP SYNC."), error(1, unsupported));
        assert_eq!(
            entries("\n66 ALIAS RENAMES A THRU B."),
            error(2, unsupported)
        );
        assert_eq!(entries("05 P USAGE POINTER."), error(1, unsupported));
        assert_eq!(entries("05 I INDEX."), error(1, unsupported));
    }

    /// Guards CMP-001: malformed entries fail with a precise category.
    /// Covers levels, duplicates, operands, occurs bounds and missing periods.
    #[test]
    fn malformed_entries_fail() {
        let cases = [
            ("50 X PIC X.", ParseErrorKind::InvalidLevel),
            ("ABC PIC X.", ParseErrorKind::InvalidLevel),
            (".", ParseErrorKind::InvalidLevel),
            ("05 X PIC X PIC X.", ParseErrorKind::DuplicateClause),
            ("05 X PIC X COMP COMP-3.", ParseErrorKind::DuplicateClause),
            ("05 X PIC.", ParseErrorKind::MissingOperand),
            ("05 X PIC X VALUE.", ParseErrorKind::MissingOperand),
            ("05 X PIC X 'LIT'.", ParseErrorKind::UnexpectedToken),
            ("05 X Y PIC X.", ParseErrorKind::UnexpectedToken),
            ("05 T OCCURS 0 TIMES.", ParseErrorKind::InvalidOccurs),
            ("05 T OCCURS 1 TO 5.", ParseErrorKind::InvalidOccurs),
            (
                "05 T OCCURS 5 DEPENDING ON N.",
                ParseErrorKind::InvalidOccurs,
            ),
            (
                "05 T OCCURS 9 TO 5 DEPENDING ON N.",
                ParseErrorKind::InvalidOccurs,
            ),
            ("05 X PIC X", ParseErrorKind::MissingPeriod),
            ("05 X PIC 9V9V9.", ParseErrorKind::InvalidPicture),
        ];
        for (source, kind) in cases {
            assert_eq!(entries(source), Err(ParseError::new(1, kind)), "{source:?}");
        }
    }
}
