//! Turns copybook source text into words, literals and period separators.
//! Handles fixed and free reference formats in one linear pass with no allocation per token.

use crate::error::{ParseError, ParseErrorKind};

/// Largest accepted copybook source, in bytes.
/// Large enough for any real copybook and small enough to bound parse time.
pub const MAX_SOURCE_BYTES: usize = 4 * 1024 * 1024;

/// Zero-based character column of the indicator in fixed format.
/// Columns 1 to 6 hold the sequence number and are ignored.
const INDICATOR_COLUMN: usize = 6;

/// Zero-based character column just past the program text area in fixed format.
/// Columns 73 to 80 hold an identification area and are ignored.
const AREA_END_COLUMN: usize = 72;

/// Layout of the source lines.
/// Copybooks from z/OS are fixed format; some migrated estates use free format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SourceFormat {
    /// Sequence area in columns 1 to 6, indicator in column 7, text in columns 8 to 72.
    Fixed,
    /// Text anywhere on the line; a line whose text starts with `*>` is a comment.
    Free,
}

/// Category of a lexical token.
/// Separators other than the period are discarded by the lexer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenKind {
    /// A character-string: a name, keyword, number or picture string.
    Word,
    /// A quoted literal, including its quotes.
    Literal,
    /// The separator period that ends an entry.
    Period,
}

/// One token with the line it came from.
/// The text borrows from the source, so tokenizing does not copy it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Token<'source> {
    /// Category of the token.
    pub(crate) kind: TokenKind,
    /// Text of the token; empty for a period.
    pub(crate) text: &'source str,
    /// One-based source line.
    pub(crate) line: u32,
}

impl Token<'_> {
    /// Reports whether the token is a word equal to `keyword`, ignoring case.
    /// COBOL reserved words are case-insensitive.
    pub(crate) fn is_word(&self, keyword: &str) -> bool {
        self.kind == TokenKind::Word && self.text.eq_ignore_ascii_case(keyword)
    }
}

/// Splits `source` into tokens according to `format`.
/// Fails on oversized source, unknown indicators, continuation lines and open literals.
pub(crate) fn tokenize(source: &str, format: SourceFormat) -> Result<Vec<Token<'_>>, ParseError> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(ParseError::new(0, ParseErrorKind::SourceTooLarge));
    }
    let mut tokens = Vec::new();
    let mut line_number: u32 = 0;
    for raw in source.lines() {
        line_number = line_number.saturating_add(1);
        if let Some(area) = program_area(raw, format, line_number)? {
            scan_area(area, line_number, &mut tokens)?;
        }
    }
    Ok(tokens)
}

/// Returns the part of a line that holds program text, or `None` for a comment line.
/// Columns are counted in characters, so non-ASCII text cannot split a character.
fn program_area(raw: &str, format: SourceFormat, line: u32) -> Result<Option<&str>, ParseError> {
    match format {
        SourceFormat::Free => Ok(Some(raw)),
        SourceFormat::Fixed => {
            let indicator = raw.chars().nth(INDICATOR_COLUMN).unwrap_or(' ');
            match indicator {
                ' ' => Ok(Some(column_slice(raw))),
                '*' | '/' | 'D' | 'd' => Ok(None),
                '-' => Err(ParseError::new(
                    line,
                    ParseErrorKind::ContinuationUnsupported,
                )),
                _ => Err(ParseError::new(line, ParseErrorKind::InvalidIndicator)),
            }
        }
    }
}

/// Returns columns 8 to 72 of a fixed-format line, or less when the line is short.
/// Uses character boundaries found by iteration, so slicing cannot fail.
fn column_slice(raw: &str) -> &str {
    let mut boundaries = raw
        .char_indices()
        .map(|(index, _)| index)
        .chain([raw.len()]);
    let start = boundaries
        .nth(INDICATOR_COLUMN.saturating_add(1))
        .unwrap_or(raw.len());
    let span = AREA_END_COLUMN.saturating_sub(INDICATOR_COLUMN.saturating_add(1));
    let end = boundaries.nth(span.saturating_sub(1)).unwrap_or(raw.len());
    raw.get(start..end).unwrap_or("")
}

/// Appends the tokens of one line of program text to `tokens`.
/// Bounded by the line length: every iteration consumes at least one character.
fn scan_area<'source>(
    area: &'source str,
    line: u32,
    tokens: &mut Vec<Token<'source>>,
) -> Result<(), ParseError> {
    let mut rest = area;
    loop {
        rest = rest.trim_start_matches(|character: char| {
            character.is_whitespace() || character == ',' || character == ';'
        });
        if rest.is_empty() || rest.starts_with("*>") {
            return Ok(());
        }
        rest = if rest.starts_with(['\'', '"']) {
            scan_literal(rest, line, tokens)?
        } else {
            scan_word(rest, line, tokens)
        };
    }
}

/// Consumes a quoted literal at the start of `rest` and returns what follows it.
/// A doubled quote inside the literal stands for one quote character.
fn scan_literal<'source>(
    rest: &'source str,
    line: u32,
    tokens: &mut Vec<Token<'source>>,
) -> Result<&'source str, ParseError> {
    let unterminated = ParseError::new(line, ParseErrorKind::UnterminatedLiteral);
    let quote = rest.chars().next().ok_or(unterminated)?;
    let mut search_from = quote.len_utf8();
    loop {
        let found = rest.get(search_from..).and_then(|tail| tail.find(quote));
        let close = search_from.saturating_add(found.ok_or(unterminated)?);
        let after = close.saturating_add(quote.len_utf8());
        if rest
            .get(after..)
            .is_some_and(|tail| tail.starts_with(quote))
        {
            search_from = after.saturating_add(quote.len_utf8());
            continue;
        }
        let (text, tail) = rest.split_at_checked(after).ok_or(unterminated)?;
        tokens.push(Token {
            kind: TokenKind::Literal,
            text,
            line,
        });
        return Ok(tail);
    }
}

/// Consumes a word at the start of `rest` and returns what follows it.
/// A trailing period becomes a separate period token; an inner period stays in the word.
fn scan_word<'source>(
    rest: &'source str,
    line: u32,
    tokens: &mut Vec<Token<'source>>,
) -> &'source str {
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let (word, tail) = rest.split_at_checked(end).unwrap_or((rest, ""));
    match word.strip_suffix('.') {
        Some(stem) => {
            if !stem.is_empty() {
                tokens.push(Token {
                    kind: TokenKind::Word,
                    text: stem,
                    line,
                });
            }
            tokens.push(Token {
                kind: TokenKind::Period,
                text: "",
                line,
            });
        }
        None => tokens.push(Token {
            kind: TokenKind::Word,
            text: word,
            line,
        }),
    }
    tail
}

/// Unit tests for the lexer.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::{MAX_SOURCE_BYTES, SourceFormat, TokenKind, tokenize};
    use crate::error::{ParseError, ParseErrorKind};

    /// Tokenizes free-format text and returns kind and text pairs.
    /// Keeps the assertions below readable.
    fn lex(source: &str, format: SourceFormat) -> Result<Vec<(TokenKind, String)>, ParseError> {
        tokenize(source, format).map(|tokens| {
            tokens
                .iter()
                .map(|token| (token.kind, token.text.to_owned()))
                .collect()
        })
    }

    /// Builds the expected list from words, with `.` standing for a period.
    /// Literals are recognised by their leading quote.
    fn expect(items: &[&str]) -> Vec<(TokenKind, String)> {
        items
            .iter()
            .map(|item| match *item {
                "." => (TokenKind::Period, String::new()),
                text if text.starts_with(['\'', '"']) => (TokenKind::Literal, text.to_owned()),
                text => (TokenKind::Word, text.to_owned()),
            })
            .collect()
    }

    /// Guards CMP-001: periods inside picture strings stay in the word.
    /// Only a period followed by a space or the end of the line ends an entry.
    #[test]
    fn separator_periods_are_distinguished_from_picture_periods() {
        let tokens = lex("05 AMT PIC ZZ9.99. 05 N PIC 9(5).", SourceFormat::Free);
        let expected = expect(&[
            "05", "AMT", "PIC", "ZZ9.99", ".", "05", "N", "PIC", "9(5)", ".",
        ]);
        assert_eq!(tokens, Ok(expected));
    }

    /// Guards CMP-001: fixed format ignores sequence, identification and comment lines.
    /// Text past column 72 is dropped even when it looks like code.
    #[test]
    fn fixed_format_uses_columns_eight_to_seventy_two() {
        let source = concat!(
            "000100* A COMMENT LINE\n",
            "000200 01  REC.                                                         IGNORED1\n",
            "000300/    PAGE EJECT\n",
            "000400D    05 DEBUG PIC X.\n",
            "000500     05  F PIC X(3).                                              IGNORED2\n",
        );
        let expected = expect(&["01", "REC", ".", "05", "F", "PIC", "X(3)", "."]);
        assert_eq!(lex(source, SourceFormat::Fixed), Ok(expected));
    }

    /// Guards CMP-001: literals keep spaces, periods and doubled quotes inside them.
    /// Commas and semicolons between tokens are separators.
    #[test]
    fn literals_and_separators() {
        let tokens = lex("88 OK VALUE 'A. B', 'IT''S'; \"Q\".", SourceFormat::Free);
        let expected = expect(&["88", "OK", "VALUE", "'A. B'", "'IT''S'", "\"Q\"", "."]);
        assert_eq!(tokens, Ok(expected));
    }

    /// Guards CMP-001: inline comments end the line and free-format comment lines are skipped.
    /// A comment marker inside a literal is not a comment.
    #[test]
    fn inline_comments_are_skipped() {
        let tokens = lex(
            "*> header\n05 A PIC X. *> note\n05 B VALUE '*>'.",
            SourceFormat::Free,
        );
        let expected = expect(&["05", "A", "PIC", "X", ".", "05", "B", "VALUE", "'*>'", "."]);
        assert_eq!(tokens, Ok(expected));
    }

    /// Guards CMP-001: constructs that cannot be read reliably fail with their line.
    /// Continuation lines and open literals are reported instead of guessed at.
    #[test]
    fn unreadable_lines_fail_with_their_line() {
        let continuation = "000100     05 A VALUE 'AB\n000200-    'CD'.\n";
        let error = |line, kind| Err(ParseError::new(line, kind));
        assert_eq!(
            lex(continuation, SourceFormat::Fixed),
            error(1, ParseErrorKind::UnterminatedLiteral)
        );
        assert_eq!(
            lex("000100     05 A.\n000200-    B.\n", SourceFormat::Fixed),
            error(2, ParseErrorKind::ContinuationUnsupported)
        );
        assert_eq!(
            lex("000100X    05 A.\n", SourceFormat::Fixed),
            error(1, ParseErrorKind::InvalidIndicator)
        );
        let oversized = " ".repeat(MAX_SOURCE_BYTES + 1);
        assert_eq!(
            lex(&oversized, SourceFormat::Free),
            error(0, ParseErrorKind::SourceTooLarge)
        );
    }

    /// Guards CMP-001: short lines and non-ASCII text never cause a slicing failure.
    /// Column positions count characters, not bytes.
    #[test]
    fn short_and_non_ascii_lines_are_safe() {
        assert_eq!(lex("12\n\n0001", SourceFormat::Fixed), Ok(Vec::new()));
        let source = "00010é    05 A VALUE 'É'.";
        let expected = expect(&["05", "A", "VALUE", "'É'", "."]);
        assert_eq!(lex(source, SourceFormat::Fixed), Ok(expected));
    }
}
