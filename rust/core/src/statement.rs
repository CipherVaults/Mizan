use crate::{decimal, fail, parse_amount, Entry, Filter, Ledger, Result};
use calamine::{open_workbook_from_rs, Data, Reader, Xlsx};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, io::Cursor};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mapping {
    pub date: usize,
    pub description: usize,
    pub amount: usize,
    #[serde(default)]
    pub invert: bool,
    #[serde(default)]
    pub day_first: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ImportProfile {
    pub id: String,
    pub name: String,
    pub date: String,
    pub description: String,
    pub amount: String,
    pub day_first: bool,
    pub invert: bool,
}

impl ImportProfile {
    pub fn valid(&self) -> bool {
        let fields = [&self.date, &self.description, &self.amount];
        fields
            .iter()
            .all(|f| !f.trim().is_empty() && f.len() <= 512)
            && fields.into_iter().collect::<BTreeSet<_>>().len() == 3
    }

    pub fn mapping(&self, headers: &[String]) -> Result<Mapping> {
        let lookup = |header: &str| {
            let mut matches = headers
                .iter()
                .enumerate()
                .filter(|(_, h)| h.trim() == header);
            match (matches.next(), matches.next()) {
                (Some((index, _)), None) => Ok(index),
                _ => Err(format!(
                    "The import profile needs exactly one column named {header}."
                )),
            }
        };
        Ok(Mapping {
            date: lookup(&self.date)?,
            description: lookup(&self.description)?,
            amount: lookup(&self.amount)?,
            invert: self.invert,
            day_first: self.day_first,
        })
    }

    pub fn from_mapping(
        id: String,
        name: String,
        headers: &[String],
        mapping: &Mapping,
    ) -> Result<Self> {
        let field = |index| {
            headers
                .get(index)
                .map(|h: &String| h.trim().to_owned())
                .ok_or("Select a valid statement column.")
        };
        let profile = Self {
            id,
            name,
            date: field(mapping.date)?,
            description: field(mapping.description)?,
            amount: field(mapping.amount)?,
            day_first: mapping.day_first,
            invert: mapping.invert,
        };
        profile.mapping(headers)?;
        if !profile.valid() {
            return fail("Choose three distinct statement columns.");
        }
        Ok(profile)
    }
}

const MAX_STATEMENT_BYTES: usize = 8 * 1024 * 1024;

fn open_statement_workbook(bytes: &[u8]) -> Result<Xlsx<Cursor<&[u8]>>> {
    if bytes.is_empty() || bytes.len() > MAX_STATEMENT_BYTES {
        return fail("Choose an Excel workbook up to 8 MiB.");
    }
    let mut archive =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "Invalid Excel workbook.")?;
    if archive.len() > 512 {
        return fail("This workbook contains too many files.");
    }
    let mut size = 0u64;
    for index in 0..archive.len() {
        let file = archive
            .by_index_raw(index)
            .map_err(|_| "Invalid Excel workbook.")?;
        size = size.saturating_add(file.size());
        if size > 32 * 1024 * 1024 {
            return fail("This workbook is too large after decompression.");
        }
    }
    open_workbook_from_rs(Cursor::new(bytes))
        .map_err(|e| format!("Cannot open the Excel workbook: {e}"))
}

pub fn statement_sheets(bytes: &[u8]) -> Result<Vec<String>> {
    let names = open_statement_workbook(bytes)?.sheet_names();
    if names.is_empty() {
        return fail("This workbook has no worksheets.");
    }
    Ok(names)
}

pub fn statement_sheet_csv(bytes: &[u8], sheet: &str) -> Result<String> {
    let mut workbook = open_statement_workbook(bytes)?;
    let range = workbook
        .worksheet_range(sheet)
        .map_err(|e| format!("Cannot read the worksheet: {e}"))?;
    let (rows, columns) = range.get_size();
    if rows < 2
        || !(3..=256).contains(&columns)
        || rows > 50_000
        || rows.saturating_mul(columns) > 500_000
    {
        return fail("Choose a worksheet with a header row and up to 50,000 rows and 256 columns.");
    }
    let mut writer = csv::Writer::from_writer(Vec::new());
    for (index, row) in range.rows().enumerate() {
        if index != 0 && row.iter().all(|cell| cell == &Data::Empty) {
            continue;
        }
        writer
            .write_record(row.iter().map(|cell| {
                match cell {
                    Data::DateTime(date) => date
                        .as_datetime()
                        .map(|d| d.date().to_string())
                        .unwrap_or_default(),
                    Data::DateTimeIso(date) => date.split('T').next().unwrap_or(date).into(),
                    other => other.to_string(),
                }
            }))
            .map_err(|e| e.to_string())?;
        if writer.get_ref().len() > MAX_STATEMENT_BYTES {
            return fail("This worksheet exceeds 8 MiB of statement data.");
        }
    }
    let data = writer.into_inner().map_err(|e| e.to_string())?;
    bounded(std::str::from_utf8(&data).map_err(|e| e.to_string())?).map(str::to_owned)
}
#[derive(Debug, Serialize)]
pub struct StatementRow {
    pub row: usize,
    pub date: NaiveDate,
    pub name: String,
    pub amount: i64,
    pub suggestion: String,
    pub matches: Vec<String>,
    pub repeated_in_file: bool,
}
pub fn statement_headers(text: &str) -> Result<Vec<String>> {
    let text = bounded(text)?;
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    reader
        .headers()
        .map(|r| r.iter().map(String::from).collect())
        .map_err(|e| format!("Cannot read CSV headers: {e}"))
}
fn bounded(text: &str) -> Result<&str> {
    if text.len() > MAX_STATEMENT_BYTES {
        return fail("This statement exceeds 8 MiB.");
    }
    Ok(text.trim_start_matches('\u{feff}'))
}
pub fn statement_preview(
    ledger: &Ledger,
    account: &str,
    text: &str,
    mapping: &Mapping,
) -> Result<Vec<StatementRow>> {
    let text = bounded(text)?;
    if !ledger.accounts.iter().any(|a| a.id == account) {
        return fail("Select an account for this statement.");
    }
    if [mapping.date, mapping.description, mapping.amount]
        .into_iter()
        .collect::<BTreeSet<_>>()
        .len()
        != 3
    {
        return fail("Choose three distinct statement columns.");
    }
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let mut rows = Vec::new();
    let mut signatures = BTreeSet::new();
    for (index, record) in reader.records().enumerate() {
        let row = index + 2;
        let record = record.map_err(|error| format!("CSV row {row}: {error}"))?;
        let value = |index| {
            record
                .get(index)
                .map(str::trim)
                .ok_or_else(|| format!("CSV row {row} is missing a mapped column."))
        };
        let date_text = value(mapping.date)?;
        let date = NaiveDate::parse_from_str(date_text, "%Y-%m-%d")
            .or_else(|_| {
                NaiveDate::parse_from_str(
                    date_text,
                    if mapping.day_first {
                        "%d/%m/%Y"
                    } else {
                        "%m/%d/%Y"
                    },
                )
            })
            .map_err(|_| format!("CSV row {row} needs a valid date."))?;
        let name: String = value(mapping.description)?.chars().take(100).collect();
        if name.is_empty() {
            return fail(&format!("CSV row {row} needs a description."));
        }
        let mut amount = parse_amount(value(mapping.amount)?)
            .map_err(|message| format!("CSV row {row}: {message}"))?;
        if mapping.invert {
            amount = -amount;
        }
        if amount == 0 {
            continue;
        }
        let phrase = name.to_lowercase();
        let suggestion = ledger
            .rules
            .iter()
            .find(|r| {
                phrase.contains(&r.contains.to_lowercase())
                    && ledger
                        .categories
                        .iter()
                        .any(|c| c.id == r.category && !c.archived)
            })
            .map(|r| r.category.clone())
            .unwrap_or_else(|| {
                if amount < 0 {
                    "other".to_string()
                } else {
                    "other-income".to_string()
                }
            });
        let matches = ledger
            .transactions
            .iter()
            .filter(|entry| {
                entry.date == date
                    && if entry.account == account {
                        match entry.kind.as_str() {
                            "expense" | "transfer" => -entry.amount == amount,
                            _ => entry.amount == amount,
                        }
                    } else {
                        entry.kind == "transfer"
                            && entry.to.as_deref() == Some(account)
                            && entry.amount == amount
                    }
            })
            .map(|entry| entry.id.clone())
            .collect();
        let repeated_in_file = !signatures.insert((date, amount, phrase));
        rows.push(StatementRow {
            row,
            date,
            name,
            amount,
            suggestion,
            matches,
            repeated_in_file,
        });
    }
    Ok(rows)
}

pub fn csv_export(ledger: &Ledger, filter: &Filter) -> Result<Vec<u8>> {
    csv_export_selected(ledger, filter, None)
}

pub fn csv_export_selected(
    ledger: &Ledger,
    filter: &Filter,
    selection: Option<&std::collections::BTreeSet<String>>,
) -> Result<Vec<u8>> {
    use crate::entry_ids;
    let ids = entry_ids(ledger, filter);
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer
        .write_record([
            "Date",
            "Type",
            "Description",
            "Ledger amount",
            "Ledger currency",
            "Original amount",
            "Original currency",
            "Exchange rate",
            "Account",
            "To account",
            "Category",
            "Category split",
            "Project",
            "Note",
            "ID",
            "Original expense ID",
            "Scheduled date",
        ])
        .map_err(|e| e.to_string())?;
    let mut entries: Vec<&Entry> = ledger
        .transactions
        .iter()
        .filter(|e| {
            ids.binary_search(&e.id).is_ok() && selection.is_none_or(|ids| ids.contains(&e.id))
        })
        .collect();
    entries.sort_by(|a, b| (b.date, b.created, &b.id).cmp(&(a.date, a.created, &a.id)));
    let account = |id: &str| {
        ledger
            .accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.name.as_str())
            .unwrap_or("")
    };
    let category = |id: &str| {
        ledger
            .categories
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.name.as_str())
            .unwrap_or("")
    };
    for e in entries {
        let currency = e
            .foreign
            .as_ref()
            .map_or(ledger.settings.currency.as_str(), |f| &f.currency);
        let split = e
            .parts
            .as_ref()
            .map(|parts| {
                parts
                    .iter()
                    .map(|p| format!("{}: {}", category(&p.category), decimal(p.amount)))
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .unwrap_or_default();
        writer
            .write_record([
                e.date.to_string(),
                e.kind.clone(),
                spreadsheet_text(&e.name),
                decimal(e.amount),
                ledger.settings.currency.clone(),
                decimal(e.entered()),
                currency.into(),
                e.foreign
                    .as_ref()
                    .map(|f| f.rate.to_string())
                    .unwrap_or_default(),
                spreadsheet_text(account(&e.account)),
                spreadsheet_text(e.to.as_deref().map(account).unwrap_or("")),
                spreadsheet_text(e.category.as_deref().map(category).unwrap_or("")),
                spreadsheet_text(&split),
                spreadsheet_text(
                    ledger
                        .projects
                        .iter()
                        .find(|p| p.id == e.project)
                        .map(|p| p.name.as_str())
                        .unwrap_or(""),
                ),
                spreadsheet_text(&e.note),
                spreadsheet_text(&e.id),
                spreadsheet_text(e.original.as_deref().unwrap_or("")),
                e.due.map(|date| date.to_string()).unwrap_or_default(),
            ])
            .map_err(|err| err.to_string())?;
    }
    writer.into_inner().map_err(|e| e.to_string())
}
pub fn spreadsheet_text(text: &str) -> String {
    if text
        .trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
        .starts_with(['=', '+', '-', '@'])
    {
        format!("'{text}")
    } else {
        text.into()
    }
}
