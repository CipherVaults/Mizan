use crate::*;
use chrono::NaiveDate;
use serde::Serialize;
use serde_json::Value;
use wasm_bindgen::prelude::*;

fn parse<T: serde::de::DeserializeOwned>(value: &str) -> Result<T> {
    serde_json::from_str(value).map_err(|e| e.to_string())
}
fn json<T: Serialize>(result: Result<T>) -> std::result::Result<String, JsValue> {
    let parsed = result.map_err(|error| JsValue::from_str(&error))?;
    serde_json::to_string(&parsed).map_err(|error| JsValue::from_str(&error.to_string()))
}
#[wasm_bindgen]
pub fn calculate(ledger_json: &str, query_json: &str) -> std::result::Result<String, JsValue> {
    json(run(ledger_json, query_json))
}

#[wasm_bindgen]
pub fn statement_workbook(
    bytes: &[u8],
    sheet: Option<String>,
) -> std::result::Result<String, JsValue> {
    match sheet {
        Some(sheet) => statement_sheet_csv(bytes, &sheet).map_err(|e| JsValue::from_str(&e)),
        None => json(statement_sheets(bytes)),
    }
}
fn run(ledger_json: &str, query_json: &str) -> Result<Value> {
    let ledger = Ledger::from_json(ledger_json)?;
    let q: Value = parse(query_json)?;
    let text = |key| q[key].as_str().unwrap_or("");
    let date = |key| {
        text(key)
            .parse::<NaiveDate>()
            .map_err(|_| "Invalid date.".to_string())
    };
    let filter = || {
        serde_json::from_value::<Filter>(
            q.get("filter")
                .cloned()
                .unwrap_or_else(|| serde_json::json!({})),
        )
        .map_err(|e| e.to_string())
    };
    let value = match text("op") {
        "validate" => serde_json::to_value(ledger),
        "balance" => serde_json::to_value(balance(
            &ledger,
            text("account"),
            if text("date").is_empty() {
                None
            } else {
                Some(date("date")?)
            },
        )),
        "summary" => serde_json::to_value(summarize(&ledger, &filter()?)),
        "summary-ids" => {
            let ids = q["ids"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            serde_json::to_value(summarize_ids(&ledger, &ids))
        }
        "entries" => serde_json::to_value(entry_ids(&ledger, &filter()?)),
        "report" => serde_json::to_value(report(
            &ledger,
            &filter()?,
            text("measure"),
            text("group"),
            text("column"),
            date("date")?,
        )?),
        "forecast" => serde_json::to_value(forecast(
            &ledger,
            date("date")?,
            ledger.scenarios.iter().find(|s| s.id == text("scenario")),
        )),
        "compare-scenarios" => serde_json::to_value(compare_scenarios(&ledger, date("date")?)),
        "seek-savings" => serde_json::to_value(savings_goal_seek(
            parse_amount(text("target"))?,
            parse_amount(text("saved"))?,
            date("first")?,
            date("deadline")?,
        )?),
        "import-profile" => {
            let profile = ledger
                .import_profiles
                .iter()
                .find(|p| p.id == text("id"))
                .ok_or("This import profile is unavailable.")?;
            serde_json::to_value(profile.mapping(&statement_headers(text("statement"))?)?)
        }
        "net-worth" => serde_json::to_value(net_worth(&ledger, date("date")?)),
        "statement-ids" => {
            serde_json::to_value(statement_ids(&ledger, text("account"), date("date")?))
        }
        "check-edit" => {
            can_edit(&ledger, text("id"))?;
            Ok(Value::Null)
        }
        "merge-preview" => serde_json::to_value(preview_merge(
            &ledger,
            &Ledger::from_json(text("incoming"))?,
        )?),
        "merge" => {
            let choices = serde_json::from_value::<Vec<bool>>(q["choices"].clone())
                .map_err(|e| e.to_string())?;
            serde_json::to_value(merge(
                &ledger,
                &Ledger::from_json(text("incoming"))?,
                &choices,
            )?)
        }
        "csv-headers" => serde_json::to_value(statement_headers(text("statement"))?),
        "csv-preview" => {
            let mapping = serde_json::from_value::<Mapping>(q["mapping"].clone())
                .map_err(|e| e.to_string())?;
            serde_json::to_value(statement_preview(
                &ledger,
                text("account"),
                text("statement"),
                &mapping,
            )?)
        }
        "csv-export" => serde_json::to_value(
            String::from_utf8(csv_export(&ledger, &filter()?)?).map_err(|e| e.to_string())?,
        ),
        "month-export" => serde_json::to_value(month_export(&ledger, text("id"), text("format"))?),
        _ => return fail("Unsupported calculation."),
    };
    value.map_err(|e| e.to_string())
}
