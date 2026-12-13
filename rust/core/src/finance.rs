use crate::{fail, Entry, Filter, Ledger, Part, Result, Scenario, Tile};
use chrono::{Datelike, Days, Months, NaiveDate};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const MEASURES: &[&str] = &[
    "income",
    "spending",
    "cash flow",
    "budget",
    "budget actual",
    "budget variance",
    "balance",
    "debt",
    "net worth",
];
pub const GROUPS: &[&str] = &[
    "none", "month", "day", "category", "account", "project", "type",
];
pub const CHARTS: &[&str] = &[
    "metric",
    "line",
    "bar",
    "stacked bar",
    "donut",
    "table",
    "pivot",
];
pub fn valid_tile(tile: &Tile) -> bool {
    CHARTS.contains(&tile.chart.as_str())
        && (MEASURES.contains(&tile.measure.as_str()) || tile.measure.starts_with("custom:"))
        && GROUPS.contains(&tile.group.as_str())
        && (tile.column.is_empty() || GROUPS.contains(&tile.column.as_str()))
        && tile.width <= 2
}

fn signed(entry: &Entry, id: &str) -> i64 {
    match entry.kind.as_str() {
        "transfer" => {
            if entry.account == id {
                -entry.amount
            } else if entry.to.as_deref() == Some(id) {
                entry.amount
            } else {
                0
            }
        }
        "expense" if entry.account == id => -entry.amount,
        "income" | "refund" if entry.account == id => entry.amount,
        _ => 0,
    }
}
pub fn balance(ledger: &Ledger, id: &str, through: Option<NaiveDate>) -> i64 {
    let opening = ledger
        .accounts
        .iter()
        .find(|a| a.id == id)
        .map_or(0, |a| a.opening);
    opening
        + ledger
            .transactions
            .iter()
            .filter(|entry| through.is_none_or(|date| entry.date <= date))
            .map(|entry| signed(entry, id))
            .sum::<i64>()
}
pub fn liquid(ledger: &Ledger, through: NaiveDate) -> i64 {
    ledger
        .accounts
        .iter()
        .filter(|a| matches!(a.kind.as_str(), "cash" | "checking" | "savings"))
        .map(|a| balance(ledger, &a.id, Some(through)))
        .sum()
}
pub fn net_worth(ledger: &Ledger, through: NaiveDate) -> i64 {
    ledger
        .accounts
        .iter()
        .map(|a| balance(ledger, &a.id, Some(through)))
        .sum::<i64>()
        + ledger
            .assets
            .iter()
            .map(|a| {
                a.valuations
                    .iter()
                    .filter(|v| v.date <= through)
                    .max_by_key(|v| v.date)
                    .map_or(0, |v| v.amount)
            })
            .sum::<i64>()
}
pub fn cycle_start(date: NaiveDate, start_day: u32) -> NaiveDate {
    let current = date.with_day(start_day).unwrap_or(date);
    if date < current {
        current
            .checked_sub_months(Months::new(1))
            .unwrap_or(current)
    } else {
        current
    }
}

#[derive(Default, Serialize)]
pub struct Totals {
    pub income: i64,
    pub expense: i64,
    pub net: i64,
    pub categories: BTreeMap<String, i64>,
    pub sources: BTreeMap<String, i64>,
}
#[derive(Clone)]
struct Fact<'a> {
    entry: &'a Entry,
    category: &'a str,
    project: &'a str,
    amount: i64,
}

fn facts(ledger: &Ledger) -> Vec<Fact<'_>> {
    let mut rows = Vec::new();
    let mut refunds = HashMap::<&str, Vec<&Entry>>::new();
    for entry in &ledger.transactions {
        if entry.kind == "refund" {
            if let Some(original) = entry.original.as_deref() {
                refunds.entry(original).or_default().push(entry);
            }
        }
    }
    for entry in &ledger.transactions {
        if entry.kind == "refund" {
            continue;
        }
        let single = [Part {
            category: entry.category.clone().unwrap_or_default(),
            amount: entry.amount,
        }];
        let parts = entry.parts.as_deref().unwrap_or(&single);
        let mut linked = refunds.remove(entry.id.as_str()).unwrap_or_default();
        linked.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
        if let Some(split) = &entry.parts {
            for part in split {
                rows.push(Fact {
                    entry,
                    category: &part.category,
                    project: &entry.project,
                    amount: part.amount,
                });
            }
        } else {
            rows.push(Fact {
                entry,
                category: entry.category.as_deref().unwrap_or(""),
                project: &entry.project,
                amount: entry.amount,
            });
        }
        let mut previous = 0;
        for refund in linked {
            let mut start = 0;
            for (index, part) in parts.iter().enumerate() {
                let end = start + part.amount;
                let amount = (end.min(previous + refund.amount) - start.max(previous)).max(0);
                if amount > 0 {
                    let category = entry
                        .parts
                        .as_ref()
                        .map_or(entry.category.as_deref().unwrap_or(""), |p| {
                            &p[index].category
                        });
                    rows.push(Fact {
                        entry: refund,
                        category,
                        project: &entry.project,
                        amount,
                    });
                }
                start = end;
            }
            previous += refund.amount;
        }
    }
    rows
}
fn report_key<'a>(dimension: &str, row: &'a Fact<'_>) -> std::borrow::Cow<'a, str> {
    match dimension {
        "day" => row.entry.date.to_string().into(),
        "month" => row.entry.date.format("%Y-%m").to_string().into(),
        "category" => row.category.into(),
        "account" => row.entry.account.as_str().into(),
        "project" => row.project.into(),
        "type" => row.entry.kind.as_str().into(),
        _ => "Total".into(),
    }
}

fn includes(values: &[String], value: &str) -> bool {
    values.is_empty() || values.iter().any(|selected| selected == value)
}

fn account_selected(filter: &Filter, id: &str) -> bool {
    (filter.account.is_empty() || filter.account == id) && includes(&filter.slicers.account, id)
}

fn matches_kind(kind: &str, entry_kind: &str) -> bool {
    kind.is_empty()
        || kind == entry_kind
        || (kind == "spending" && matches!(entry_kind, "expense" | "refund"))
        || (kind == "cashflow" && entry_kind != "transfer")
}

fn matches_fact(row: &Fact<'_>, filter: &Filter, query: &str, base: &str) -> bool {
    let entry = row.entry;
    filter.from.is_none_or(|date| entry.date >= date)
        && filter.through.is_none_or(|date| entry.date <= date)
        && (account_selected(filter, &entry.account)
            || entry
                .to
                .as_deref()
                .is_some_and(|id| account_selected(filter, id)))
        && (filter.category.is_empty() || filter.category == row.category)
        && includes(&filter.slicers.category, row.category)
        && (filter.project.is_empty() || filter.project == row.project)
        && includes(&filter.slicers.project, row.project)
        && matches_kind(&filter.kind, &entry.kind)
        && (filter.slicers.kind.is_empty()
            || filter
                .slicers
                .kind
                .iter()
                .any(|kind| matches_kind(kind, &entry.kind)))
        && includes(
            &filter.slicers.currency,
            entry.foreign.as_ref().map_or(base, |f| &f.currency),
        )
        && filter.point.as_ref().is_none_or(|point| {
            report_key(&point.group, row) == point.row
                && (matches!(point.column_group.as_str(), "" | "none")
                    || report_key(&point.column_group, row) == point.column)
        })
        && (query.is_empty()
            || entry.name.to_lowercase().contains(query)
            || entry.note.to_lowercase().contains(query))
}
pub fn summarize(ledger: &Ledger, filter: &Filter) -> Totals {
    totals_from_facts(facts(ledger).into_iter().filter(|f| {
        matches_fact(
            f,
            filter,
            &filter.search.to_lowercase(),
            &ledger.settings.currency,
        )
    }))
}
pub fn summarize_ids(ledger: &Ledger, ids: &BTreeSet<&str>) -> Totals {
    totals_from_facts(
        facts(ledger)
            .into_iter()
            .filter(|row| ids.contains(row.entry.id.as_str())),
    )
}
fn totals_from_facts<'a>(rows: impl Iterator<Item = Fact<'a>>) -> Totals {
    let mut result = Totals::default();
    for row in rows {
        match row.entry.kind.as_str() {
            "income" => {
                result.income += row.amount;
                *result.sources.entry(row.category.into()).or_default() += row.amount;
            }
            "expense" | "refund" => {
                let amount = if row.entry.kind == "expense" {
                    row.amount
                } else {
                    -row.amount
                };
                result.expense += amount;
                *result.categories.entry(row.category.into()).or_default() += amount;
            }
            _ => (),
        }
    }
    result.net = result.income - result.expense;
    result
}
pub fn entry_ids(ledger: &Ledger, filter: &Filter) -> Vec<String> {
    let query = filter.search.to_lowercase();
    facts(ledger)
        .into_iter()
        .filter(|f| matches_fact(f, filter, &query, &ledger.settings.currency))
        .map(|f| f.entry.id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
#[derive(Clone, Debug, Serialize)]
pub struct Cell {
    pub row: String,
    pub column: String,
    pub amount: i64,
    pub ids: Vec<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub percentage: bool,
}
/// Filters outside a snapshot or budget measure's scope are left to the transaction tiles.
pub fn interactive_report_filter(filter: &Filter, measure: &str) -> Filter {
    let mut filter = filter.clone();
    if matches!(
        measure,
        "balance" | "net worth" | "debt" | "budget" | "budget actual" | "budget variance"
    ) {
        filter.point = None;
        filter.kind.clear();
        filter.search.clear();
        filter.project.clear();
        filter.slicers.project.clear();
        filter.slicers.kind.clear();
        filter.slicers.currency.clear();
        if matches!(measure, "budget" | "budget actual" | "budget variance") {
            filter.account.clear();
            filter.slicers.account.clear();
        } else {
            filter.category.clear();
            filter.slicers.category.clear();
        }
    }
    filter
}

pub fn report(
    ledger: &Ledger,
    filter: &Filter,
    measure: &str,
    group: &str,
    column: &str,
    today: NaiveDate,
) -> Result<Vec<Cell>> {
    if let Some(id) = measure.strip_prefix("custom:") {
        let measure = ledger
            .measures
            .iter()
            .find(|row| row.id == id)
            .ok_or("This saved calculation is unavailable.")?;
        return crate::calculate_measure(ledger, filter, measure, group, column, today);
    }
    if !MEASURES.contains(&measure)
        || !GROUPS.contains(&group)
        || (!column.is_empty() && !GROUPS.contains(&column))
    {
        return fail("Unsupported report options.");
    }
    if filter
        .from
        .zip(filter.through)
        .is_some_and(|(from, through)| from > through)
    {
        return fail("The start date must be on or before the end date.");
    }
    let filter = &interactive_report_filter(filter, measure);
    let query = filter.search.to_lowercase();
    let mut cells = BTreeMap::<(String, String), (i64, BTreeSet<String>)>::new();
    let range_end = filter.through.unwrap_or(today);
    let actual_end = range_end.min(today);
    if matches!(measure, "balance" | "net worth" | "debt") {
        if !filter.category.is_empty() || !filter.project.is_empty() {
            return fail("Balance measures use date and account filters.");
        }
        if !matches!(group, "none" | "month" | "day" | "account") || !matches!(column, "" | "none")
        {
            return fail("Balance measures can be grouped by date or account.");
        }
        let mut insert = |label: &str, date| {
            let is_debt_account = |id: &str| {
                ledger
                    .accounts
                    .iter()
                    .find(|a| a.id == id)
                    .is_some_and(|a| matches!(a.kind.as_str(), "card" | "loan"))
            };
            let selected = |id: &str| {
                account_selected(filter, id)
                    && (group != "account" || id == label)
                    && (measure != "debt" || is_debt_account(id))
            };
            let accounts = ledger.accounts.iter().filter(|a| selected(&a.id));
            let value = match measure {
                "net worth"
                    if group != "account"
                        && filter.account.is_empty()
                        && filter.slicers.account.is_empty() =>
                {
                    net_worth(ledger, date)
                }
                "debt" => accounts
                    .map(|a| -balance(ledger, &a.id, Some(date)).min(0))
                    .sum(),
                _ => accounts.map(|a| balance(ledger, &a.id, Some(date))).sum(),
            };
            let ids: BTreeSet<_> = ledger
                .transactions
                .iter()
                .filter(|t| {
                    t.date <= date
                        && (selected(&t.account) || t.to.as_deref().is_some_and(selected))
                })
                .map(|t| t.id.clone())
                .collect();
            cells.insert((label.into(), String::new()), (value, ids));
        };
        let start = filter
            .from
            .unwrap_or_else(|| {
                actual_end
                    .checked_sub_months(Months::new(5))
                    .unwrap_or(actual_end)
            })
            .max(
                actual_end
                    .checked_sub_days(Days::new(366))
                    .unwrap_or(actual_end),
            );
        if group == "account" {
            for account in ledger.accounts.iter().filter(|a| {
                account_selected(filter, &a.id)
                    && (measure != "debt" || matches!(a.kind.as_str(), "card" | "loan"))
            }) {
                insert(&account.id, actual_end);
            }
        } else if group == "day" || group == "month" {
            let mut date = start;
            while date <= actual_end {
                let label = if group == "day" {
                    date.to_string()
                } else {
                    date.format("%Y-%m").to_string()
                };
                insert(&label, date);
                let Some(next) = date.succ_opt() else {
                    break;
                };
                date = next;
            }
        } else {
            insert("Total", actual_end);
        }
    } else {
        let budget = matches!(measure, "budget" | "budget actual" | "budget variance");
        if budget
            && (!matches!(group, "none" | "month" | "category")
                || !matches!(column, "" | "none" | "month" | "category")
                || group == column && group != "none"
                || !filter.account.is_empty()
                || !filter.project.is_empty())
        {
            return fail("Budget analysis supports distinct month and category axes.");
        }
        let key = |dimension: &str, row: &Fact<'_>| {
            if dimension == "month" && budget {
                cycle_start(row.entry.date, ledger.settings.start_day)
                    .format("%Y-%m")
                    .to_string()
            } else {
                report_key(dimension, row).into_owned()
            }
        };
        for row in facts(ledger)
            .into_iter()
            .filter(|f| matches_fact(f, filter, &query, &ledger.settings.currency))
        {
            let amount = match (measure, row.entry.kind.as_str()) {
                ("income" | "cash flow", "income")
                | ("spending" | "budget actual", "expense")
                | ("cash flow" | "budget variance", "refund") => row.amount,
                ("spending" | "budget actual", "refund")
                | ("cash flow" | "budget variance", "expense") => -row.amount,
                _ => continue,
            };
            let value = cells
                .entry((
                    key(group, &row),
                    if matches!(column, "" | "none") {
                        String::new()
                    } else {
                        key(column, &row)
                    },
                ))
                .or_default();
            value.0 += amount;
            value.1.insert(row.entry.id.clone());
        }
        if matches!(measure, "budget" | "budget variance") {
            let mut cycle =
                cycle_start(filter.from.unwrap_or(range_end), ledger.settings.start_day);
            let through = cycle_start(range_end, ledger.settings.start_day);
            if through.signed_duration_since(cycle).num_days() > 36_600 {
                return fail("Choose a budget range of 100 years or less.");
            }
            while cycle <= through {
                for budget_row in &ledger.budgets {
                    if !includes(&filter.slicers.category, &budget_row.category) {
                        continue;
                    }
                    if group == "category" || column == "category" {
                        if budget_row.category.is_empty()
                            || (!filter.category.is_empty()
                                && filter.category != budget_row.category)
                        {
                            continue;
                        }
                    } else if (filter.slicers.category.is_empty() || !filter.category.is_empty())
                        && budget_row.category != filter.category
                    {
                        continue;
                    }
                    let budget_key = |axis| match axis {
                        "month" => cycle.format("%Y-%m").to_string(),
                        "category" => budget_row.category.clone(),
                        _ => String::new(),
                    };
                    let row = if group == "none" {
                        "Total".into()
                    } else {
                        budget_key(group)
                    };
                    cells.entry((row, budget_key(column))).or_default().0 += budget_row.amount;
                }
                let Some(next) = cycle.checked_add_months(Months::new(1)) else {
                    break;
                };
                cycle = next;
            }
        }
    }
    Ok(cells
        .into_iter()
        .map(|((row, column), (amount, ids))| Cell {
            row,
            column,
            amount,
            ids: ids.into_iter().collect(),
            percentage: false,
        })
        .collect())
}

pub fn occurrence(start: NaiveDate, interval: &str, index: u32) -> Option<NaiveDate> {
    match interval {
        "weekly" => start.checked_add_days(Days::new(7 * u64::from(index))),
        "biweekly" => start.checked_add_days(Days::new(14 * u64::from(index))),
        "monthly" => start.checked_add_months(Months::new(index)),
        "quarterly" => start.checked_add_months(Months::new(index.checked_mul(3)?)),
        "yearly" => start.checked_add_months(Months::new(index.checked_mul(12)?)),
        _ => None,
    }
}
pub fn occurrences(
    start: NaiveDate,
    cadence: &str,
    from: NaiveDate,
    through: NaiveDate,
) -> Vec<NaiveDate> {
    let days = from.signed_duration_since(start).num_days().max(0);
    let months = ((from.year() - start.year()) * 12 + from.month() as i32 - start.month() as i32)
        .max(0) as u32;
    let first = match cadence {
        "weekly" => (days / 7) as u32,
        "biweekly" => (days / 14) as u32,
        "monthly" => months,
        "quarterly" => months / 3,
        "yearly" => months / 12,
        _ => return Vec::new(),
    };
    (first.saturating_sub(1)..)
        .map_while(|i| occurrence(start, cadence, i))
        .take_while(|date| *date <= through)
        .filter(|date| *date >= from)
        .collect()
}
#[derive(Serialize)]
pub struct ForecastPoint {
    pub date: NaiveDate,
    pub baseline: i64,
    pub scenario: i64,
}
pub fn forecast(
    ledger: &Ledger,
    today: NaiveDate,
    scenario: Option<&Scenario>,
) -> Vec<ForecastPoint> {
    let Some(end) = today.checked_add_days(Days::new(90)) else {
        return Vec::new();
    };
    let mut upcoming = BTreeMap::<NaiveDate, i64>::new();
    let liquid_accounts: BTreeSet<_> = ledger
        .accounts
        .iter()
        .filter(|a| matches!(a.kind.as_str(), "cash" | "checking" | "savings"))
        .map(|a| a.id.as_str())
        .collect();
    let paid: BTreeSet<_> = ledger
        .transactions
        .iter()
        .filter_map(|t| Some((t.bill_id.as_deref()?, t.due?)))
        .collect();
    for bill in ledger
        .bills
        .iter()
        .filter(|b| liquid_accounts.contains(b.account.as_str()))
    {
        for date in occurrences(bill.start, &bill.interval, today, end) {
            if !paid.contains(&(bill.id.as_str(), date)) {
                *upcoming.entry(date).or_default() += if bill.kind == "paycheck" {
                    bill.amount
                } else {
                    -bill.amount
                };
            }
        }
    }
    for plan in &ledger.debt_plans {
        for date in occurrences(plan.start, &plan.interval, today, end) {
            *upcoming.entry(date).or_default() -= plan.amount;
        }
    }
    for entry in ledger
        .transactions
        .iter()
        .filter(|t| t.date > today && t.date <= end)
    {
        *upcoming.entry(entry.date).or_default() += liquid_accounts
            .iter()
            .map(|id| signed(entry, id))
            .sum::<i64>();
    }
    let mut baseline = liquid(ledger, today);
    let mut delta = 0;
    (0..=90)
        .filter_map(|day| today.checked_add_days(Days::new(day)))
        .map(|date| {
            baseline += upcoming.get(&date).copied().unwrap_or(0);
            delta += scenario
                .into_iter()
                .flat_map(|s| s.changes.iter())
                .filter(|c| c.date == date)
                .map(|c| c.amount)
                .sum::<i64>();
            ForecastPoint {
                date,
                baseline,
                scenario: baseline + delta,
            }
        })
        .collect()
}

pub fn statement_ids(ledger: &Ledger, account: &str, through: NaiveDate) -> Vec<String> {
    ledger
        .transactions
        .iter()
        .filter(|e| e.date <= through && (e.account == account || e.to.as_deref() == Some(account)))
        .map(|e| e.id.clone())
        .collect()
}
pub fn can_edit(ledger: &Ledger, entry: &str) -> Result<()> {
    if ledger
        .reconciliations
        .iter()
        .any(|r| r.entries.iter().any(|id| id == entry))
    {
        return fail("Reopen the statement before changing this transaction.");
    }
    Ok(())
}
