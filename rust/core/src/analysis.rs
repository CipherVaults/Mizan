use crate::{fail, forecast, money, occurrence, report, Cell, Filter, Ledger, Result};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const CALCULATION_INPUTS: &[&str] =
    &["income", "spending", "cash flow", "budget", "budget actual"];
pub const CALCULATION_OPERATIONS: &[&str] =
    &["difference", "sum", "percentage", "trailing 3 months"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AnalysisMeasure {
    pub id: String,
    pub name: String,
    pub operation: String,
    pub left: String,
    #[serde(default)]
    pub right: String,
}

impl AnalysisMeasure {
    pub fn valid(&self) -> bool {
        CALCULATION_INPUTS.contains(&self.left.as_str())
            && CALCULATION_OPERATIONS.contains(&self.operation.as_str())
            && (self.operation == "trailing 3 months"
                || CALCULATION_INPUTS.contains(&self.right.as_str()))
    }
}

pub fn measure_is_percentage(ledger: &Ledger, measure: &str) -> bool {
    measure.strip_prefix("custom:").is_some_and(|id| {
        ledger
            .measures
            .iter()
            .any(|m| m.id == id && m.operation == "percentage")
    })
}

pub(crate) fn calculate_measure(
    ledger: &Ledger,
    filter: &Filter,
    measure: &AnalysisMeasure,
    group: &str,
    column: &str,
    today: NaiveDate,
) -> Result<Vec<Cell>> {
    if !measure.valid() {
        return fail("This calculation is unsupported.");
    }
    if measure.operation == "trailing 3 months" {
        let through = filter.through.unwrap_or(today);
        let from = filter.from.unwrap_or(through);
        if from > through {
            return fail("The start date must be on or before the end date.");
        }
        let window = |through: NaiveDate, group, column| {
            let first = through
                .with_day(1)
                .and_then(|d| d.checked_sub_months(chrono::Months::new(2)))
                .ok_or("Choose a supported end date.")?;
            let mut period = filter.clone();
            period.from = Some(first);
            period.through = Some(through);
            report(ledger, &period, &measure.left, group, column, today)
        };
        if group == "month" && column == "month" || group == "day" || column == "day" {
            return fail("Use at most one month axis for a trailing monthly calculation.");
        }
        if group != "month" && column != "month" {
            return window(through, group, column);
        }
        if (through - from).num_days() > 36_600 {
            return fail("Choose a report range of 100 years or less.");
        }
        let mut month = from.with_day(1).ok_or("Choose a supported start date.")?;
        let mut cells = Vec::new();
        while month <= through {
            let next = month.checked_add_months(chrono::Months::new(1));
            let end = next
                .and_then(|d| d.pred_opt())
                .map_or(through, |d| d.min(through));
            let label = month.format("%Y-%m").to_string();
            for mut cell in window(
                end,
                if group == "month" { "none" } else { group },
                if column == "month" { "none" } else { column },
            )? {
                if group == "month" {
                    cell.row = label.clone();
                } else {
                    cell.column = label.clone();
                }
                cells.push(cell);
            }
            let Some(next) = next else {
                break;
            };
            month = next;
        }
        return Ok(cells);
    }
    let mut values = BTreeMap::<_, (i64, i64, BTreeSet<_>)>::new();
    for (operand, input) in [&measure.left, &measure.right].into_iter().enumerate() {
        for cell in report(ledger, filter, input, group, column, today)? {
            let row = values.entry((cell.row, cell.column)).or_default();
            if operand == 0 {
                row.0 = cell.amount;
            } else {
                row.1 = cell.amount;
            }
            row.2.extend(cell.ids);
        }
    }
    Ok(values
        .into_iter()
        .filter_map(|((row, column), (left, right, ids))| {
            let amount = match measure.operation.as_str() {
                "sum" => left.checked_add(right)?,
                "difference" => left.checked_sub(right)?,
                "percentage" if right != 0 => {
                    i64::try_from(i128::from(left) * 10_000 / i128::from(right)).ok()?
                }
                _ => return None,
            };
            Some(Cell {
                row,
                column,
                amount,
                ids: ids.into_iter().collect(),
                percentage: measure.operation == "percentage",
            })
        })
        .collect())
}

use chrono::Datelike;

#[derive(Debug, Serialize)]
pub struct ScenarioSummary {
    pub name: String,
    pub lowest: i64,
    pub low_date: NaiveDate,
    pub ending: i64,
    pub change: i64,
}

pub fn compare_scenarios(ledger: &Ledger, date: NaiveDate) -> Vec<ScenarioSummary> {
    std::iter::once(None)
        .chain(ledger.scenarios.iter().map(Some))
        .filter_map(|scenario| {
            let points = forecast(ledger, date, scenario);
            let low = points.iter().min_by_key(|p| p.scenario)?;
            let last = points.last()?;
            Some(ScenarioSummary {
                name: scenario.map_or_else(|| "Baseline".into(), |s| s.name.clone()),
                lowest: low.scenario,
                low_date: low.date,
                ending: last.scenario,
                change: last.scenario - last.baseline,
            })
        })
        .collect()
}

#[derive(Debug, Serialize)]
pub struct SavingsPlan {
    pub remaining: i64,
    pub payments: u32,
    pub monthly: i64,
    pub last: NaiveDate,
}

pub fn savings_goal_seek(
    target: i64,
    saved: i64,
    first: NaiveDate,
    deadline: NaiveDate,
) -> Result<SavingsPlan> {
    if target <= 0 || saved < 0 || !money(target) || !money(saved) || first > deadline {
        return fail("Enter valid savings amounts and a first payment on or before the deadline.");
    }
    if (deadline - first).num_days() > 36_524 {
        return fail("Choose a savings deadline within 100 years.");
    }
    let mut payments = 0;
    let mut last = first;
    while let Some(date) = occurrence(first, "monthly", payments).filter(|date| *date <= deadline) {
        payments += 1;
        last = date;
    }
    let remaining = (target - saved).max(0);
    let monthly = (remaining + i64::from(payments) - 1) / i64::from(payments);
    Ok(SavingsPlan {
        remaining,
        payments,
        monthly,
        last,
    })
}
