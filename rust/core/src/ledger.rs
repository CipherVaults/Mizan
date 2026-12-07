use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const LIMIT: i64 = 99_999_999_999;
pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub currency: String,
    pub date_style: String,
    pub theme: String,
    pub start_day: u32,
    pub hide: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            currency: "EGP".into(),
            date_style: "short".into(),
            theme: "system".into(),
            start_day: 1,
            hide: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Account {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub opening: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub icon: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub color: u8,
    pub archived: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Part {
    pub category: String,
    pub amount: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Foreign {
    pub currency: String,
    pub amount: i64,
    pub rate: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<i64>>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub amount: i64,
    pub account: String,
    pub date: NaiveDate,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts: Option<Vec<Part>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreign: Option<Foreign>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bill_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<u64>,
}
impl Entry {
    pub fn entered(&self) -> i64 {
        self.foreign.as_ref().map_or(self.amount, |f| f.amount)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Bill {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub amount: i64,
    pub start: NaiveDate,
    pub interval: String,
    pub account: String,
    pub category: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Budget {
    pub id: String,
    pub category: String,
    pub amount: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Goal {
    pub id: String,
    pub name: String,
    pub target: i64,
    pub date: String,
    pub contributions: Vec<Contribution>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Contribution {
    pub id: String,
    pub amount: i64,
    pub date: NaiveDate,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub budget: i64,
    pub note: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Asset {
    pub id: String,
    pub name: String,
    pub valuations: Vec<Valuation>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Valuation {
    pub date: NaiveDate,
    pub amount: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DebtPlan {
    pub id: String,
    pub name: String,
    pub account: String,
    pub from: String,
    pub amount: i64,
    pub start: NaiveDate,
    pub interval: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Rule {
    pub id: String,
    pub contains: String,
    pub category: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Reconciliation {
    pub id: String,
    pub account: String,
    pub date: NaiveDate,
    pub balance: i64,
    pub entries: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Scenario {
    pub id: String,
    pub name: String,
    pub changes: Vec<ScenarioChange>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ScenarioChange {
    pub date: NaiveDate,
    pub amount: i64,
    pub name: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Filter {
    pub from: Option<NaiveDate>,
    pub through: Option<NaiveDate>,
    pub account: String,
    pub category: String,
    pub project: String,
    pub kind: String,
    pub search: String,
    #[serde(skip_serializing_if = "Slicers::is_empty")]
    pub slicers: Slicers,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point: Option<ReportPoint>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Slicers {
    pub account: Vec<String>,
    pub category: Vec<String>,
    pub project: Vec<String>,
    pub kind: Vec<String>,
    pub currency: Vec<String>,
}

impl Slicers {
    pub fn is_empty(&self) -> bool {
        self.account.is_empty()
            && self.category.is_empty()
            && self.project.is_empty()
            && self.kind.is_empty()
            && self.currency.is_empty()
    }

    pub fn values_mut(&mut self, dimension: &str) -> Option<&mut Vec<String>> {
        match dimension {
            "account" => Some(&mut self.account),
            "category" => Some(&mut self.category),
            "project" => Some(&mut self.project),
            "kind" => Some(&mut self.kind),
            "currency" => Some(&mut self.currency),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReportPoint {
    pub group: String,
    pub row: String,
    #[serde(default)]
    pub column_group: String,
    #[serde(default)]
    pub column: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Tile {
    pub id: String,
    pub title: String,
    pub chart: String,
    pub measure: String,
    pub group: String,
    #[serde(default)]
    pub column: String,
    #[serde(default)]
    pub width: u8,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Report {
    pub id: String,
    pub name: String,
    pub filter: Filter,
    pub tiles: Vec<Tile>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MonthClose {
    pub id: String,
    pub period: String,
    pub date: NaiveDate,
    pub income: i64,
    pub expense: i64,
    pub net_worth: i64,
    pub notes: String,
    #[serde(default)]
    pub accounts: BTreeMap<String, i64>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Ledger {
    pub version: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_catalog: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category_catalog: Option<u8>,
    pub settings: Settings,
    pub accounts: Vec<Account>,
    pub categories: Vec<Category>,
    pub transactions: Vec<Entry>,
    pub bills: Vec<Bill>,
    pub budgets: Vec<Budget>,
    pub goals: Vec<Goal>,
    pub projects: Vec<Project>,
    pub favorites: Vec<Entry>,
    pub notes: BTreeMap<String, String>,
    #[serde(default)]
    pub assets: Vec<Asset>,
    #[serde(default)]
    pub debt_plans: Vec<DebtPlan>,
    #[serde(default)]
    pub rules: Vec<Rule>,
    #[serde(default)]
    pub reconciliations: Vec<Reconciliation>,
    #[serde(default)]
    pub scenarios: Vec<Scenario>,
    #[serde(default)]
    pub reports: Vec<Report>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub measures: Vec<crate::AnalysisMeasure>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub import_profiles: Vec<crate::ImportProfile>,
    #[serde(default)]
    pub month_closes: Vec<MonthClose>,
    #[serde(default)]
    pub tombstones: BTreeMap<String, Vec<String>>,
}
impl Ledger {
    pub fn from_json(text: &str) -> Result<Self> {
        let mut ledger: Self =
            serde_json::from_str(text).map_err(|e| format!("Invalid Mizan ledger: {e}"))?;
        ledger.validate()?;
        ledger.version = 2;
        Ok(ledger)
    }
    pub fn validate(&self) -> Result<()> {
        if !matches!(self.version, 1 | 2)
            || !currency(&self.settings.currency)
            || !(1..=28).contains(&self.settings.start_day)
            || !matches!(self.settings.date_style.as_str(), "short" | "long" | "iso")
            || !matches!(self.settings.theme.as_str(), "system" | "light" | "dark")
        {
            return fail("The ledger settings or version are unsupported.");
        }
        let accounts = keys(self.accounts.iter().map(|a| a.id.as_str()))?;
        let cats = keys(self.categories.iter().map(|c| c.id.as_str()))?;
        let projects = keys(self.projects.iter().map(|p| p.id.as_str()))?;
        if accounts.is_empty()
            || self.accounts.iter().any(|a| {
                !name(&a.name)
                    || !money(a.opening)
                    || !matches!(
                        a.kind.as_str(),
                        "cash" | "checking" | "savings" | "card" | "loan"
                    )
            })
        {
            return fail("An account is invalid.");
        }
        if self.categories.iter().any(|c| {
            !name(&c.name) || c.color > 7 || !matches!(c.kind.as_str(), "expense" | "income")
        }) {
            return fail("A category is invalid.");
        }
        keys(self.transactions.iter().map(|t| t.id.as_str()))?;
        keys(self.favorites.iter().map(|t| t.id.as_str()))?;
        let originals: HashMap<_, _> = self
            .transactions
            .iter()
            .filter(|t| t.kind == "expense")
            .map(|t| (t.id.as_str(), t))
            .collect();
        let mut refunded = HashMap::<&str, (i64, i64)>::new();
        let mut scheduled = HashSet::new();
        for t in self.transactions.iter().chain(&self.favorites) {
            if !name(&t.name)
                || !positive(t.amount)
                || !accounts.contains(t.account.as_str())
                || t.note.chars().count() > 2000
                || (!t.project.is_empty() && !projects.contains(t.project.as_str()))
                || !(1000..=9999).contains(&chrono::Datelike::year(&t.date))
            {
                return fail("An entry contains invalid amounts or references.");
            }
            if t.bill_id.is_some() != t.due.is_some()
                || (t.bill_id.is_some() && !scheduled.insert((t.bill_id.as_deref(), t.due)))
            {
                return fail("A scheduled occurrence has duplicate or incomplete references.");
            }
            match t.kind.as_str() {
                "transfer"
                    if t.to
                        .as_deref()
                        .is_some_and(|id| accounts.contains(id) && id != t.account)
                        && t.parts.is_none()
                        && t.original.is_none() =>
                {
                    ()
                }
                "expense" | "income"
                    if t.category.as_deref().is_some_and(|id| cats.contains(id))
                        && t.to.is_none()
                        && t.original.is_none() =>
                {
                    ()
                }
                "refund" if t.parts.is_none() && t.to.is_none() => {
                    let original_id = t
                        .original
                        .as_deref()
                        .ok_or("The refund is missing its purchase.")?;
                    let original = originals
                        .get(original_id)
                        .ok_or("The refund purchase does not exist.")?;
                    let total = refunded.entry(original_id).or_default();
                    total.0 += t.amount;
                    total.1 += t.entered();
                    if t.date < original.date
                        || total.0 > original.amount
                        || total.1 > original.entered()
                        || (total.0 == original.amount) != (total.1 == original.entered())
                        || t.foreign.as_ref().map(|f| (&f.currency, f.rate))
                            != original.foreign.as_ref().map(|f| (&f.currency, f.rate))
                    {
                        return fail(
                            "A refund exceeds its purchase or uses a different exchange rate.",
                        );
                    }
                }
                _ => return fail("An entry type or linked record is invalid."),
            }
            if let Some(parts) = &t.parts {
                if t.kind != "expense"
                    || parts.len() < 2
                    || parts
                        .iter()
                        .any(|p| !positive(p.amount) || !cats.contains(p.category.as_str()))
                    || parts.iter().map(|p| i128::from(p.amount)).sum::<i128>()
                        != i128::from(t.amount)
                {
                    return fail("Split amounts must add up to the expense.");
                }
            }
            if let Some(f) = &t.foreign {
                if f.currency == self.settings.currency
                    || !matches!(f.currency.as_str(), "EGP" | "USD")
                    || !positive(f.amount)
                    || !valid_rate(f.rate)
                    || (t.kind != "refund" && convert(f.amount, f.rate)? != t.amount)
                {
                    return fail("An exchange rate or converted amount is invalid.");
                }
                match (&t.parts, &f.parts) {
                    (None, None) => (),
                    (Some(parts), Some(foreign_parts)) if parts.len() == foreign_parts.len() => {
                        let mut previous = 0;
                        let mut running = 0_i64;
                        for (p, native) in parts.iter().zip(foreign_parts) {
                            if !positive(*native) {
                                return fail("A foreign split amount is invalid.");
                            }
                            running = running
                                .checked_add(*native)
                                .ok_or("Foreign split total is too large.")?;
                            let converted = convert(running, f.rate)?;
                            if converted - previous != p.amount {
                                return fail("Foreign split does not match its converted amount.");
                            }
                            previous = converted;
                        }
                        if running != f.amount {
                            return fail("Foreign split does not match its original amount.");
                        }
                    }
                    _ => return fail("Foreign split amounts are incomplete."),
                }
            }
        }
        if self
            .favorites
            .iter()
            .any(|t| t.kind == "refund" || t.bill_id.is_some())
        {
            return fail("A favorite is invalid.");
        }
        keys(self.bills.iter().map(|b| b.id.as_str()))?;
        keys(self.budgets.iter().map(|b| b.id.as_str()))?;
        keys(self.goals.iter().map(|g| g.id.as_str()))?;
        keys(self.assets.iter().map(|a| a.id.as_str()))?;
        keys(self.debt_plans.iter().map(|d| d.id.as_str()))?;
        keys(self.rules.iter().map(|r| r.id.as_str()))?;
        keys(self.reconciliations.iter().map(|r| r.id.as_str()))?;
        keys(self.scenarios.iter().map(|s| s.id.as_str()))?;
        keys(self.reports.iter().map(|r| r.id.as_str()))?;
        keys(self.measures.iter().map(|m| m.id.as_str()))?;
        keys(self.import_profiles.iter().map(|p| p.id.as_str()))?;
        if self.measures.len() > 100
            || self.measures.iter().any(|m| !name(&m.name) || !m.valid())
            || self.import_profiles.len() > 100
            || self
                .import_profiles
                .iter()
                .any(|p| !name(&p.name) || !p.valid())
        {
            return fail("A measure or import profile is invalid.");
        }
        keys(self.month_closes.iter().map(|m| m.id.as_str()))?;
        if self.bills.iter().any(|b| {
            !name(&b.name)
                || !positive(b.amount)
                || !interval(&b.interval)
                || !matches!(b.kind.as_str(), "bill" | "subscription" | "paycheck")
                || !accounts.contains(b.account.as_str())
                || !cats.contains(b.category.as_str())
        }) {
            return fail("A recurring schedule is invalid.");
        }
        let mut budget_categories = HashSet::new();
        if self.budgets.iter().any(|b| {
            !positive(b.amount)
                || (!b.category.is_empty() && !cats.contains(b.category.as_str()))
                || !budget_categories.insert(&b.category)
        }) {
            return fail("A budget is invalid or duplicates another budget.");
        }
        for g in &self.goals {
            keys(g.contributions.iter().map(|c| c.id.as_str()))?;
            if !name(&g.name)
                || !positive(g.target)
                || (!g.date.is_empty() && g.date.parse::<NaiveDate>().is_err())
                || g.contributions
                    .iter()
                    .any(|c| !money(c.amount) || c.amount == 0)
            {
                return fail("A savings goal is invalid.");
            }
        }
        if self.projects.iter().any(|p| {
            !name(&p.name) || !money(p.budget) || p.budget < 0 || p.note.chars().count() > 2000
        }) || self.assets.iter().any(|a| {
            !name(&a.name)
                || a.valuations
                    .iter()
                    .any(|v| !money(v.amount) || v.amount < 0)
                || a.valuations
                    .iter()
                    .map(|v| v.date)
                    .collect::<HashSet<_>>()
                    .len()
                    != a.valuations.len()
        }) || self.debt_plans.iter().any(|d| {
            !name(&d.name)
                || !positive(d.amount)
                || !interval(&d.interval)
                || !self.accounts.iter().any(|a| {
                    a.id == d.from && matches!(a.kind.as_str(), "cash" | "checking" | "savings")
                })
                || !self
                    .accounts
                    .iter()
                    .any(|a| a.id == d.account && matches!(a.kind.as_str(), "card" | "loan"))
        }) || self
            .rules
            .iter()
            .any(|r| !name(&r.contains) || !cats.contains(r.category.as_str()))
            || self.scenarios.iter().any(|s| {
                !name(&s.name)
                    || s.changes
                        .iter()
                        .any(|c| !name(&c.name) || !money(c.amount) || c.amount == 0)
            })
        {
            return fail("An asset, plan, or import rule is invalid.");
        }
        for r in &self.reconciliations {
            if !accounts.contains(r.account.as_str()) || !money(r.balance) {
                return fail("A statement is invalid.");
            }
            keys(r.entries.iter().map(String::as_str))?;
            for id in &r.entries {
                let entry = self
                    .transactions
                    .iter()
                    .find(|t| &t.id == id)
                    .ok_or("A statement entry is missing.")?;
                if entry.date > r.date
                    || (entry.account != r.account && entry.to.as_ref() != Some(&r.account))
                {
                    return fail("A statement includes an entry from a different account or date.");
                }
            }
            if crate::balance(self, &r.account, Some(r.date)) != r.balance {
                return fail("Reopen the reconciled statement before changing its balance.");
            }
        }
        for r in &self.reports {
            keys(r.tiles.iter().map(|t| t.id.as_str()))?;
            if !name(&r.name)
                || r.tiles.len() > 60
                || r.tiles.iter().any(|t| {
                    !name(&t.title)
                        || !crate::valid_tile(t)
                        || t.measure
                            .strip_prefix("custom:")
                            .is_some_and(|id| !self.measures.iter().any(|m| m.id == id))
                })
            {
                return fail("A report contains an unsupported measure or chart.");
            }
        }
        for (section, ids) in &self.tombstones {
            if !SECTIONS.contains(&section.as_str()) {
                return fail("A deletion refers to an unknown record type.");
            }
            keys(ids.iter().map(String::as_str))?;
        }
        Ok(())
    }
}

fn keys<'a>(items: impl Iterator<Item = &'a str>) -> Result<HashSet<&'a str>> {
    let mut keys = HashSet::new();
    for id in items {
        if id.is_empty() || id.len() > 120 || !keys.insert(id) {
            return fail("Record IDs are missing or duplicated.");
        }
    }
    Ok(keys)
}
pub fn fail<T>(message: &str) -> Result<T> {
    Err(message.into())
}
fn name(value: &str) -> bool {
    !value.trim().is_empty() && value.chars().count() <= 100
}
pub fn money(amount: i64) -> bool {
    (-LIMIT..=LIMIT).contains(&amount)
}
pub fn positive(amount: i64) -> bool {
    (1..=LIMIT).contains(&amount)
}
pub fn currency(code: &str) -> bool {
    [
        "USD", "EUR", "GBP", "CAD", "AUD", "CHF", "AED", "SAR", "INR", "MAD", "EGP", "ZAR", "BRL",
        "MXN", "NZD", "SGD", "PHP", "PLN", "SEK", "NOK", "DKK",
    ]
    .contains(&code)
}
pub fn interval(value: &str) -> bool {
    matches!(
        value,
        "weekly" | "biweekly" | "monthly" | "quarterly" | "yearly"
    )
}
pub fn valid_rate(rate: f64) -> bool {
    rate.is_finite()
        && (0.00000001..=1_000_000.0).contains(&rate)
        && (rate * 1e8).round() / 1e8 == rate
}
pub fn convert(amount: i64, rate: f64) -> Result<i64> {
    if !positive(amount) || !valid_rate(rate) {
        return fail("Enter a valid amount and exchange rate.");
    }
    let value = (i128::from(amount) * (rate * 1e8).round() as i128 + 50_000_000) / 100_000_000;
    i64::try_from(value)
        .ok()
        .filter(|v| money(*v))
        .ok_or_else(|| "Converted amount is out of range.".into())
}
pub fn parse_amount(text: &str) -> Result<i64> {
    let text = text.trim().replace(',', ".");
    let unsigned = text.strip_prefix('-').unwrap_or(&text);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if unsigned.is_empty()
        || (whole.is_empty() && fraction.is_empty())
        || fraction.len() > 2
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return fail("Enter an amount with up to two decimal places.");
    }
    let cents = format!(
        "{}{}{}",
        if text.starts_with('-') { "-" } else { "" },
        whole,
        format!("{fraction:0<2}")
    );
    cents
        .parse::<i64>()
        .ok()
        .filter(|a| money(*a))
        .ok_or_else(|| "The amount is out of range.".into())
}
pub fn decimal(amount: i64) -> String {
    let absolute = amount.unsigned_abs();
    format!(
        "{}{}.{:02}",
        if amount < 0 { "-" } else { "" },
        absolute / 100,
        absolute % 100
    )
}

const SECTIONS: &[&str] = &[
    "accounts",
    "categories",
    "transactions",
    "bills",
    "budgets",
    "goals",
    "projects",
    "favorites",
    "assets",
    "debtPlans",
    "rules",
    "reconciliations",
    "scenarios",
    "reports",
    "measures",
    "importProfiles",
    "monthCloses",
];
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Conflict {
    pub section: String,
    pub id: String,
    pub local: Value,
    pub incoming: Value,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct MergePreview {
    pub additions: usize,
    pub conflicts: Vec<Conflict>,
}

fn records(value: &Value, section: &str) -> BTreeMap<String, Value> {
    let mut rows = BTreeMap::new();
    if let Some(items) = value.get(section).and_then(Value::as_array) {
        for row in items {
            if let Some(id) = row["id"].as_str() {
                rows.insert(id.into(), row.clone());
            }
        }
    }
    if let Some(deleted) = value["tombstones"][section].as_array() {
        for id in deleted.iter().filter_map(Value::as_str) {
            rows.entry(id.into()).or_insert(Value::Null);
        }
    }
    rows
}
pub fn preview_merge(local: &Ledger, incoming: &Ledger) -> Result<MergePreview> {
    if local.settings.currency != incoming.settings.currency {
        return fail("The two ledgers must use the same ledger currency.");
    }
    let local = serde_json::to_value(local).map_err(|e| e.to_string())?;
    let incoming = serde_json::to_value(incoming).map_err(|e| e.to_string())?;
    let mut preview = MergePreview {
        additions: 0,
        conflicts: Vec::new(),
    };
    for &section in SECTIONS.iter().chain(&["notes"]) {
        let (existing, new) = if section == "notes" {
            let rows = |ledger: &Value| {
                ledger["notes"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(id, value)| (id.clone(), value.clone()))
                    .collect()
            };
            (rows(&local), rows(&incoming))
        } else {
            (records(&local, section), records(&incoming, section))
        };
        for (id, row) in new {
            match existing.get(&id) {
                None if !row.is_null() => preview.additions += 1,
                Some(known) if known != &row => preview.conflicts.push(Conflict {
                    section: section.into(),
                    id,
                    local: known.clone(),
                    incoming: row,
                }),
                _ => (),
            }
        }
    }
    Ok(preview)
}
pub fn merge(local: &Ledger, incoming: &Ledger, choices: &[bool]) -> Result<Ledger> {
    let preview = preview_merge(local, incoming)?;
    if choices.len() != preview.conflicts.len() {
        return fail("Choose a version for every conflict.");
    }
    let accepted: HashSet<_> = preview
        .conflicts
        .iter()
        .zip(choices)
        .filter(|(_, yes)| **yes)
        .map(|(c, _)| (c.section.as_str(), c.id.as_str()))
        .collect();
    let mut value = serde_json::to_value(local).map_err(|e| e.to_string())?;
    let rhs = serde_json::to_value(incoming).map_err(|e| e.to_string())?;
    for &section in SECTIONS {
        let mut left = records(&value, section);
        for (id, row) in records(&rhs, section) {
            if !left.contains_key(&id) || accepted.contains(&(section, id.as_str())) {
                left.insert(id, row);
            }
        }
        let mut rows = value[section].as_array().cloned().unwrap_or_default();
        let is_known: HashSet<String> = rows
            .iter()
            .filter_map(|row| row["id"].as_str().map(String::from))
            .collect();
        rows.retain_mut(|row| {
            if let Some(candidate) = row["id"].as_str().and_then(|id| left.get(id)) {
                if candidate.is_null() {
                    return false;
                }
                *row = candidate.clone();
            }
            true
        });
        rows.extend(
            left.iter()
                .filter(|(id, row)| !row.is_null() && !is_known.contains(*id))
                .map(|(_, row)| row.clone()),
        );
        value[section] = Value::Array(rows);
        value["tombstones"][section] = serde_json::to_value(
            left.into_iter()
                .filter(|(_, row)| row.is_null())
                .map(|(id, _)| id)
                .collect::<Vec<_>>(),
        )
        .unwrap_or_default();
    }
    if let Some(notes) = rhs["notes"].as_object() {
        for (id, note) in notes {
            if value["notes"].get(id).is_none() || accepted.contains(&("notes", id.as_str())) {
                value["notes"][id] = note.clone();
            }
        }
    }
    let ledger: Ledger = serde_json::from_value(value).map_err(|e| e.to_string())?;
    ledger.validate()?;
    Ok(ledger)
}
