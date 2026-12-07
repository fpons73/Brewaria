//! Reads one worksheet of an `.xlsx` file into plain cells (no Office required).

use std::path::Path;

use calamine::{Data, Reader, open_workbook_auto};

use crate::error::{AppError, AppResult};

/// A cell value normalized for import.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Empty,
    Text(String),
    Number(f64),
    /// Calendar date as `YYYY-MM-DD`.
    Date(String),
}

/// Header row plus data rows. Every row has exactly `headers.len()` cells; fully empty rows are dropped.
#[derive(Debug, Clone)]
pub struct Sheet {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
    /// Spreadsheet row number (1-based, header included) of each entry of `rows`, for reports.
    pub row_numbers: Vec<usize>,
}

/// Names of the worksheets of a workbook.
pub fn sheet_names(path: &Path) -> AppResult<Vec<String>> {
    let workbook = open_workbook_auto(path)
        .map_err(|e| AppError::Import(format!("No se pudo leer {}: {e}", path.display())))?;
    Ok(workbook.sheet_names().to_vec())
}

impl Sheet {
    /// Appends a data row padded or cut to the header width; fully empty rows are dropped.
    pub fn push_row(&mut self, row_number: usize, mut row: Vec<Cell>) {
        if row.iter().all(|cell| *cell == Cell::Empty) {
            return;
        }
        row.resize(self.headers.len(), Cell::Empty);
        self.rows.push(row);
        self.row_numbers.push(row_number);
    }
}

fn to_cell(data: &Data) -> Cell {
    match data {
        Data::Empty | Data::Error(_) => Cell::Empty,
        Data::Int(i) => Cell::Number(*i as f64),
        Data::Float(f) => Cell::Number(*f),
        Data::Bool(b) => Cell::Text(b.to_string()),
        Data::String(s) | Data::DurationIso(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Cell::Empty
            } else {
                Cell::Text(trimmed.to_owned())
            }
        }
        Data::DateTime(dt) => match dt.as_datetime() {
            Some(value) => Cell::Date(value.date().to_string()),
            None => Cell::Number(dt.as_f64()),
        },
        Data::DateTimeIso(s) => Cell::Date(s.chars().take(10).collect()),
    }
}

fn header_text(cell: &Cell) -> String {
    match cell {
        Cell::Empty => String::new(),
        Cell::Text(s) | Cell::Date(s) => s.clone(),
        Cell::Number(n) => n.to_string(),
    }
}

/// Reads `sheet_name`, or the first worksheet when `None`. The first row is the header.
pub fn read_sheet(path: &Path, sheet_name: Option<&str>) -> AppResult<Sheet> {
    let open_error = |e: &dyn std::fmt::Display| {
        AppError::Import(format!("No se pudo leer {}: {e}", path.display()))
    };

    let mut workbook = open_workbook_auto(path).map_err(|e| open_error(&e))?;
    let name = match sheet_name {
        Some(name) => name.to_owned(),
        None => workbook
            .sheet_names()
            .first()
            .cloned()
            .ok_or_else(|| AppError::Import(format!("{} no tiene hojas", path.display())))?,
    };
    if !workbook.sheet_names().contains(&name) {
        return Err(AppError::Import(format!(
            "La hoja \"{name}\" no existe en {}",
            path.display()
        )));
    }
    let range = workbook
        .worksheet_range(&name)
        .map_err(|e| open_error(&e))?;

    let first_row = range.start().map_or(0, |(row, _)| row as usize) + 1;
    let mut rows = range
        .rows()
        .map(|row| row.iter().map(to_cell).collect::<Vec<_>>());
    let headers: Vec<String> = rows
        .next()
        .map(|row| row.iter().map(header_text).collect())
        .unwrap_or_default();

    let mut sheet = Sheet {
        headers,
        rows: Vec::new(),
        row_numbers: Vec::new(),
    };
    for (offset, row) in rows.enumerate() {
        sheet.push_row(first_row + 1 + offset, row);
    }
    Ok(sheet)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};

    /// Writes a small workbook with a decoy first sheet and a `DB` sheet.
    pub(crate) fn write_fixture(path: &Path) {
        let mut workbook = Workbook::new();
        let conf = workbook.add_worksheet();
        conf.set_name("Conf.").unwrap();
        conf.write_string(0, 0, "Fermentación").unwrap();

        let db = workbook.add_worksheet();
        db.set_name("DB").unwrap();
        let headers = [
            "Nombre",
            "ABV",
            "Pais",
            "Cervecera",
            "Formato",
            "Fecha\nBebido",
            "Nota\nMía",
        ];
        for (col, header) in headers.iter().enumerate() {
            db.write_string(0, col as u16, *header).unwrap();
        }
        let date = Format::new().set_num_format("dd/mm/yyyy");
        db.write_string(1, 0, "Estrella Galicia").unwrap();
        db.write_number(1, 1, 0.055).unwrap();
        db.write_string(1, 2, "España - Galicia").unwrap();
        db.write_string(1, 3, "  Hijos de Rivera ").unwrap();
        db.write_string(1, 4, "Botella").unwrap();
        db.write_datetime_with_format(1, 5, ExcelDateTime::from_ymd(2024, 8, 18).unwrap(), &date)
            .unwrap();
        db.write_number(1, 6, 3.5).unwrap();
        // Row 3 left empty on purpose; row 4 has a numeric name and a text ABV.
        db.write_number(3, 0, 1900).unwrap();
        db.write_string(3, 1, "´4").unwrap();
        db.write_string(3, 2, "Inglarerra").unwrap();

        workbook.save(path).unwrap();
    }

    #[test]
    fn reads_named_sheet_with_headers_dates_and_skips_empty_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.xlsx");
        write_fixture(&path);

        let sheet = read_sheet(&path, Some("DB")).unwrap();

        assert_eq!(sheet.headers.len(), 7);
        assert_eq!(sheet.headers[5], "Fecha\nBebido");
        assert_eq!(sheet.rows.len(), 2);
        assert_eq!(sheet.rows[0][0], Cell::Text("Estrella Galicia".into()));
        assert_eq!(sheet.rows[0][1], Cell::Number(0.055));
        assert_eq!(sheet.rows[0][3], Cell::Text("Hijos de Rivera".into()));
        assert_eq!(sheet.rows[0][5], Cell::Date("2024-08-18".into()));
        assert_eq!(sheet.rows[1][0], Cell::Number(1900.0));
        assert_eq!(sheet.rows[1][6], Cell::Empty);
    }

    #[test]
    fn reads_first_sheet_when_no_name_is_given() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collection.xlsx");
        write_fixture(&path);

        let sheet = read_sheet(&path, None).unwrap();

        assert_eq!(sheet.headers, vec!["Fermentación"]);
    }

    #[test]
    fn missing_file_or_sheet_is_an_import_error() {
        let dir = tempfile::tempdir().unwrap();
        let missing = read_sheet(&dir.path().join("nope.xlsx"), None).unwrap_err();
        assert_eq!(missing.code(), "IMPORT");

        let path = dir.path().join("collection.xlsx");
        write_fixture(&path);
        let no_sheet = read_sheet(&path, Some("Hoja1")).unwrap_err();
        assert_eq!(no_sheet.code(), "IMPORT");
        assert!(no_sheet.to_string().contains("Hoja1"));
    }
}
