//! Reads a `.csv` file into a [`Sheet`] of text cells (T5.1).
//!
//! Encoding: UTF-8 with or without BOM, else Windows-1252 (what Excel writes on Spanish Windows).
//! Delimiter: `,`, `;` or tab, whichever appears most in the header line outside quotes.

use std::path::Path;

use crate::error::{AppError, AppResult};
use crate::import::xlsx::{Cell, Sheet};

/// Text encoding detected in a CSV file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8Bom,
    Utf8,
    Windows1252,
}

impl Encoding {
    pub fn label(self) -> &'static str {
        match self {
            Encoding::Utf8Bom => "UTF-8 (BOM)",
            Encoding::Utf8 => "UTF-8",
            Encoding::Windows1252 => "Windows-1252",
        }
    }
}

/// Windows-1252 code points for bytes 0x80–0x9F (0 = undefined, kept as U+FFFD).
const CP1252_HIGH: [u16; 32] = [
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0, 0x017D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC,
    0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
];

fn decode_windows_1252(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&byte| match byte {
            0x80..=0x9F => match CP1252_HIGH[(byte - 0x80) as usize] {
                0 => '\u{FFFD}',
                code => char::from_u32(code as u32).unwrap_or('\u{FFFD}'),
            },
            _ => byte as char,
        })
        .collect()
}

/// Decodes the file bytes, reporting which encoding was used.
pub fn decode(bytes: &[u8]) -> (String, Encoding) {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return (
            String::from_utf8_lossy(rest).into_owned(),
            Encoding::Utf8Bom,
        );
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => (text.to_owned(), Encoding::Utf8),
        Err(_) => (decode_windows_1252(bytes), Encoding::Windows1252),
    }
}

fn detect_delimiter(text: &str) -> u8 {
    let header = text.lines().next().unwrap_or_default();
    let mut in_quotes = false;
    let mut counts = [(b',', 0usize), (b';', 0), (b'\t', 0)];
    for c in header.chars() {
        if c == '"' {
            in_quotes = !in_quotes;
        } else if !in_quotes {
            for (delimiter, count) in counts.iter_mut() {
                if c == *delimiter as char {
                    *count += 1;
                }
            }
        }
    }
    counts
        .iter()
        .max_by_key(|(_, count)| *count)
        .filter(|(_, count)| *count > 0)
        .map_or(b',', |(delimiter, _)| *delimiter)
}

/// Parses CSV text. Every cell is text (trimmed) or empty; numbers are converted by the mapper.
pub fn parse(text: &str) -> AppResult<Sheet> {
    let mut reader = ::csv::ReaderBuilder::new()
        .delimiter(detect_delimiter(text))
        .flexible(true)
        .has_headers(false)
        .from_reader(text.as_bytes());

    let mut records = reader.records();
    let headers: Vec<String> = match records.next() {
        Some(record) => record
            .map_err(|e| AppError::Import(format!("CSV ilegible: {e}")))?
            .iter()
            .map(|h| h.trim().to_owned())
            .collect(),
        None => return Err(AppError::Import("El CSV está vacío".into())),
    };

    let mut sheet = Sheet {
        headers,
        rows: Vec::new(),
        row_numbers: Vec::new(),
    };
    for record in records {
        let record = record.map_err(|e| AppError::Import(format!("CSV ilegible: {e}")))?;
        // Line of the record start: the header is line 1.
        let line = record.position().map_or(0, |p| p.line() as usize);
        let cells = record
            .iter()
            .map(|value| match value.trim() {
                "" => Cell::Empty,
                trimmed => Cell::Text(trimmed.to_owned()),
            })
            .collect();
        sheet.push_row(line, cells);
    }
    Ok(sheet)
}

/// Reads and parses a CSV file.
pub fn read_csv(path: &Path) -> AppResult<(Sheet, Encoding)> {
    let bytes = std::fs::read(path)
        .map_err(|e| AppError::Import(format!("No se pudo leer {}: {e}", path.display())))?;
    let (text, encoding) = decode(&bytes);
    Ok((parse(&text)?, encoding))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_cell(sheet: &Sheet, row: usize, col: usize) -> &str {
        match &sheet.rows[row][col] {
            Cell::Text(s) => s,
            other => panic!("expected text, got {other:?}"),
        }
    }

    #[test]
    fn reads_utf8_with_bom_and_semicolons() {
        let bytes = "\u{FEFF}Nombre;País\nSchlappeseppel Spezialität;Alemania\n".as_bytes();
        let (text, encoding) = decode(bytes);
        let sheet = parse(&text).unwrap();

        assert_eq!(encoding, Encoding::Utf8Bom);
        assert_eq!(sheet.headers, ["Nombre", "País"]);
        assert_eq!(text_cell(&sheet, 0, 0), "Schlappeseppel Spezialität");
        assert_eq!(sheet.row_numbers, [2]);
    }

    #[test]
    fn reads_windows_1252_accents_and_euro_sign() {
        // "Cervecería;Precio\nCervezas Ñ Señorío;3,50 €\n" encoded in Windows-1252.
        let mut bytes = b"Cervecer\xEDa;Precio\nCervezas \xD1 Se\xF1or\xEDo;3,50 \x80\n".to_vec();
        bytes.extend_from_slice(b"\xDFier \xD8l \xE6;1\n");
        let (text, encoding) = decode(&bytes);
        let sheet = parse(&text).unwrap();

        assert_eq!(encoding, Encoding::Windows1252);
        assert_eq!(sheet.headers, ["Cervecería", "Precio"]);
        assert_eq!(text_cell(&sheet, 0, 0), "Cervezas Ñ Señorío");
        assert_eq!(text_cell(&sheet, 0, 1), "3,50 €");
        assert_eq!(text_cell(&sheet, 1, 0), "ßier Øl æ");
    }

    #[test]
    fn reads_plain_utf8_with_commas_quotes_and_empty_cells() {
        let text = "Name,Colnect,Quantity\n\"Mahou, Clásica\",ES-CAP-1,2\n,,\nDuvel,BE-CAP-7,\n";
        let (decoded, encoding) = decode(text.as_bytes());
        let sheet = parse(&decoded).unwrap();

        assert_eq!(encoding, Encoding::Utf8);
        assert_eq!(sheet.rows.len(), 2, "the fully empty line is dropped");
        assert_eq!(text_cell(&sheet, 0, 0), "Mahou, Clásica");
        assert_eq!(sheet.rows[1][2], Cell::Empty);
        assert_eq!(sheet.row_numbers, [2, 4]);
    }

    #[test]
    fn tab_separated_and_short_rows_are_padded() {
        let sheet = parse("a\tb\tc\n1\t2\n").unwrap();
        assert_eq!(sheet.headers.len(), 3);
        assert_eq!(sheet.rows[0].len(), 3);
        assert_eq!(sheet.rows[0][2], Cell::Empty);
    }

    #[test]
    fn empty_file_is_an_import_error() {
        assert_eq!(parse("").unwrap_err().code(), "IMPORT");
    }
}
