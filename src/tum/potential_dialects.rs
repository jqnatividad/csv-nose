//! Generation of potential CSV dialect combinations.

use crate::metadata::Quote;

/// A potential CSV dialect to test.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PotentialDialect {
    /// Field delimiter character.
    pub delimiter: u8,
    /// Quote character configuration.
    pub quote: Quote,
    /// Line terminator sequence.
    pub line_terminator: LineTerminator,
}

impl PotentialDialect {
    /// Create a new potential dialect.
    pub const fn new(delimiter: u8, quote: Quote, line_terminator: LineTerminator) -> Self {
        Self {
            delimiter,
            quote,
            line_terminator,
        }
    }
}

/// Line terminator sequences.
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineTerminator {
    /// Unix-style line ending (\n).
    LF,
    /// Windows-style line ending (\r\n).
    CRLF,
    /// Old Mac-style line ending (\r).
    CR,
}

impl LineTerminator {
    /// Returns the byte sequence for this line terminator.
    #[allow(dead_code)]
    pub const fn as_bytes(&self) -> &'static [u8] {
        match self {
            LineTerminator::LF => b"\n",
            LineTerminator::CRLF => b"\r\n",
            LineTerminator::CR => b"\r",
        }
    }

    /// Returns the string representation.
    #[allow(dead_code)]
    pub const fn as_str(&self) -> &'static str {
        match self {
            LineTerminator::LF => "\\n",
            LineTerminator::CRLF => "\\r\\n",
            LineTerminator::CR => "\\r",
        }
    }
}

/// Delimiters to test (ordered by frequency in real-world data).
///
/// Colon is intentionally excluded as it commonly appears in time values
/// (HH:MM:SS). Only ASCII bytes can appear here: input is transcoded to UTF-8
/// before parsing and the `csv` reader splits on a single byte, so a non-ASCII
/// delimiter such as `§` (two bytes in UTF-8) can never be parsed.
pub const DELIMITERS: &[u8] = b",;\t| ^~#&/";

/// Quote characters to test.
pub const QUOTES: &[Quote] = &[
    Quote::Some(b'"'),  // Double quote (most common)
    Quote::Some(b'\''), // Single quote
    Quote::None,        // No quoting
];

/// Line terminators to test.
#[allow(dead_code)]
pub const LINE_TERMINATORS: &[LineTerminator] = &[
    LineTerminator::CRLF, // Windows (check first as it's a superset of LF)
    LineTerminator::LF,   // Unix
    LineTerminator::CR,   // Old Mac
];

/// Generate all potential dialect combinations.
///
/// Returns 90 combinations (10 delimiters × 3 quotes × 3 line endings).
///
/// Note the live sniffing path does not use this: it detects the line
/// terminator first and calls [`generate_dialects`], which
/// yields 30 candidates.
#[allow(dead_code)]
pub fn generate_potential_dialects() -> Vec<PotentialDialect> {
    let mut dialects = Vec::with_capacity(DELIMITERS.len() * QUOTES.len() * LINE_TERMINATORS.len());

    for &delimiter in DELIMITERS {
        for &quote in QUOTES {
            for &line_terminator in LINE_TERMINATORS {
                dialects.push(PotentialDialect::new(delimiter, quote, line_terminator));
            }
        }
    }

    dialects
}

/// Detect the most likely line terminator from data.
pub fn detect_line_terminator(data: &[u8]) -> LineTerminator {
    let mut crlf_count = 0;
    let mut lf_count = 0;
    let mut cr_count = 0;

    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\r' {
            if i + 1 < data.len() && data[i + 1] == b'\n' {
                crlf_count += 1;
                i += 2;
                continue;
            }
            cr_count += 1;
        } else if data[i] == b'\n' {
            lf_count += 1;
        }
        i += 1;
    }

    // Prefer CRLF if present (Windows), then LF (Unix), then CR (old Mac)
    if crlf_count > 0 && crlf_count >= lf_count && crlf_count >= cr_count {
        LineTerminator::CRLF
    } else if lf_count >= cr_count {
        LineTerminator::LF
    } else {
        LineTerminator::CR
    }
}

#[cfg(test)]
pub fn generate_dialects_with_terminator(line_terminator: LineTerminator) -> Vec<PotentialDialect> {
    generate_dialects(DELIMITERS, QUOTES, line_terminator)
}

/// Generate every `delimiters` × `quotes` combination with the given line
/// terminator, delimiter-major (candidate order is a tiebreaker in scoring).
pub fn generate_dialects(
    delimiters: &[u8],
    quotes: &[Quote],
    line_terminator: LineTerminator,
) -> Vec<PotentialDialect> {
    let mut dialects = Vec::with_capacity(delimiters.len() * quotes.len());

    for &delimiter in delimiters {
        for &quote in quotes {
            dialects.push(PotentialDialect::new(delimiter, quote, line_terminator));
        }
    }

    dialects
}

/// Normalize line endings to LF for consistent parsing.
///
/// Returns `Cow::Borrowed` for LF data (zero-copy) and `Cow::Owned` for CR/CRLF.
/// This is used to normalize data once before scoring multiple dialects.
pub fn normalize_line_endings(
    data: &[u8],
    line_terminator: LineTerminator,
) -> std::borrow::Cow<'_, [u8]> {
    use std::borrow::Cow;

    match line_terminator {
        LineTerminator::LF => Cow::Borrowed(data), // Zero-copy for LF
        LineTerminator::CRLF => {
            // Replace \r\n with \n
            let mut result = Vec::with_capacity(data.len());
            let mut i = 0;
            while i < data.len() {
                if i + 1 < data.len() && data[i] == b'\r' && data[i + 1] == b'\n' {
                    result.push(b'\n');
                    i += 2;
                } else {
                    result.push(data[i]);
                    i += 1;
                }
            }
            Cow::Owned(result)
        }
        LineTerminator::CR => {
            // Replace standalone \r with \n
            Cow::Owned(
                data.iter()
                    .map(|&b| if b == b'\r' { b'\n' } else { b })
                    .collect(),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_potential_dialects() {
        let dialects = generate_potential_dialects();
        assert_eq!(dialects.len(), 90); // 10 * 3 * 3
    }

    #[test]
    fn test_delimiters_are_ascii() {
        // Data is transcoded to UTF-8 and split on single bytes, so a
        // non-ASCII byte would land mid-codepoint and never parse.
        assert!(DELIMITERS.iter().all(u8::is_ascii));
    }

    #[test]
    fn test_detect_line_terminator() {
        assert_eq!(detect_line_terminator(b"a,b\nc,d\n"), LineTerminator::LF);
        assert_eq!(
            detect_line_terminator(b"a,b\r\nc,d\r\n"),
            LineTerminator::CRLF
        );
        assert_eq!(detect_line_terminator(b"a,b\rc,d\r"), LineTerminator::CR);
    }
}
