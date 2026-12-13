#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod chart;
mod design;
mod icon_paths;
mod overview;
mod release_ui;
mod reporting;
mod settings_ui;
mod store;

use chrono::{Datelike, Days, Local, Months, NaiveDate};
use iced::widget::{
    button, checkbox, column, container, opaque, pick_list, row, scrollable, text, text_input,
    Space,
};
use iced::{keyboard, Alignment, Color, Element, Length, Subscription, Task};
use mizan_core::*;
use reporting::{LocalTarget, ReportState, ReportView};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    path::PathBuf,
};
use store::Store;

fn main() -> iced::Result {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments.first().is_some_and(|a| a == "--smoke-test") {
        let result = (|| {
            let mode = arguments.get(1).ok_or("Missing test mode.")?;
            let path = arguments.get(2).ok_or("Missing test database path.")?;
            let (mut store, mut ledger) = Store::at(PathBuf::from(path))?;
            if mode == "create" {
                ledger
                    .notes
                    .insert("2026-11".into(), "Installer smoke ledger".into());
                store.save(&ledger)
            } else if ledger
                .notes
                .get("2026-11")
                .is_some_and(|note| note == "Installer smoke ledger")
            {
                Ok(())
            } else {
                Err("The upgraded app could not read the saved ledger.".into())
            }
        })();
        if let Err(error) = result {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let mut application = iced::application("Mizan", App::update, App::view)
        .theme(|app: &App| design::theme(app.palette()))
        .subscription(App::subscription)
        .default_font(design::REGULAR)
        .window(iced::window::Settings {
            size: (1200.0, 760.0).into(),
            min_size: Some((920.0, 580.0).into()),
            icon: design::window_icon(),
            ..iced::window::Settings::default()
        });
    for font in design::FONTS {
        application = application.font(font);
    }
    application.run_with(|| {
        let app = App::open();
        let focus = if app.locked {
            text_input::focus(text_input::Id::new("unlock password"))
        } else {
            Task::none()
        };
        (app, focus)
    })
}

fn today() -> NaiveDate {
    Local::now().date_naive()
}

fn sample_ledger() -> Result<Ledger> {
    let fixture: Value = serde_json::from_str(include_str!("sample.json")).map_err(stringify)?;
    let reference: NaiveDate = fixture["date"]
        .as_str()
        .ok_or("Missing sample date.")?
        .parse()
        .map_err(stringify)?;
    let mut ledger = Ledger::from_json(&fixture["ledger"].to_string())?;
    let date = today();
    let month = date.with_day(1).ok_or("Invalid sample month.")?;
    let past = |original: NaiveDate| (date - (reference - original)).max(month);
    for entry in &mut ledger.transactions {
        entry.date = past(entry.date);
    }
    for item in &mut ledger.bills {
        item.start = date + (item.start - reference);
    }
    for goal in &mut ledger.goals {
        let target: NaiveDate = goal.date.parse().map_err(stringify)?;
        goal.date = (date + (target - reference)).to_string();
        for contribution in &mut goal.contributions {
            contribution.date = past(contribution.date);
        }
    }
    Ok(ledger)
}
fn id() -> String {
    uuid::Uuid::new_v4().to_string()
}
fn stringify(error: impl fmt::Display) -> String {
    error.to_string()
}
fn open_releases() -> Result<()> {
    const URL: &str = "https://github.com/CipherVaults/Mizan/releases/latest";
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut process = std::process::Command::new("rundll32.exe");
        process.arg("url.dll,FileProtocolHandler");
        process
    };
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    command.arg(URL).spawn().map_err(stringify)?;
    Ok(())
}

const CLOSE_CHECKS: [(&str, &str); 3] = [
    ("review accounts", "Reviewed account and statement balances"),
    (
        "review categories",
        "Reviewed uncategorized or Other entries",
    ),
    ("review schedule", "Reviewed unpaid scheduled items"),
];

fn close_notes(form: &Form) -> String {
    let mut lines = Vec::new();
    if !form.get("note").trim().is_empty() {
        lines.push(form.get("note").trim());
    }
    lines.extend(
        CLOSE_CHECKS
            .into_iter()
            .filter(|(key, _)| form.get(key) == "true")
            .map(|(_, label)| label),
    );
    lines.join("\n")
}

fn activity_amount(entry: &Entry) -> i64 {
    if entry.kind == "expense" {
        -entry.amount
    } else {
        entry.amount
    }
}

fn format_currency(currency: &str, amount: i64) -> String {
    let absolute = amount.unsigned_abs();
    let digits = (absolute / 100).to_string();
    let mut grouped = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    let sign = if amount < 0 { "−" } else { "" };
    format!("{sign}{currency} {grouped}.{:02}", absolute % 100)
}

fn entry_category_meta(ledger: &Ledger, entry: &Entry) -> String {
    let base = match entry.kind.as_str() {
        "transfer" => "Transfer".into(),
        "refund" => {
            let orig_category = entry
                .original
                .as_deref()
                .and_then(|id| ledger.transactions.iter().find(|other| other.id == id))
                .and_then(|original| original.category.as_deref())
                .filter(|id| !id.is_empty())
                .map(|id| label_for(ledger, id));
            match orig_category {
                Some(name) => format!("{name} · Refund"),
                None => "Refund".into(),
            }
        }
        _ => entry
            .category
            .as_deref()
            .filter(|id| !id.is_empty())
            .map_or_else(|| "Uncategorized".into(), |id| label_for(ledger, id)),
    };
    if entry.parts.is_some() {
        format!("{base} · Split")
    } else {
        base
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Overview,
    Transactions,
    Accounts,
    Plan,
    Insights,
    Reports,
    Planning,
    Data,
}
impl Page {
    fn label(self) -> &'static str {
        match self {
            Self::Overview => "Home",
            Self::Transactions => "Activity",
            Self::Accounts => "Accounts",
            Self::Plan => "Plan",
            Self::Insights => "Insights",
            Self::Reports => "Reports",
            Self::Planning => "Planning workspace",
            Self::Data => "Settings",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Choice {
    value: String,
    label: String,
    max_chars: Option<usize>,
}
impl fmt::Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&design::truncate(&self.label, self.max_chars.unwrap_or(24)))
    }
}
fn limit_choices(mut items: Vec<Choice>, max_chars: usize) -> Vec<Choice> {
    for item in &mut items {
        item.max_chars = Some(max_chars);
    }
    items
}
fn choices(values: &[&str]) -> Vec<Choice> {
    values
        .iter()
        .map(|value| Choice {
            value: (*value).into(),
            label: match *value {
                "card" => "Credit card".into(),
                "day" => "Date".into(),
                "type" => "Entry type".into(),
                "none" => "No grouping".into(),
                "metric" => "Single value".into(),
                "line" => "Line chart".into(),
                "bar" => "Bar chart".into(),
                "stacked bar" => "Stacked bar chart".into(),
                "pivot" => "Pivot table".into(),
                "budget actual" => "Actual spending".into(),
                "budget variance" => "Budget remaining".into(),
                raw => {
                    let mut characters = raw.chars();
                    characters.next().map_or_else(String::new, |first| {
                        first.to_uppercase().chain(characters).collect()
                    })
                }
            },
            max_chars: None,
        })
        .collect()
}
#[derive(Clone, Debug)]
struct Form {
    kind: &'static str,
    id: String,
    fields: BTreeMap<&'static str, String>,
    parts: Vec<(String, String)>,
}
impl Form {
    fn new(kind: &'static str, id: String) -> Self {
        Self {
            kind,
            id,
            fields: BTreeMap::new(),
            parts: vec![],
        }
    }
    fn set(&mut self, field: &'static str, value: impl Into<String>) {
        self.fields.insert(field, value.into());
    }
    fn get(&self, field: &str) -> &str {
        self.fields.get(field).map(String::as_str).unwrap_or("")
    }
    fn amount(&self, field: &str) -> Result<i64> {
        parse_amount(self.get(field))
    }
    fn date(&self, field: &str) -> Result<NaiveDate> {
        self.get(field)
            .parse()
            .map_err(|_| format!("Enter a valid {field} as YYYY-MM-DD."))
    }
}
fn entry_form(entry: &Entry, currency: &str, id: String) -> Form {
    let mut form = Form::new("Entry", id);
    form.set("type", &entry.kind);
    form.set("name", &entry.name);
    form.set("account", &entry.account);
    form.set("category", entry.category.as_deref().unwrap_or_default());
    form.set("project", &entry.project);
    form.set("note", &entry.note);
    form.set("date", entry.date.to_string());
    form.set("to", entry.to.as_deref().unwrap_or_default());
    form.set("amount", decimal(entry.entered()));
    form.set(
        "currency",
        entry.foreign.as_ref().map_or(currency, |f| &f.currency),
    );
    if let Some(fx) = &entry.foreign {
        form.set("rate", fx.rate.to_string());
    }
    if let Some(original) = &entry.original {
        form.set("original", original);
    }
    if let Some(parts) = &entry.parts {
        let amounts = entry.foreign.as_ref().and_then(|f| f.parts.as_ref());
        form.parts = parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let amount = amounts
                    .and_then(|a| a.get(i))
                    .copied()
                    .unwrap_or(part.amount);
                (part.category.clone(), decimal(amount))
            })
            .collect();
    }
    form
}
#[derive(Clone, Debug)]
enum Message {
    Go(Page),
    Period(i32),
    ToggleHide,
    OverviewDrill(&'static str, String),
    OpenPersonal,
    OpenSample,
    New(&'static str),
    EditEntry(String),
    EditRecord(&'static str, String),
    PayDebt(String),
    Favorite(String),
    NewEntryCategory,
    EditCategory(String),
    MoveCategory(String, isize),
    Split,
    SplitAmount(usize, String),
    SplitCategory(usize, String),
    RemoveSplit(usize),
    Sort(&'static str),
    Column(&'static str, bool),
    Scenario(String),
    EditTile(String),
    MoveTile(String, isize),
    RemoveTile(String),
    SelectStatement(usize, bool),
    ClassifyStatement(usize, String),
    OpenReleases,
    FormField(&'static str, String),
    Cancel,
    Save,
    Search(String),
    Filter(&'static str, String),
    ClearActivityFilters,
    OpenFile(&'static str),
    StatementFile(Result<Option<Vec<u8>>>),
    File(&'static str, std::result::Result<Option<String>, String>),
    Write(&'static str),
    WriteMonth(String, &'static str),
    Written(std::result::Result<Option<PathBuf>, String>),
    MergeChoice(usize, bool),
    ReportDrill(String, Cell, String),
    OpenDrillActivity,
    SelectReportPoint(String, ReportPoint),
    ClearReportPoint,
    BackToReport,
    ReportDate(usize, String),
    ApplyReportDates,
    OpenSlicer(&'static str),
    ToggleSlicer(&'static str, String),
    ClearReport,
    CopyReportLink,
    CopyEntryLink(String),
    BuiltIn(String),
    SelectReport(String),
    Delete(&'static str, String),
    ConfirmDelete,
    Shortcut,
    SaveOpenForm,
    Find,
    UndoEntry,
    LockNow,
    Unlock,
    UnlockInput(String),
    ClearReportDates,
    SpendingMode(&'static str),
    Escape,
    FocusNext,
    FocusPrevious,
    Settings(&'static str, String),
}
enum Pending {
    Backup(String),
    Merge(Ledger, Vec<Option<bool>>),
    Csv(String, Vec<String>),
    Workbook(Vec<u8>, Vec<String>),
    Statement(
        Vec<StatementRow>,
        BTreeMap<usize, String>,
        Option<ImportProfile>,
    ),
}
struct App {
    store: Option<Store>,
    ledger: Option<Ledger>,
    personal: Option<Ledger>,
    period: NaiveDate,
    page: Page,
    notice: String,
    notice_is_error: bool,
    form: Option<Form>,
    entry_draft: Option<Form>,
    search: String,
    filter: Filter,
    dates: [String; 2],
    order: (&'static str, bool),
    columns: BTreeSet<&'static str>,
    scenario: String,
    selection: Option<BTreeSet<String>>,
    pending: Option<Pending>,
    report: String,
    report_state: ReportState,
    report_detail: Option<(i64, String, bool)>,
    report_drawer: Option<(String, Cell, String)>,
    deletion: Option<(&'static str, String)>,
    undo: Option<(Ledger, String)>,
    highlighted: Option<String>,
    locked: bool,
    lock_enabled: bool,
    lock_password: String,
    spending_mode: &'static str,
}
impl App {
    fn open() -> Self {
        Self::from_store(Store::open())
    }

    fn from_store(result: Result<(Store, Ledger)>) -> Self {
        let (store, ledger, mut notice, mut notice_is_error) = match result {
            Ok((store, ledger)) => (Some(store), Some(ledger), String::new(), false),
            Err(error) => (None, None, error, true),
        };
        let lock = store.as_ref().map(Store::app_lock).transpose();
        let lock_enabled = match lock {
            Ok(lock) => lock.flatten().is_some(),
            Err(error) => {
                notice = format!("App lock could not be loaded. {error}");
                notice_is_error = true;
                true
            }
        };
        let mut ledger = ledger;
        let personal = if store.as_ref().is_some_and(|s| !s.has_saved_ledger()) {
            match sample_ledger() {
                Ok(sample) => ledger.replace(sample),
                Err(_) => None,
            }
        } else {
            None
        };
        let period = cycle_start(today(), ledger.as_ref().map_or(1, |l| l.settings.start_day));
        let report_state = ledger.as_ref().map_or_else(
            || ReportState::new(Filter::default()),
            ReportState::defaults,
        );
        Self {
            store,
            ledger,
            personal,
            period,
            notice,
            notice_is_error,
            page: Page::Overview,
            form: None,
            entry_draft: None,
            report_state,
            report_detail: None,
            report_drawer: None,
            search: String::new(),
            filter: Filter::default(),
            dates: Default::default(),
            order: ("Date", true),
            columns: ["Date", "Account", "Category", "Amount"]
                .into_iter()
                .collect(),
            scenario: String::new(),
            selection: None,
            pending: None,
            report: "Cash flow".into(),
            deletion: None,
            undo: None,
            highlighted: None,
            locked: lock_enabled,
            lock_enabled,
            lock_password: String::new(),
            spending_mode: "donut",
        }
    }
    fn subscription(&self) -> Subscription<Message> {
        keyboard::on_key_press(|key, modifiers| match key {
            keyboard::Key::Character(c) if modifiers.control() && c.eq_ignore_ascii_case("n") => {
                Some(Message::Shortcut)
            }
            keyboard::Key::Character(c) if modifiers.control() && c.eq_ignore_ascii_case("f") => {
                Some(Message::Find)
            }
            keyboard::Key::Named(keyboard::key::Named::Enter) if modifiers.control() => {
                Some(Message::SaveOpenForm)
            }
            keyboard::Key::Named(keyboard::key::Named::Tab)
                if !modifiers.control() && !modifiers.alt() && !modifiers.logo() =>
            {
                Some(if modifiers.shift() {
                    Message::FocusPrevious
                } else {
                    Message::FocusNext
                })
            }
            keyboard::Key::Named(keyboard::key::Named::Escape) => Some(Message::Escape),
            _ => None,
        })
    }
    pub(crate) fn clear_notice(&mut self) {
        self.notice.clear();
        self.notice_is_error = false;
    }
    pub(crate) fn set_notice(&mut self, message: impl Into<String>) {
        self.notice = message.into();
        self.notice_is_error = false;
    }
    fn set_error(&mut self, message: impl Into<String>) {
        self.notice = message.into();
        self.notice_is_error = true;
    }
    fn focus_open_form(&self) -> Task<Message> {
        let Some(form) = &self.form else {
            return Task::none();
        };
        let target = match form.kind {
            "Entry" => "entry amount",
            "Find an entry" => "global search",
            "View entry" | "Confirm restore" | "Confirm merge" | "Choose worksheet"
            | "Import statement" => return Task::none(),
            "Open link" => "form:link",
            "Encrypted backup" | "Restore backup" | "Merge backup" | "Set password" => {
                "form:password"
            }
            "Change password" | "Turn off App lock" => "form:current password",
            "Budget" | "Contribution" | "Valuation" | "Savings goal seek" => "form:amount",
            "Confirm schedule" | "Reconcile" | "Month close" => "form:date",
            "Review note" => "form:note",
            _ => "form:name",
        };
        text_input::focus(text_input::Id::new(target))
    }
    fn open_modal_task(&self) -> Task<Message> {
        let scroll = scrollable::snap_to(
            scrollable::Id::new("modal scroll"),
            scrollable::RelativeOffset::START,
        );
        Task::batch([scroll, self.focus_open_form()])
    }
    fn reset_page_scroll() -> Task<Message> {
        scrollable::snap_to(
            scrollable::Id::new("page scroll"),
            scrollable::RelativeOffset::START,
        )
    }
    fn refresh_report_drawer(&mut self) {
        let Some(ledger) = self.ledger.as_ref() else {
            return;
        };
        let Some((tile_id, cell, _)) = self.report_drawer.as_mut() else {
            return;
        };
        let tile = ledger
            .reports
            .iter()
            .find(|r| r.id == self.report)
            .and_then(|r| r.tiles.iter().find(|t| t.id == *tile_id).cloned())
            .or_else(|| {
                reporting::built_in(&self.report)
                    .into_iter()
                    .find(|t| t.id == *tile_id)
            });
        if let Some(tile) = tile {
            let mut filter = self.report_state.filter.clone();
            if self.report_state.source.as_deref() == Some(tile_id.as_str()) {
                filter.point = None;
            }
            if let Ok(cells) = report(
                ledger,
                &filter,
                &tile.measure,
                &tile.group,
                &tile.column,
                today(),
            ) {
                if let Some(updated) = cells
                    .into_iter()
                    .find(|c| c.row == cell.row && c.column == cell.column)
                {
                    *cell = updated;
                } else {
                    cell.amount = 0;
                    cell.ids.clear();
                }
                return;
            }
        }
        cell.ids
            .retain(|id| ledger.transactions.iter().any(|entry| entry.id == *id));
        if cell.ids.is_empty() {
            cell.amount = 0;
        }
    }
    fn commit(&mut self, next: Ledger, message: &str) -> Result<()> {
        if self.personal.is_some() {
            next.validate()?;
        } else {
            self.store
                .as_mut()
                .ok_or("Mizan could not open the database.")?
                .save(&next)?;
        }
        self.ledger = Some(next);
        self.set_notice(message);
        self.undo = None;
        self.highlighted = None;
        self.refresh_report_drawer();
        Ok(())
    }
    fn new_form(&mut self, kind: &'static str) {
        let Some(ledger) = &self.ledger else {
            return;
        };
        let mut form = Form::new(kind, id());
        let account = ledger
            .transactions
            .iter()
            .filter_map(|entry| entry.created.map(|t| (t, &entry.account)))
            .max_by_key(|(t, _)| *t)
            .map(|(_, id)| id)
            .or_else(|| ledger.accounts.first().map(|a| &a.id))
            .cloned()
            .unwrap_or_default();
        let category = ledger
            .categories
            .iter()
            .find(|c| !c.archived)
            .map(|c| c.id.clone())
            .unwrap_or_default();
        form.set("date", today().to_string());
        form.set("account", account);
        form.set("category", category);
        form.set("currency", &ledger.settings.currency);
        form.set(
            "type",
            match kind {
                "Account" => "checking",
                "Schedule" => "bill",
                _ => "expense",
            },
        );
        form.set("interval", "monthly");
        form.set("chart", "bar");
        form.set("measure", "spending");
        form.set("group", "category");
        form.set("width", "1");
        if kind == "Review note" {
            let key = self.period.format("%Y-%m").to_string();
            if let Some(note) = ledger.notes.get(&key) {
                form.set("note", note);
            }
        }
        form.set("scenario kind", "Purchase");
        form.set("new date", (today() + Days::new(7)).to_string());
        if kind == "Calculated measure" {
            form.set("operation", "difference");
            form.set("left", "budget");
            form.set("right", "budget actual");
        } else if kind == "Savings goal seek" {
            form.set("saved", "0.00");
            form.set("date", today().to_string());
            form.set("new date", (today() + Days::new(90)).to_string());
        }
        if kind == "Month close" {
            let date = cycle_start(today(), ledger.settings.start_day) - Days::new(1);
            form.set("date", date.to_string());
        } else if kind == "Report" && ledger.reports.iter().any(|r| r.id == self.report) {
            form.set("report", &self.report);
        }
        self.form = Some(form);
        self.clear_notice();
    }
    fn handle(&mut self, message: Message) -> Result<Task<Message>> {
        if self.locked {
            match message {
                Message::UnlockInput(value) => {
                    self.lock_password = value;
                    self.clear_notice();
                }
                Message::Unlock => {
                    let store = self
                        .store
                        .as_ref()
                        .ok_or("The local database is unavailable.")?;
                    let password = std::mem::take(&mut self.lock_password);
                    if !store
                        .app_lock()?
                        .is_some_and(|lock| lock.verifies(&password))
                    {
                        return fail("Incorrect password. Try again.");
                    }
                    self.locked = false;
                    self.clear_notice();
                }
                Message::FocusNext | Message::FocusPrevious => {
                    return Ok(text_input::focus(text_input::Id::new("unlock password")));
                }
                _ => (),
            }
            return Ok(Task::none());
        }
        match message {
            Message::UnlockInput(_) | Message::Unlock => (),
            Message::FocusNext => return Ok(iced::widget::focus_next()),
            Message::FocusPrevious => return Ok(iced::widget::focus_previous()),
            Message::LockNow => {
                if self
                    .store
                    .as_ref()
                    .map(Store::app_lock)
                    .transpose()?
                    .flatten()
                    .is_some()
                {
                    self.locked = true;
                    self.form = None;
                    self.entry_draft = None;
                    self.pending = None;
                    self.deletion = None;
                    self.report_drawer = None;
                    self.undo = None;
                    self.clear_notice();
                    return Ok(text_input::focus(text_input::Id::new("unlock password")));
                }
                self.lock_enabled = false;
            }
            Message::Find
                if self.page == Page::Transactions
                    && self.form.is_none()
                    && self.deletion.is_none()
                    && self.report_drawer.is_none() =>
            {
                return Ok(text_input::focus(text_input::Id::new("activity search")));
            }
            Message::Find
                if self.form.is_none()
                    && self.deletion.is_none()
                    && self.report_drawer.is_none() =>
            {
                self.new_form("Find an entry");
                return Ok(self.open_modal_task());
            }
            Message::Find => (),
            Message::UndoEntry => {
                if let Some((before, entry)) = self.undo.clone() {
                    self.commit(before, "Change undone.")?;
                    self.highlighted = Some(entry);
                }
            }
            Message::SpendingMode(mode) => self.spending_mode = mode,
            Message::ClearReportDates => {
                self.report_state.date(0, String::new());
                self.report_state.date(1, String::new());
                self.report_state.apply_dates()?;
                self.report_state.clear_point();
            }
            Message::Go(page) => {
                self.page = page;
                self.form = None;
                self.entry_draft = None;
                self.pending = None;
                self.deletion = None;
                self.selection = None;
                self.report_detail = None;
                self.report_drawer = None;
                self.clear_notice();
                return Ok(Self::reset_page_scroll());
            }
            Message::Period(step) => {
                let months = Months::new(step.unsigned_abs());
                let target = if step < 0 {
                    self.period.checked_sub_months(months)
                } else {
                    self.period.checked_add_months(months)
                };
                if let Some(date) = target.filter(|day| (1000..=9999).contains(&day.year())) {
                    self.period = date;
                }
            }
            Message::ToggleHide => {
                let mut next = self.ledger.as_ref().unwrap().clone();
                next.settings.hide = !next.settings.hide;
                self.commit(next, "")?;
            }
            Message::OverviewDrill(kind, key) => {
                let (from, through) = self.period_bounds();
                self.filter = if kind == "account" {
                    Filter {
                        account: key,
                        ..Filter::default()
                    }
                } else {
                    Filter {
                        from: Some(from),
                        through: Some(through),
                        kind: kind.into(),
                        category: key,
                        ..Filter::default()
                    }
                };
                self.page = Page::Transactions;
                self.search.clear();
                self.selection = None;
                self.report_detail = None;
                self.sync_dates();
                return Ok(Self::reset_page_scroll());
            }
            Message::OpenPersonal => {
                if let Some(ledger) = self.personal.as_ref() {
                    self.store
                        .as_mut()
                        .ok_or("Mizan could not open the database.")?
                        .save(ledger)?;
                    self.ledger = self.personal.take();
                    self.reset_view();
                    return Ok(Self::reset_page_scroll());
                }
            }
            Message::OpenSample => {
                if self.personal.is_none() {
                    self.personal = self.ledger.replace(sample_ledger()?);
                    self.reset_view();
                    return Ok(Self::reset_page_scroll());
                }
            }
            Message::New(kind) => {
                self.new_form(kind);
                return Ok(self.open_modal_task());
            }
            Message::Shortcut
                if self.form.is_none()
                    && self.deletion.is_none()
                    && self.report_drawer.is_none() =>
            {
                return self.handle(Message::New("Entry"))
            }
            Message::Shortcut => (),
            Message::SaveOpenForm
                if self.deletion.is_none()
                    && self
                        .form
                        .as_ref()
                        .is_some_and(|form| !matches!(form.kind, "View entry" | "Find an entry")) =>
            {
                if self
                    .form
                    .as_ref()
                    .is_some_and(|form| form.kind == "Encrypted backup")
                {
                    return self.write("Encrypted backup");
                }
                let previous_kind = self.form.as_ref().map(|form| form.kind);
                self.save_with_undo()?;
                if self
                    .form
                    .as_ref()
                    .is_some_and(|form| Some(form.kind) != previous_kind)
                {
                    return Ok(self.open_modal_task());
                }
            }
            Message::SaveOpenForm => (),
            Message::Escape if self.form.is_some() || self.deletion.is_some() => {
                return self.handle(Message::Cancel)
            }
            Message::Escape if self.report_detail.is_some() => {
                return self.handle(Message::BackToReport)
            }
            Message::Escape if self.report_drawer.is_some() => {
                self.report_drawer = None;
                self.clear_notice();
            }
            Message::Escape if self.page == Page::Reports => self.report_state.open_slicer = None,
            Message::Escape => (),
            Message::Search(value) => {
                self.search = value;
                if self.report_detail.is_none() {
                    self.selection = None;
                }
            }
            Message::Filter(key, value) => match key {
                "from" => {
                    self.filter.from = value.parse().ok();
                    self.dates[0] = value;
                }
                "through" => {
                    self.filter.through = value.parse().ok();
                    self.dates[1] = value;
                }
                "account" => self.filter.account = value,
                "category" => self.filter.category = value,
                "project" => self.filter.project = value,
                "kind" => self.filter.kind = value,
                _ => (),
            },
            Message::ClearActivityFilters => {
                self.search.clear();
                self.filter = Filter::default();
                self.sync_dates();
            }
            Message::Sort(key) => self.order = (key, self.order.0 == key && !self.order.1),
            Message::Column(key, true) => {
                self.columns.insert(key);
            }
            Message::Column(key, false) => {
                self.columns.remove(key);
            }
            Message::Scenario(scenario) => self.scenario = scenario,
            Message::OpenReleases => {
                open_releases()?;
                self.set_notice("Opened the official GitHub releases page.");
            }
            Message::NewEntryCategory => {
                self.entry_draft = self.form.take();
                self.new_form("Category");
                if let (Some(form), Some(entry)) = (&mut self.form, &self.entry_draft) {
                    form.set("type", entry.get("type"));
                }
                return Ok(self.open_modal_task());
            }
            Message::Favorite(id) => {
                let ledger = self.ledger.as_ref().ok_or("No ledger is open.")?;
                let entry = ledger
                    .favorites
                    .iter()
                    .find(|entry| entry.id == id)
                    .ok_or("Favorite not found.")?;
                let mut form = entry_form(entry, &ledger.settings.currency, self::id());
                form.set("date", today().to_string());
                self.form = Some(form);
                self.clear_notice();
                return Ok(self.open_modal_task());
            }
            Message::EditCategory(id) => {
                let ledger = self.ledger.as_ref().unwrap();
                let category = ledger
                    .categories
                    .iter()
                    .find(|c| c.id == id)
                    .ok_or("Category not found.")?;
                let mut form = Form::new("Category", id);
                form.set("name", &category.name);
                form.set("type", &category.kind);
                form.set("archived", category.archived.to_string());
                self.form = Some(form);
                self.clear_notice();
                return Ok(self.open_modal_task());
            }
            Message::MoveCategory(id, direction) => {
                let mut next = self.ledger.as_ref().unwrap().clone();
                if let Some(index) = next.categories.iter().position(|c| c.id == id) {
                    if let Some(target) = index
                        .checked_add_signed(direction)
                        .filter(|&n| n < next.categories.len())
                    {
                        next.categories.swap(index, target);
                        self.commit(next, "Category order saved.")?;
                    }
                }
            }
            Message::Split => {
                if let Some(form) = &mut self.form {
                    if form.parts.is_empty() {
                        form.parts
                            .push((form.get("category").into(), String::new()));
                    }
                    form.parts.push(Default::default());
                }
            }
            Message::SplitCategory(index, category) => {
                if let Some(part) = self.form.as_mut().and_then(|f| f.parts.get_mut(index)) {
                    part.0 = category;
                }
            }
            Message::SplitAmount(index, amount) => {
                if let Some(part) = self.form.as_mut().and_then(|f| f.parts.get_mut(index)) {
                    part.1 = amount;
                }
            }
            Message::RemoveSplit(index) => {
                if let Some(form) = &mut self.form {
                    if index < form.parts.len() {
                        form.parts.remove(index);
                    }
                    if form.parts.len() < 2 {
                        form.parts.clear();
                    }
                }
            }
            Message::FormField(key, value) => {
                if let Some(form) = &mut self.form {
                    if form.kind == "Entry" && key == "currency" && form.get("rate").is_empty() {
                        if let Some(rate) = self.ledger.as_ref().and_then(|l| {
                            l.transactions
                                .iter()
                                .filter_map(|t| {
                                    t.foreign
                                        .as_ref()
                                        .filter(|f| f.currency == value)
                                        .map(|f| (t.date, t.created, f.rate))
                                })
                                .max_by_key(|(date, time, _)| (*date, *time))
                                .map(|(_, _, rate)| rate)
                        }) {
                            form.set("rate", rate.to_string());
                        }
                    }
                    form.set(key, value);
                }
            }
            Message::Cancel => {
                if self.form.is_none() && self.deletion.is_none() {
                    self.report_drawer = None;
                }
                self.form = self.entry_draft.take();
                self.pending = None;
                self.deletion = None;
                self.clear_notice();
                if self.form.is_some() {
                    return Ok(self.open_modal_task());
                }
            }
            Message::EditEntry(entry_id) => {
                self.edit_entry(&entry_id)?;
                return Ok(self.open_modal_task());
            }
            Message::EditRecord(kind, id) => {
                self.edit_record(kind, id)?;
                return Ok(self.open_modal_task());
            }
            Message::PayDebt(to) => {
                self.new_form("Entry");
                let ledger = self.ledger.as_ref().unwrap();
                if let Some(form) = &mut self.form {
                    let from = ledger
                        .accounts
                        .iter()
                        .find(|a| matches!(a.kind.as_str(), "cash" | "checking" | "savings"))
                        .map_or("", |a| a.id.as_str());
                    form.set("type", "transfer");
                    form.set("account", from);
                    form.set("to", &to);
                    form.set("name", format!("Payment · {}", label_for(ledger, &to)));
                }
                return Ok(self.open_modal_task());
            }
            Message::Save => {
                let previous_kind = self.form.as_ref().map(|form| form.kind);
                self.save_with_undo()?;
                if self
                    .form
                    .as_ref()
                    .is_some_and(|form| Some(form.kind) != previous_kind)
                {
                    return Ok(self.open_modal_task());
                }
            }
            Message::OpenFile("Statement") => {
                return Ok(Task::perform(pick_statement(), Message::StatementFile));
            }
            Message::StatementFile(result) => {
                if let Some(bytes) = result? {
                    if bytes.starts_with(b"PK\x03\x04") {
                        let sheets = statement_sheets(&bytes)?;
                        self.pending = Some(Pending::Workbook(bytes, sheets));
                        self.new_form("Choose worksheet");
                    } else {
                        let csv = String::from_utf8(bytes)
                            .map_err(|_| "Use a UTF-8 CSV or an Excel workbook.")?;
                        let headers = statement_headers(&csv)?;
                        self.pending = Some(Pending::Csv(csv, headers));
                        self.new_form("Map statement");
                    }
                    return Ok(self.open_modal_task());
                }
            }
            Message::OpenFile(kind) => {
                if kind == "Merge backup" && self.personal.is_some() {
                    return fail("Open your personal ledger before merging a backup.");
                }
                return Ok(Task::perform(pick_file(kind), move |result| {
                    Message::File(kind, result)
                }));
            }
            Message::File(kind, result) => {
                if let Some(content) = result? {
                    self.pending = Some(Pending::Backup(content));
                    self.new_form(kind);
                    return Ok(self.open_modal_task());
                }
            }
            Message::Write(kind) => return self.write(kind),
            Message::WriteMonth(id, format) => {
                let bytes = month_export(self.ledger.as_ref().unwrap(), &id, format)?;
                return Ok(Task::perform(save_file(format, bytes), Message::Written));
            }
            Message::Written(result) => {
                if let Some(path) = result? {
                    self.set_notice(format!("Saved {}", path.display()));
                    self.form = None;
                }
            }
            Message::MergeChoice(index, value) => {
                if let Some(Pending::Merge(_, choices)) = &mut self.pending {
                    if let Some(choice) = choices.get_mut(index) {
                        *choice = Some(value);
                    }
                }
            }
            Message::ReportDrill(tile_id, cell, title) => {
                self.report_drawer = Some((tile_id, cell, title));
                self.clear_notice();
                return Ok(self.open_modal_task());
            }
            Message::OpenDrillActivity => {
                if let Some((_, cell, title)) = self.report_drawer.take() {
                    self.page = Page::Transactions;
                    self.search.clear();
                    self.filter = Filter::default();
                    self.sync_dates();
                    self.selection = Some(cell.ids.into_iter().collect());
                    self.report_detail = Some((cell.amount, title, cell.percentage));
                    return Ok(Self::reset_page_scroll());
                }
            }
            Message::BackToReport => {
                self.page = Page::Reports;
                self.selection = None;
                self.report_detail = None;
                return Ok(Self::reset_page_scroll());
            }
            Message::OpenSlicer(key) => {
                self.report_state.open_slicer = if self.report_state.open_slicer == Some(key) {
                    None
                } else {
                    Some(key)
                };
            }
            Message::ToggleSlicer(key, value) => {
                if let Some(values) = self.report_state.filter.slicers.values_mut(key) {
                    if let Some(index) = values.iter().position(|selected| *selected == value) {
                        values.remove(index);
                    } else {
                        values.push(value);
                    }
                }
                self.report_state.clear_point();
            }
            Message::ReportDate(index, value) => self.report_state.date(index, value),
            Message::ApplyReportDates => {
                self.report_state.apply_dates()?;
                self.report_state.clear_point();
                self.clear_notice();
            }
            Message::SelectReportPoint(source, point) => self.report_state.select(source, point),
            Message::ClearReportPoint => self.report_state.clear_point(),
            Message::ClearReport => {
                self.report_state = ReportState::new(Filter::default());
                self.clear_notice();
            }
            Message::CopyReportLink => {
                return self.copy_link(LocalTarget::Report(ReportView {
                    report: self.report.clone(),
                    filter: self.report_state.filter.clone(),
                    source: self.report_state.source.clone(),
                }))
            }
            Message::CopyEntryLink(entry) => return self.copy_link(LocalTarget::Entry(entry)),
            Message::BuiltIn(name) => {
                if self.ledger.as_ref().is_some_and(|ledger| {
                    ledger.reports.iter().any(|report| report.id == self.report)
                }) {
                    self.report_state = ReportState::defaults(self.ledger.as_ref().unwrap());
                }
                self.report_state.clear_point();
                self.report = name;
            }
            Message::SelectReport(id) => {
                if let Some(report) = self
                    .ledger
                    .as_ref()
                    .unwrap()
                    .reports
                    .iter()
                    .find(|r| r.id == id)
                {
                    self.report_state = ReportState::new(report.filter.clone());
                    self.report = id;
                }
            }
            Message::EditTile(id) => {
                let report = self
                    .ledger
                    .as_ref()
                    .unwrap()
                    .reports
                    .iter()
                    .find(|r| r.id == self.report)
                    .ok_or("Select a saved report.")?;
                let tile = report
                    .tiles
                    .iter()
                    .find(|t| t.id == id)
                    .ok_or("Tile not found.")?;
                let mut form = Form::new("Edit tile", id);
                for (key, value) in [
                    ("report", &report.id),
                    ("name", &tile.title),
                    ("chart", &tile.chart),
                    ("measure", &tile.measure),
                    ("group", &tile.group),
                    ("column", &tile.column),
                ] {
                    form.set(key, value);
                }
                form.set("width", tile.width.clamp(1, 2).to_string());
                self.form = Some(form);
                self.clear_notice();
                return Ok(self.open_modal_task());
            }
            Message::MoveTile(id, direction) => {
                let mut next = self.ledger.as_ref().unwrap().clone();
                if let Some(report) = next.reports.iter_mut().find(|r| r.id == self.report) {
                    if let Some(index) = report.tiles.iter().position(|t| t.id == id) {
                        if let Some(target) = index
                            .checked_add_signed(direction)
                            .filter(|&n| n < report.tiles.len())
                        {
                            report.tiles.swap(index, target);
                            self.commit(next, "Tile order saved.")?;
                        }
                    }
                }
            }
            Message::RemoveTile(id) => {
                let mut next = self.ledger.as_ref().unwrap().clone();
                if let Some(report) = next.reports.iter_mut().find(|r| r.id == self.report) {
                    if report.tiles.len() <= 1 {
                        return fail("Keep at least one tile in a report.");
                    }
                    report.tiles.retain(|t| t.id != id);
                    self.commit(next, "Tile removed.")?;
                }
            }
            Message::SelectStatement(index, include) => {
                if let Some(Pending::Statement(rows, selected, _)) = &mut self.pending {
                    if include {
                        if let Some(row) = rows.iter().find(|r| r.row == index) {
                            selected.insert(index, row.suggestion.clone());
                        }
                    } else {
                        selected.remove(&index);
                    }
                }
            }
            Message::ClassifyStatement(index, category) => {
                if let Some(Pending::Statement(_, selected, _)) = &mut self.pending {
                    selected.insert(index, category);
                }
            }
            Message::Delete(section, id) => {
                self.deletion = Some((section, id));
                self.clear_notice();
                return Ok(self.open_modal_task());
            }
            Message::ConfirmDelete => {
                if let Some((section, id)) = self.deletion.clone() {
                    let mut next = self.ledger.as_ref().unwrap().clone();
                    let undo = (section == "transactions").then(|| (next.clone(), id.clone()));
                    if section == "transactions" {
                        can_edit(&next, &id)?;
                        let refunds: Vec<_> = next
                            .transactions
                            .iter()
                            .filter(|e| e.original.as_deref() == Some(&id))
                            .map(|e| e.id.clone())
                            .collect();
                        for refund in &refunds {
                            can_edit(&next, refund)?;
                        }
                        next.transactions.retain(|e| !refunds.contains(&e.id));
                        next.tombstones
                            .entry("transactions".into())
                            .or_default()
                            .extend(refunds);
                    } else if section == "projects" {
                        for entry in next
                            .transactions
                            .iter_mut()
                            .chain(&mut next.favorites)
                            .filter(|t| t.project == id)
                        {
                            entry.project.clear();
                        }
                    }
                    let mut value = serde_json::to_value(&next).map_err(stringify)?;
                    value[section]
                        .as_array_mut()
                        .ok_or("Unknown record type.")?
                        .retain(|r| r["id"] != id);
                    next = serde_json::from_value(value).map_err(stringify)?;
                    next.tombstones.entry(section.into()).or_default().push(id);
                    self.commit(
                        next,
                        if undo.is_some() {
                            "Entry deleted."
                        } else {
                            "Removed."
                        },
                    )?;
                    self.undo = undo;
                    self.deletion = None;
                }
            }
            Message::Settings(key, value) => {
                let mut next = self.ledger.as_ref().unwrap().clone();
                match key {
                    "theme" => next.settings.theme = value,
                    "hide" => next.settings.hide = value == "true",
                    _ => (),
                }
                self.commit(next, "Preferences saved.")?;
            }
        }
        Ok(Task::none())
    }
    fn update(&mut self, message: Message) -> Task<Message> {
        match self.handle(message) {
            Ok(task) => task,
            Err(err) => {
                self.set_error(err);
                if self.locked {
                    text_input::focus(text_input::Id::new("unlock password"))
                } else {
                    Task::none()
                }
            }
        }
    }
    fn copy_link(&mut self, target: LocalTarget) -> Result<Task<Message>> {
        let token = id();
        self.store
            .as_ref()
            .ok_or("Mizan could not open the database.")?
            .put_link(&token, self.personal.is_none(), &target)?;
        self.set_notice("Local link copied.");
        Ok(iced::clipboard::write(format!("mizan://local/{token}")))
    }

    fn open_link(&mut self, link: &str) -> Result<()> {
        let token = link
            .trim()
            .strip_prefix("mizan://local/")
            .filter(|token| uuid::Uuid::parse_str(token).is_ok())
            .ok_or("Paste a Mizan local link.")?;
        let target = self
            .store
            .as_ref()
            .ok_or("Mizan could not open the database.")?
            .get_link(token, self.personal.is_none())?;
        match target {
            LocalTarget::Entry(entry) => {
                self.edit_entry(&entry)?;
                self.page = Page::Transactions;
                self.filter = Filter::default();
                self.sync_dates();
                self.search.clear();
                self.selection = None;
                self.report_detail = None;
            }
            LocalTarget::Report(view) => {
                let ledger = self.ledger.as_ref().ok_or("No ledger is open.")?;
                if !reporting::BUILT_INS.contains(&view.report.as_str())
                    && !ledger.reports.iter().any(|report| report.id == view.report)
                {
                    return fail("This report is missing from your local ledger.");
                }
                self.page = Page::Reports;
                self.report = view.report;
                self.report_state = ReportState::new(view.filter);
                self.report_state.source = view.source;
                self.selection = None;
                self.report_detail = None;
                self.form = None;
            }
        }
        self.clear_notice();
        Ok(())
    }
    fn edit_entry(&mut self, id: &str) -> Result<()> {
        let ledger = self.ledger.as_ref().ok_or("No ledger is open.")?;
        let entry = ledger
            .transactions
            .iter()
            .find(|e| e.id == id)
            .ok_or("Entry not found.")?;
        let mut form = entry_form(entry, &ledger.settings.currency, entry.id.clone());
        if let Err(reason) = can_edit(ledger, id) {
            form.kind = "View entry";
            form.set("locked reason", reason);
        }
        self.form = Some(form);
        self.clear_notice();
        Ok(())
    }
    fn edit_record(&mut self, kind: &'static str, id: String) -> Result<()> {
        let ledger = self.ledger.as_ref().ok_or("No ledger is open.")?;
        let mut form = Form::new(kind, id.clone());
        match kind {
            "Account" => {
                let record = ledger
                    .accounts
                    .iter()
                    .find(|a| a.id == id)
                    .ok_or("Account not found.")?;
                form.set("name", &record.name);
                form.set("type", &record.kind);
                form.set(
                    "amount",
                    decimal(if matches!(record.kind.as_str(), "card" | "loan") {
                        -record.opening
                    } else {
                        record.opening
                    }),
                );
            }
            "Schedule" => {
                let record = ledger
                    .bills
                    .iter()
                    .find(|b| b.id == id)
                    .ok_or("Schedule not found.")?;
                form.set("name", &record.name);
                form.set("type", &record.kind);
                form.set("amount", decimal(record.amount));
                form.set("date", record.start.to_string());
                form.set("account", &record.account);
                form.set("category", &record.category);
                form.set("interval", &record.interval);
            }
            "Budget" => {
                let record = ledger
                    .budgets
                    .iter()
                    .find(|b| b.id == id)
                    .ok_or("Budget not found.")?;
                form.set("amount", decimal(record.amount));
                form.set("category", &record.category);
            }
            "Savings goal" => {
                let record = ledger
                    .goals
                    .iter()
                    .find(|g| g.id == id)
                    .ok_or("Goal not found.")?;
                form.set("name", &record.name);
                form.set("amount", decimal(record.target));
                form.set("date", &record.date);
            }
            "Project" => {
                let record = ledger
                    .projects
                    .iter()
                    .find(|p| p.id == id)
                    .ok_or("Project not found.")?;
                form.set("name", &record.name);
                form.set("amount", decimal(record.budget));
                form.set("note", &record.note);
            }
            _ => return fail("Unknown record type."),
        }
        self.form = Some(form);
        self.clear_notice();
        Ok(())
    }
    fn save_form(&mut self) -> Result<()> {
        let form = self.form.clone().ok_or("No form is open.")?;
        if form.kind == "Open link" {
            return self.open_link(form.get("link"));
        }
        if matches!(
            form.kind,
            "Set password" | "Change password" | "Turn off App lock"
        ) {
            return self.save_lock(&form);
        }
        if form.kind == "Savings goal seek" {
            let plan = savings_goal_seek(
                form.amount("amount")?,
                form.amount("saved")?,
                form.date("date")?,
                form.date("new date")?,
            )?;
            self.set_notice(format!(
                "{} per month · {} payments · last payment {}",
                self.money(plan.monthly),
                plan.payments,
                plan.last
            ));
            return Ok(());
        }
        if form.kind == "Choose worksheet" {
            let Some(Pending::Workbook(bytes, _)) = &self.pending else {
                return fail("Choose an Excel file first.");
            };
            let csv = statement_sheet_csv(bytes, form.get("sheet"))?;
            let headers = statement_headers(&csv)?;
            self.pending = Some(Pending::Csv(csv, headers));
            self.new_form("Map statement");
            return Ok(());
        }
        let mut next = self.ledger.as_ref().ok_or("No ledger is open.")?.clone();
        let date = || form.date("date");
        let amount = || form.amount("amount");
        let name = form.get("name").trim();
        let account = form.get("account");
        let category = form.get("category");
        match form.kind {
            "Entry" => {
                let previous = next.transactions.iter().find(|e| e.id == form.id).cloned();
                if previous.is_some() {
                    can_edit(&next, &form.id)?;
                }
                let kind = form.get("type");
                let native = amount()?;
                let curr = form.get("currency");
                let orig = next
                    .transactions
                    .iter()
                    .find(|e| e.id == form.get("original"));
                let foreign_rate = if kind == "refund" {
                    orig.and_then(|e| e.foreign.as_ref().map(|f| (f.currency.clone(), f.rate)))
                } else if curr != next.settings.currency {
                    Some((
                        curr.to_owned(),
                        form.get("rate")
                            .replace(',', ".")
                            .parse::<f64>()
                            .map_err(|_| "Enter an exchange rate.")?,
                    ))
                } else {
                    None
                };
                let mut total = if let Some((_, rate)) = &foreign_rate {
                    convert(native, *rate)?
                } else {
                    native
                };
                if let Some(original) = orig.filter(|_| kind == "refund") {
                    let other: Vec<_> = next
                        .transactions
                        .iter()
                        .filter(|e| e.original.as_deref() == Some(&original.id) && e.id != form.id)
                        .collect();
                    let remaining =
                        original.entered() - other.iter().map(|e| e.entered()).sum::<i64>();
                    let base = original.amount - other.iter().map(|e| e.amount).sum::<i64>();
                    if native > remaining {
                        return fail("The refund is larger than the remaining purchase.");
                    }
                    if foreign_rate.is_some() {
                        total = if native == remaining {
                            base
                        } else {
                            total.min(base - 1)
                        };
                    }
                }
                let mut entry = Entry {
                    id: form.id.clone(),
                    name: if name.is_empty() {
                        kind.into()
                    } else {
                        name.into()
                    },
                    kind: kind.into(),
                    amount: total,
                    account: account.into(),
                    date: date()?,
                    note: form.get("note").into(),
                    project: if matches!(kind, "expense" | "income") {
                        form.get("project").into()
                    } else {
                        String::new()
                    },
                    category: matches!(kind, "expense" | "income").then(|| category.into()),
                    to: (kind == "transfer").then(|| form.get("to").into()),
                    original: (kind == "refund").then(|| form.get("original").into()),
                    parts: None,
                    foreign: foreign_rate.map(|(currency, rate)| Foreign {
                        currency,
                        amount: native,
                        rate,
                        parts: None,
                    }),
                    bill_id: previous.as_ref().and_then(|e| e.bill_id.clone()),
                    due: previous.as_ref().and_then(|e| e.due),
                    created: previous
                        .as_ref()
                        .and_then(|e| e.created)
                        .or_else(|| Some(chrono::Utc::now().timestamp_millis() as u64)),
                };
                if kind == "expense" && !form.parts.is_empty() {
                    let mut parts = vec![];
                    let mut entered = vec![];
                    let mut running = 0_i64;
                    let mut converted = 0_i64;
                    for (category, input) in &form.parts {
                        let value = parse_amount(input)?;
                        if value <= 0 {
                            return fail("Enter a positive amount for every split.");
                        }
                        running = running
                            .checked_add(value)
                            .ok_or("The split total is too large.")?;
                        let subtotal = entry
                            .foreign
                            .as_ref()
                            .map_or(Ok(running), |f| convert(running, f.rate))?;
                        parts.push(Part {
                            category: category.clone(),
                            amount: subtotal - converted,
                        });
                        entered.push(value);
                        converted = subtotal;
                    }
                    if running != native {
                        return fail("Split amounts must match the entry total.");
                    }
                    entry.category = Some(parts[0].category.clone());
                    entry.parts = Some(parts);
                    if let Some(f) = &mut entry.foreign {
                        f.parts = Some(entered);
                    }
                }
                if form.get("favorite") == "true" && kind != "refund" {
                    let mut saved = entry.clone();
                    saved.id = id();
                    saved.bill_id = None;
                    saved.due = None;
                    saved.created = None;
                    next.favorites.push(saved);
                }
                next.transactions.retain(|e| e.id != entry.id);
                next.transactions.push(entry);
            }
            "Account" => put_record(
                &mut next.accounts,
                |r| &r.id,
                Account {
                    id: form.id.clone(),
                    name: name.into(),
                    kind: form.get("type").into(),
                    opening: if matches!(form.get("type"), "card" | "loan") {
                        -amount()?
                    } else {
                        amount()?
                    },
                },
            ),
            "Category" => {
                if let Some(category) = next.categories.iter_mut().find(|c| c.id == form.id) {
                    category.name = name.into();
                    category.archived = form.get("archived") == "true";
                } else {
                    next.categories.push(Category {
                        id: form.id.clone(),
                        name: name.into(),
                        kind: form.get("type").into(),
                        icon: "grid".into(),
                        color: (next.categories.len() % 8) as u8,
                        archived: false,
                    });
                }
                if self.entry_draft.is_some() {
                    self.commit(next, "Category added.")?;
                    self.form = self.entry_draft.take();
                    if let Some(entry) = &mut self.form {
                        entry.set("category", &form.id);
                        entry.set("search category", "");
                    }
                    return Ok(());
                }
            }
            "Schedule" => put_record(
                &mut next.bills,
                |r| &r.id,
                Bill {
                    id: form.id.clone(),
                    name: name.into(),
                    kind: form.get("type").into(),
                    amount: amount()?,
                    start: date()?,
                    interval: form.get("interval").into(),
                    account: account.into(),
                    category: category.into(),
                },
            ),
            "Confirm schedule" => {
                let bill = next
                    .bills
                    .iter()
                    .find(|b| b.id == form.get("bill"))
                    .ok_or("Select a schedule.")?;
                let due = date()?;
                if !occurrences(bill.start, &bill.interval, due, due).contains(&due) {
                    return fail("Choose a valid due date for the schedule.");
                }
                let kind = if bill.kind == "paycheck" {
                    "income"
                } else {
                    "expense"
                };
                next.transactions.push(Entry {
                    id: id(),
                    name: bill.name.clone(),
                    kind: kind.into(),
                    amount: amount()?,
                    account: bill.account.clone(),
                    date: form.date("paid date")?,
                    note: String::new(),
                    project: String::new(),
                    category: Some(bill.category.clone()),
                    to: None,
                    original: None,
                    parts: None,
                    foreign: None,
                    bill_id: Some(bill.id.clone()),
                    due: Some(due),
                    created: None,
                });
            }
            "Budget" => put_record(
                &mut next.budgets,
                |r| &r.id,
                Budget {
                    id: form.id.clone(),
                    category: category.into(),
                    amount: amount()?,
                },
            ),
            "Savings goal" => {
                let history = next
                    .goals
                    .iter()
                    .find(|g| g.id == form.id)
                    .map_or_else(Vec::new, |g| g.contributions.clone());
                put_record(
                    &mut next.goals,
                    |r| &r.id,
                    Goal {
                        id: form.id.clone(),
                        name: name.into(),
                        target: amount()?,
                        date: form.get("date").into(),
                        contributions: history,
                    },
                );
            }
            "Contribution" => next
                .goals
                .iter_mut()
                .find(|g| g.id == form.get("goal"))
                .ok_or("Select a savings goal.")?
                .contributions
                .push(Contribution {
                    id: id(),
                    amount: amount()?,
                    date: date()?,
                }),
            "Project" => put_record(
                &mut next.projects,
                |r| &r.id,
                Project {
                    id: form.id.clone(),
                    name: name.into(),
                    budget: amount()?,
                    note: form.get("note").into(),
                },
            ),
            "Asset" => next.assets.push(Asset {
                id: form.id.clone(),
                name: name.into(),
                valuations: vec![Valuation {
                    date: date()?,
                    amount: amount()?,
                }],
            }),
            "Valuation" => {
                let value = Valuation {
                    date: date()?,
                    amount: amount()?,
                };
                let asset = next
                    .assets
                    .iter_mut()
                    .find(|a| a.id == form.get("asset"))
                    .ok_or("Select an asset.")?;
                asset.valuations.retain(|v| v.date != value.date);
                asset.valuations.push(value);
            }
            "Debt plan" => next.debt_plans.push(DebtPlan {
                id: form.id.clone(),
                name: name.into(),
                account: account.into(),
                from: form.get("from").into(),
                amount: amount()?,
                start: date()?,
                interval: form.get("interval").into(),
            }),
            "Import rule" => next.rules.push(Rule {
                id: form.id.clone(),
                contains: name.into(),
                category: category.into(),
            }),
            "Scenario" => {
                let date = date()?;
                let amount = amount()?;
                let kind = form.get("scenario kind");
                if amount <= 0 {
                    return fail("Enter a positive amount.");
                }
                let mut changes = vec![ScenarioChange {
                    date,
                    amount: if kind == "Extra income" {
                        amount
                    } else {
                        -amount
                    },
                    name: name.into(),
                }];
                if kind == "Late paycheck" {
                    let delayed = form.date("new date")?;
                    if delayed <= date {
                        return fail("The new payday must be after the original date.");
                    }
                    changes.push(ScenarioChange {
                        date: delayed,
                        amount,
                        name: name.into(),
                    });
                }
                next.scenarios.push(Scenario {
                    id: form.id.clone(),
                    name: name.into(),
                    changes,
                });
            }
            "Reconcile" => {
                let date = date()?;
                next.reconciliations.push(Reconciliation {
                    id: form.id.clone(),
                    account: account.into(),
                    date,
                    balance: amount()?,
                    entries: statement_ids(&next, account, date),
                });
            }
            "Review note" => {
                next.notes.insert(
                    self.period.format("%Y-%m").to_string(),
                    form.get("note").trim().into(),
                );
            }
            "Month close" => {
                let through = date()?;
                if through > today() {
                    return fail("Choose a closing date on or before today.");
                }
                let from = cycle_start(through, next.settings.start_day);
                let totals = summarize(
                    &next,
                    &Filter {
                        from: Some(from),
                        through: Some(through),
                        ..Filter::default()
                    },
                );
                let snapshot = MonthClose {
                    id: form.id.clone(),
                    period: from.format("%Y-%m").to_string(),
                    date: through,
                    income: totals.income,
                    expense: totals.expense,
                    net_worth: net_worth(&next, through),
                    notes: close_notes(&form),
                    accounts: next
                        .accounts
                        .iter()
                        .map(|a| (a.name.clone(), balance(&next, &a.id, Some(through))))
                        .collect(),
                };
                next.month_closes.push(snapshot);
            }
            "Report" | "Edit tile" => {
                let tile = Tile {
                    id: if form.kind == "Edit tile" {
                        form.id.clone()
                    } else {
                        id()
                    },
                    title: name.into(),
                    chart: form.get("chart").into(),
                    measure: form.get("measure").into(),
                    group: form.get("group").into(),
                    column: form.get("column").into(),
                    width: form.get("width").parse().unwrap_or(1),
                };
                if let Some(report) = next.reports.iter_mut().find(|r| r.id == form.get("report")) {
                    if let Some(previous) = report.tiles.iter_mut().find(|t| t.id == tile.id) {
                        *previous = tile;
                    } else {
                        report.tiles.push(tile);
                    }
                } else {
                    next.reports.push(Report {
                        id: form.id.clone(),
                        name: name.into(),
                        filter: self.report_state.filter.clone(),
                        tiles: vec![tile],
                    });
                    self.report = form.id.clone();
                }
            }
            "Save view" => {
                let mut tiles = next
                    .reports
                    .iter()
                    .find(|r| r.id == self.report)
                    .map_or_else(
                        || reporting::built_in(&self.report),
                        |report| report.tiles.clone(),
                    );
                for tile in &mut tiles {
                    if self.report_state.source.as_ref() == Some(&tile.id) {
                        self.report_state.source = Some(id());
                        tile.id = self.report_state.source.clone().unwrap();
                    } else {
                        tile.id = id();
                    }
                }
                next.reports.push(Report {
                    id: form.id.clone(),
                    name: name.into(),
                    filter: self.report_state.filter.clone(),
                    tiles,
                });
            }
            "Calculated measure" => {
                if name.is_empty() || name.chars().count() > 100 {
                    return fail("Enter a measure name up to 100 characters.");
                }
                next.measures.push(AnalysisMeasure {
                    id: form.id.clone(),
                    name: name.into(),
                    operation: form.get("operation").into(),
                    left: form.get("left").into(),
                    right: form.get("right").into(),
                });
            }
            "Map statement" => {
                let Some(Pending::Csv(csv, headers)) = &self.pending else {
                    return fail("Choose a statement file first.");
                };
                let index = |field| {
                    form.get(field)
                        .parse::<usize>()
                        .map_err(|_| "Map every required column.".to_string())
                };
                let mapping = if let Some(profile) = next
                    .import_profiles
                    .iter()
                    .find(|p| p.id == form.get("profile"))
                {
                    profile.mapping(headers)?
                } else {
                    Mapping {
                        date: index("date column")?,
                        description: index("description column")?,
                        amount: index("amount column")?,
                        invert: form.get("invert") == "true",
                        day_first: form.get("day first") == "true",
                    }
                };
                let profile = (!name.is_empty())
                    .then(|| ImportProfile::from_mapping(id(), name.into(), headers, &mapping))
                    .transpose()?;
                let rows = statement_preview(&next, account, csv, &mapping)?;
                let selected = rows
                    .iter()
                    .filter(|r| r.matches.is_empty() && !r.repeated_in_file)
                    .map(|r| (r.row, r.suggestion.clone()))
                    .collect();
                self.pending = Some(Pending::Statement(rows, selected, profile));
                self.form = Some(Form::new("Import statement", account.into()));
                return Ok(());
            }
            "Import statement" => {
                let Some(Pending::Statement(rows, selected, profile)) = &self.pending else {
                    return fail("Preview a statement first.");
                };
                if selected.is_empty() {
                    return fail("Choose rows to import.");
                }
                if let Some(profile) = profile {
                    next.import_profiles.push(profile.clone());
                }
                for row in rows.iter().filter(|r| selected.contains_key(&r.row)) {
                    let chosen = &selected[&row.row];
                    let category = if next
                        .categories
                        .iter()
                        .any(|c| c.id == *chosen && !c.archived)
                    {
                        chosen.clone()
                    } else {
                        next.categories
                            .iter()
                            .find(|c| !c.archived)
                            .ok_or("Add a category before importing.")?
                            .id
                            .clone()
                    };
                    next.transactions.push(Entry {
                        id: id(),
                        name: row.name.clone(),
                        kind: if row.amount < 0 {
                            "expense".into()
                        } else {
                            "income".into()
                        },
                        amount: row.amount.abs(),
                        account: form.id.clone(),
                        date: row.date,
                        note: String::new(),
                        project: String::new(),
                        category: Some(category),
                        to: None,
                        original: None,
                        parts: None,
                        foreign: None,
                        bill_id: None,
                        due: None,
                        created: None,
                    });
                }
            }
            "Restore backup" | "Merge backup" => {
                let Some(Pending::Backup(content)) = &self.pending else {
                    return fail("Choose a backup first.");
                };
                let decoded = decode_backup(content, form.get("password"))?;
                if form.kind == "Merge backup" {
                    let preview = preview_merge(&next, &decoded)?;
                    self.pending =
                        Some(Pending::Merge(decoded, vec![None; preview.conflicts.len()]));
                    self.form = Some(Form::new("Confirm merge", id()));
                } else {
                    self.pending = Some(Pending::Merge(decoded, vec![]));
                    self.form = Some(Form::new("Confirm restore", id()));
                }
                return Ok(());
            }
            "Confirm merge" | "Confirm restore" => {
                let Some(Pending::Merge(incoming, choices)) = &self.pending else {
                    return fail("Choose a backup first.");
                };
                if form.kind == "Confirm restore" {
                    next = incoming.clone();
                } else {
                    let choices = choices
                        .iter()
                        .copied()
                        .collect::<Option<Vec<_>>>()
                        .ok_or("Choose a version for every conflict.")?;
                    next = merge(&next, incoming, &choices)?;
                }
            }
            "Encrypted backup" => return fail("Use Save backup to create the backup."),
            _ => return fail("Unknown form."),
        }
        if form.kind == "Confirm restore" && self.personal.is_some() {
            self.store
                .as_mut()
                .ok_or("Mizan could not open the database.")?
                .save(&next)?;
            self.personal = None;
            self.ledger = Some(next);
            self.reset_view();
            self.set_notice("Backup restored.");
            return Ok(());
        }
        self.commit(next, "Saved.")?;
        if form.kind == "Scenario" {
            self.scenario = form.id;
        } else if form.kind == "Save view" {
            self.report = form.id;
        }
        self.form = None;
        self.pending = None;
        Ok(())
    }
    fn write(&self, kind: &'static str) -> Result<Task<Message>> {
        let ledger = self.ledger.as_ref().ok_or("No ledger is open.")?.clone();
        let mut filter = if self.page == Page::Reports {
            self.report_state.filter.clone()
        } else {
            self.filter.clone()
        };
        if self.page == Page::Transactions {
            filter.search = self.search.clone();
        }
        let selection = self.selection.clone();
        let password = self
            .form
            .as_ref()
            .map(|f| f.get("password").to_owned())
            .unwrap_or_default();
        let confirmation = self
            .form
            .as_ref()
            .map(|f| f.get("confirm").to_owned())
            .unwrap_or_default();
        if kind == "Encrypted backup" {
            if password != confirmation {
                return fail("The passwords must match.");
            }
            if password.chars().count() < 12 {
                return fail("Use a password of at least 12 characters.");
            }
        }
        let content = move || match kind {
            "Encrypted backup" => {
                let mut entropy = [0_u8; 28];
                getrandom::fill(&mut entropy).map_err(stringify)?;
                Ok(encode_backup(&ledger, &password, &entropy)?.into_bytes())
            }
            "CSV" => csv_export_selected(&ledger, &filter, selection.as_ref()),
            _ => serde_json::to_vec_pretty(&ledger).map_err(stringify),
        };
        Ok(Task::perform(
            async move {
                let extension = if kind == "CSV" { "csv" } else { "json" };
                let Some(file) = rfd::AsyncFileDialog::new()
                    .set_file_name(format!("mizan-{}.{extension}", today()))
                    .save_file()
                    .await
                else {
                    return Ok(None);
                };
                let path = file.path().to_path_buf();
                let bytes = content()?;
                std::fs::write(&path, bytes).map_err(stringify)?;
                Ok(Some(path))
            },
            Message::Written,
        ))
    }
    fn palette(&self) -> design::Palette {
        if self
            .ledger
            .as_ref()
            .is_some_and(|l| l.settings.theme == "dark")
        {
            design::DARK
        } else {
            design::LIGHT
        }
    }
    fn period_bounds(&self) -> (NaiveDate, NaiveDate) {
        let next = self
            .period
            .checked_add_months(Months::new(1))
            .unwrap_or(self.period);
        (self.period, (next - Days::new(1)).max(self.period))
    }
    fn sync_dates(&mut self) {
        self.dates = [self.filter.from, self.filter.through]
            .map(|date| date.map_or(String::new(), |d| d.to_string()));
    }
    fn reset_view(&mut self) {
        self.page = Page::Overview;
        self.period = cycle_start(
            today(),
            self.ledger.as_ref().map_or(1, |l| l.settings.start_day),
        );
        self.form = None;
        self.entry_draft = None;
        self.pending = None;
        self.deletion = None;
        self.selection = None;
        self.report_detail = None;
        self.report_drawer = None;
        self.undo = None;
        self.highlighted = None;
        self.report = "Cash flow".into();
        if let Some(ledger) = &self.ledger {
            self.report_state = ReportState::defaults(ledger);
        }
        self.clear_notice();
    }
    fn money(&self, amount: i64) -> String {
        let settings = &self.ledger.as_ref().unwrap().settings;
        if settings.hide {
            return "••••".into();
        }
        format_currency(&settings.currency, amount)
    }
    fn view(&self) -> Element<'_, Message> {
        let p = self.palette();
        if self.locked {
            return self.locked_view();
        }
        let Some(ledger) = &self.ledger else {
            return container(text(&self.notice).size(22)).padding(36).into();
        };
        let brand = row![
            container(design::icon("brand", 22., Color::WHITE))
                .center(34)
                .style(move |_| design::box_style(p.fill, Color::TRANSPARENT, 9.)),
            text("Mizan")
                .size(25)
                .font(design::BOLD)
                .color(Color::WHITE)
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        let nav_items = [
            (Page::Overview, "home"),
            (Page::Transactions, "activity"),
            (Page::Accounts, "wallet"),
            (Page::Plan, "plan"),
            (Page::Insights, "insights"),
            (Page::Reports, "reports"),
            (Page::Planning, "forecast"),
        ]
        .into_iter()
        .fold(column![].spacing(4), |items, (page, glyph)| {
            items.push(design::nav(
                page.label(),
                glyph,
                self.page == page,
                Message::Go(page),
                p,
            ))
        });
        let rail = column![
            container(brand).padding([4, 4]),
            design::divider(p.rail_line),
            scrollable(nav_items)
                .height(Length::Fill)
                .width(Length::Fill)
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(4).scroller_width(4),
                )),
            design::divider(p.rail_line),
            design::nav(
                "Settings",
                "settings",
                self.page == Page::Data,
                Message::Go(Page::Data),
                p,
            ),
            container(
                row![
                    design::icon("lock", 14., p.rail_text),
                    text("Stored on this device").size(12).color(p.rail_text)
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([4, 8]),
        ]
        .spacing(12);
        let content = match self.page {
            Page::Overview => self.overview(ledger, false),
            Page::Insights => self.overview(ledger, true),
            Page::Transactions => self.activity(ledger),
            Page::Accounts => self.accounts(ledger),
            Page::Plan => self.plan(ledger),
            Page::Planning => self.planning(ledger),
            Page::Reports => self.reports(ledger),
            Page::Data => self.settings(ledger),
        };
        let mut page = column![].spacing(19);
        if self.personal.is_some() {
            page = page.push(
                row![
                    design::icon("info", 15., p.muted),
                    text("Edits to the sample ledger are temporary")
                        .size(14)
                        .color(p.muted)
                        .width(Length::Fill),
                    design::link("Open my ledger", Message::OpenPersonal)
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
        }
        let mut actions = row![text(if self.personal.is_some() {
            "Sample ledger"
        } else {
            "Personal ledger"
        })
        .size(16)
        .font(design::SEMIBOLD)
        .color(p.muted)
        .width(Length::Fill)]
        .spacing(9)
        .align_y(Alignment::Center);
        if self.lock_enabled {
            actions = actions
                .push(design::glyph_button("lock", "Lock now", false).on_press(Message::LockNow));
        }
        actions = actions
            .push(
                design::glyph_button(
                    "search",
                    if self.page == Page::Transactions {
                        "Find any entry"
                    } else {
                        "Find an entry  ·  Ctrl+F"
                    },
                    false,
                )
                .on_press(Message::New("Find an entry")),
            )
            .push(design::primary_glyph("plus", "New entry").on_press(Message::New("Entry")));
        let header = container(actions)
            .padding([11, 26])
            .width(Length::Fill)
            .style(move |_| design::box_style(p.paper, p.border, 0.));
        if self.form.is_none()
            && self.deletion.is_none()
            && self.report_drawer.is_none()
            && !self.notice.is_empty()
        {
            let mut feedback = row![text(&self.notice)
                .font(design::SEMIBOLD)
                .color(if self.notice_is_error { p.danger } else { p.ink })
                .width(Length::Fill)]
            .spacing(9)
            .align_y(Alignment::Center);
            if self.undo.is_some() {
                feedback = feedback
                    .push(design::glyph_button("back", "Undo", false).on_press(Message::UndoEntry));
            }
            let notice = container(feedback)
                .padding([8, 14])
                .width(Length::Fill)
                .style(move |_| design::box_style(p.tint, Color::TRANSPARENT, 7.));
            page = page.push(notice);
        }
        let body = column![
            header,
            scrollable(container(page.push(content)).padding([22, 26]))
                .id(scrollable::Id::new("page scroll"))
                .height(Length::Fill)
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(4).scroller_width(4)
                ))
        ];
        let base = row![
            container(rail)
                .padding([14, 12])
                .width(224)
                .height(Length::Fill)
                .style(move |_| design::box_style(p.rail, Color::TRANSPARENT, 0.)),
            body.width(Length::Fill).height(Length::Fill),
        ];
        let modal: Option<(Element<'_, Message>, Element<'_, Message>, Option<Element<'_, Message>>, bool)> =
            if let Some((section, id)) = &self.deletion {
                let transaction = (*section == "transactions")
                    .then(|| ledger.transactions.iter().find(|entry| &entry.id == id))
                    .flatten();
                let title = if transaction.is_some() {
                    "Delete this entry?"
                } else {
                    "Remove this record?"
                };
                let label = if transaction.is_some() {
                    "Delete entry"
                } else {
                    "Remove"
                };
                let header = column![
                    row![
                        design::section(title).size(26).width(Length::Fill),
                        design::glyph_button("close", "Close", false).on_press(Message::Cancel),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    design::divider(p.border),
                ]
                .spacing(12)
                .into();
                let mut dialog = column![].spacing(10);
                if let Some(entry) = transaction {
                    dialog = dialog.push(text(&entry.name).font(design::SEMIBOLD));
                    if ledger
                        .transactions
                        .iter()
                        .any(|other| other.original.as_deref() == Some(&entry.id))
                    {
                        dialog = dialog.push(
                            text("Deleting this entry also deletes its linked refunds.")
                                .color(p.muted),
                        );
                    }
                } else {
                    dialog = dialog.push(
                        text("This removes the selected record from your ledger.").color(p.muted),
                    );
                }
                let actions = row![
                    Space::with_width(Length::Fill),
                    design::glyph_button("close", "Cancel", false).on_press(Message::Cancel),
                    design::primary(label).on_press(Message::ConfirmDelete),
                ]
                .spacing(12)
                .align_y(Alignment::Center)
                .into();
                Some((header, dialog.into(), Some(actions), false))
            } else if let Some(form) = &self.form {
                let is_entry_drawer = matches!(form.kind, "Entry" | "View entry");
                if is_entry_drawer {
                    let entry_exists = ledger.transactions.iter().any(|entry| entry.id == form.id);
                    let title = match (form.kind, entry_exists) {
                        ("View entry", _) => "Entry details",
                        (_, true) => "Edit entry",
                        _ => "New entry",
                    };
                    let mut heading = row![design::section(title).size(28).width(Length::Fill)]
                        .spacing(8)
                        .align_y(Alignment::Center);
                    if entry_exists {
                        heading = heading.push(
                            design::text_action("link", "Copy link")
                                .on_press(Message::CopyEntryLink(form.id.clone())),
                        );
                    }
                    let header = column![
                        heading.push(
                            design::secondary(design::icon("close", 18., p.ink))
                                .on_press(Message::Cancel),
                        ),
                        design::divider(p.border),
                    ]
                    .spacing(12)
                    .into();
                    let (_, body, _) = self.form_view(ledger, form);
                    let actions = (form.kind == "Entry").then(|| {
                        row![
                            Space::with_width(Length::Fill),
                            design::glyph_button("close", "Cancel", false)
                                .on_press(Message::Cancel),
                            design::primary_glyph(
                                "check",
                                if entry_exists {
                                    "Save changes"
                                } else {
                                    "Save entry"
                                }
                            )
                            .on_press(Message::Save),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center)
                        .into()
                    });
                    Some((header, body, actions, true))
                } else {
                    let (header, body, actions) = self.form_view(ledger, form);
                    Some((header, body, actions, false))
                }
            } else if let Some((_, cell, title)) = &self.report_drawer {
                let (header, body) = self.report_entries_drawer(ledger, cell, title);
                Some((header, body, None, true))
            } else {
                None
            };
        let base = design::inert(base, modal.is_some());
        if let Some((header, body, actions, drawer)) = modal {
            let body_padding: iced::Padding = if drawer {
                iced::Padding::ZERO.left(2).right(10)
            } else {
                iced::Padding::ZERO.left(2).right(10)
            };
            let body_scroll = scrollable(container(body).padding(body_padding).width(Length::Fill))
                .id(scrollable::Id::new("modal scroll"))
                .height(if drawer { Length::Fill } else { Length::Shrink })
                .width(Length::Fill)
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(4).scroller_width(4),
                ));
            let mut footer = column![].spacing(10).width(Length::Fill);
            let mut has_footer = false;
            if !self.notice.is_empty() {
                has_footer = true;
                footer = footer.push(
                    text(&self.notice)
                        .size(15)
                        .font(design::SEMIBOLD)
                        .color(if self.notice_is_error {
                            p.danger
                        } else {
                            p.accent
                        }),
                );
            }
            if let Some(actions) = actions {
                has_footer = true;
                footer = footer.push(design::divider(p.border)).push(actions);
            }
            let footer_el: Element<'_, Message> = if has_footer {
                footer.into()
            } else {
                Space::with_height(0).into()
            };
            let dialog = design::modal_frame(header, body_scroll, footer_el, 12., drawer);
            let card = container(dialog)
                .padding(24)
                .max_width(if drawer { 475 } else { 655 })
                .width(Length::Fill)
                .height(if drawer { Length::Fill } else { Length::Shrink })
                .max_height(if drawer { f32::INFINITY } else { 690. })
                .style(move |_| {
                    design::box_style(p.paper, p.border, if drawer { 0. } else { 13. })
                });
            let backdrop = container(card)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(if drawer { 0 } else { 22 })
                .align_x(if drawer {
                    Alignment::End
                } else {
                    Alignment::Center
                })
                .align_y(Alignment::Center)
                .style(|_| {
                    container::Style::default().background(Color::from_rgba(0.07, 0.11, 0.20, 0.48))
                });
            iced::widget::stack![base, opaque(backdrop)].into()
        } else {
            iced::widget::stack![base].into()
        }
    }
    fn activity<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let palette = self.palette();
        let mut filter = self.filter.clone();
        filter.search = self.search.clone();
        let ids = entry_ids(ledger, &filter);
        let mut rows: Vec<_> = ledger
            .transactions
            .iter()
            .filter(|e| {
                ids.binary_search(&e.id).is_ok()
                    && self
                        .selection
                        .as_ref()
                        .is_none_or(|ids| ids.contains(&e.id))
            })
            .collect();
        let label = |id: &str| label_for(ledger, id).to_lowercase();
        let category_label = |entry: &Entry| {
            let category = entry.category.as_deref().or_else(|| {
                entry.original.as_deref().and_then(|id| {
                    ledger
                        .transactions
                        .iter()
                        .find(|original| original.id == id)
                        .and_then(|original| original.category.as_deref())
                })
            });
            category.map_or_else(|| "—".into(), |id| label_for(ledger, id))
        };
        rows.sort_by(|a, b| {
            let order = match self.order.0 {
                "Description" => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                "Account" => label(&a.account).cmp(&label(&b.account)),
                "Category" => category_label(a)
                    .to_lowercase()
                    .cmp(&category_label(b).to_lowercase()),
                "Amount" => activity_amount(a).cmp(&activity_amount(b)),
                _ => (a.date, a.created).cmp(&(b.date, b.created)),
            }
            .then_with(|| a.id.cmp(&b.id));
            if self.order.1 {
                order.reverse()
            } else {
                order
            }
        });
        let optional = [
            ("Date", Length::Fixed(96.)),
            ("Account", Length::FillPortion(2)),
            ("Category", Length::FillPortion(2)),
            ("Amount", Length::Fixed(168.)),
        ];
        let mut columns = row![text("Columns").size(14).color(palette.muted)]
            .spacing(10)
            .align_y(Alignment::Center);
        for (name, _) in optional {
            columns = columns.push(
                checkbox(name, self.columns.contains(name))
                    .size(16)
                    .text_size(14)
                    .on_toggle(move |checked| Message::Column(name, checked)),
            );
        }
        let heading = |name, width| {
            let label = text(name)
                .size(14)
                .font(design::SEMIBOLD)
                .color(if self.order.0 == name {
                    palette.accent
                } else {
                    palette.muted
                });
            let mut control = row![label].spacing(4).align_y(Alignment::Center);
            if self.order.0 == name {
                control = control.push(design::icon(
                    if self.order.1 { "down" } else { "up" },
                    13.,
                    palette.accent,
                ));
            }
            button(
                container(control)
                    .width(Length::Fill)
                    .align_x(if name == "Amount" {
                        Alignment::End
                    } else {
                        Alignment::Start
                    }),
            )
            .padding([7, 0])
            .style(button::text)
            .width(width)
            .on_press(Message::Sort(name))
        };
        let mut header = row![heading("Description", Length::FillPortion(3))].spacing(10);
        for (name, width) in optional {
            if self.columns.contains(name) {
                header = header.push(heading(name, width));
            }
        }
        let filtered = !self.search.is_empty()
            || !self.filter.account.is_empty()
            || !self.filter.category.is_empty()
            || !self.filter.project.is_empty()
            || !self.filter.kind.is_empty()
            || self.filter.from.is_some()
            || self.filter.through.is_some()
            || self.dates.iter().any(|date| !date.is_empty());
        let mut search = row![text_input("Search activity  ·  Ctrl+F", &self.search)
            .id(text_input::Id::new("activity search"))
            .on_input(Message::Search)
            .padding([9, 11])
            .style(design::field)]
        .spacing(10)
        .align_y(Alignment::Center);
        if filtered {
            search = search.push(
                design::glyph_button("close", "Reset filters", false)
                    .on_press(Message::ClearActivityFilters),
            );
        }
        let mut content = column![search, self.filters(ledger)].spacing(12);
        if let Some((amount, title, percentage)) = &self.report_detail {
            content = column![
                row![
                    design::glyph_button("back", "Back to report", false)
                        .on_press(Message::BackToReport),
                    column![
                        text(title).size(16).font(design::SEMIBOLD),
                        text(self.report_value(*amount, *percentage))
                            .size(15)
                            .color(palette.muted)
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                ]
                .align_y(Alignment::Center)
                .spacing(12),
                content
            ]
            .spacing(14);
        }
        let count = rows.len();
        let results = text(if count == 1 {
            "1 entry".to_owned()
        } else {
            format!("{count} entries")
        })
        .size(15)
        .font(design::SEMIBOLD)
        .width(Length::Fill);
        if rows.is_empty() {
            let (title, detail) = if ledger.transactions.is_empty() {
                (
                    "No entries yet",
                    "Add an entry to start tracking your money.",
                )
            } else {
                (
                    "No matching entries",
                    "Adjust your search or filters to see more entries.",
                )
            };
            content = content.push(design::divider(palette.border)).push(
                container(
                    column![
                        design::section(title),
                        text(detail).size(15).color(palette.muted),
                    ]
                    .spacing(4),
                )
                .padding([14, 0]),
            );
        } else {
            content = content
                .push(design::divider(palette.border))
                .push(
                    row![results, columns]
                        .spacing(12)
                        .align_y(Alignment::Center),
                )
                .push(container(header.push(Space::with_width(90))).padding([0, 5]));
        }
        for entry in rows {
            let glyph = match entry.kind.as_str() {
                "transfer" => "transfer",
                "refund" => "refund",
                _ => ledger
                    .categories
                    .iter()
                    .find(|c| Some(c.id.as_str()) == entry.category.as_deref())
                    .map_or("grid", |category| category.icon.as_str()),
            };
            let mut item = row![button(
                row![
                    design::badge(glyph, palette),
                    text(&entry.name).font(design::SEMIBOLD).width(Length::Fill)
                ]
                .spacing(8)
                .align_y(Alignment::Center)
            )
            .padding(0)
            .style(button::text)
            .width(Length::FillPortion(3))
            .on_press(Message::EditEntry(entry.id.clone()))]
            .spacing(10);
            for (name, width) in optional {
                if !self.columns.contains(name) {
                    continue;
                }
                if name == "Amount" {
                    let mut amount_col = column![text(self.money(activity_amount(entry)))
                        .font(design::SEMIBOLD)
                        .wrapping(text::Wrapping::None)
                        .width(Length::Fill)
                        .align_x(Alignment::End)]
                    .spacing(2)
                    .align_x(Alignment::End)
                    .width(Length::Fill);
                    if let Some(foreign) = entry.foreign.as_ref().filter(|_| !ledger.settings.hide)
                    {
                        amount_col = amount_col.push(
                            text(format_currency(&foreign.currency, foreign.amount))
                                .size(13)
                                .color(palette.muted)
                                .wrapping(text::Wrapping::None)
                                .width(Length::Fill)
                                .align_x(Alignment::End),
                        );
                    }
                    item = item.push(container(amount_col).align_right(width));
                } else {
                    let value = match name {
                        "Date" => entry.date.to_string(),
                        "Account" => label_for(ledger, &entry.account),
                        _ => category_label(entry),
                    };
                    item = item.push(text(value).width(width).color(palette.muted));
                }
            }
            content = content.push(design::divider(palette.border)).push(
                container(
                    item.push(
                        design::text_action("trash", "Delete")
                            .width(90)
                            .on_press(Message::Delete("transactions", entry.id.clone())),
                    )
                    .align_y(iced::Alignment::Center),
                )
                .width(Length::Fill)
                .padding([3, 5])
                .style(move |_| {
                    design::box_style(
                        if self.highlighted.as_ref() == Some(&entry.id) {
                            palette.tint
                        } else {
                            Color::TRANSPARENT
                        },
                        Color::TRANSPARENT,
                        5.,
                    )
                }),
            );
        }
        column![
            row![
                design::title("Activity").width(Length::Fill),
                design::glyph_button("download", "Export CSV", false)
                    .on_press(Message::Write("CSV"))
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            container(content)
                .padding([18, 21])
                .width(Length::Fill)
                .style(design::panel_surface),
        ]
        .spacing(17)
        .into()
    }
    fn accounts<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let palette = self.palette();
        let account_actions = row![
            design::glyph_button("check", "Reconcile", false)
                .on_press_maybe((!ledger.accounts.is_empty()).then_some(Message::New("Reconcile"))),
            design::primary_glyph("plus", "Add account").on_press(Message::New("Account")),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        let mut accounts = column![].spacing(8);
        if ledger.accounts.is_empty() {
            accounts = accounts
                .push(text("Add an account to start tracking balances.").color(palette.muted));
        } else {
            accounts = accounts.push(
                row![
                    design::action_text("Account")
                        .color(palette.muted)
                        .width(Length::Fill),
                    container(design::action_text("Balance").color(palette.muted)).align_right(172),
                    container(design::action_text("Actions").color(palette.muted)).align_right(236),
                ]
                .spacing(12),
            );
        }
        for account in &ledger.accounts {
            let balance = self.money(balance(ledger, &account.id, Some(today())));
            let pay: Element<'a, Message> = if matches!(account.kind.as_str(), "card" | "loan") {
                design::text_action("transfer", "Pay")
                    .on_press(Message::PayDebt(account.id.clone()))
                    .into()
            } else {
                Space::new(0, 0).into()
            };
            accounts = accounts.push(design::divider(palette.border)).push(
                row![
                    row![
                        design::badge(
                            if account.kind == "card" {
                                "card"
                            } else {
                                "wallet"
                            },
                            palette
                        ),
                        column![
                            text(&account.name).font(design::SEMIBOLD),
                            text(account_kind_label(&account.kind))
                                .size(14)
                                .color(palette.muted),
                        ]
                        .spacing(3)
                        .width(Length::Fill)
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                    container(
                        text(balance)
                            .font(design::SEMIBOLD)
                            .wrapping(text::Wrapping::None),
                    )
                    .align_right(172),
                    container(
                        row![
                            pay,
                            design::text_action("edit", "Edit")
                                .on_press(Message::EditRecord("Account", account.id.clone())),
                            design::text_action("trash", "Remove")
                                .on_press(Message::Delete("accounts", account.id.clone())),
                        ]
                        .spacing(2)
                        .align_y(Alignment::Center)
                    )
                    .align_right(236),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            );
        }

        let mut assets = column![].spacing(8);
        if ledger.assets.is_empty() {
            assets = assets.push(text("No assets yet.").color(palette.muted));
        }
        for asset in &ledger.assets {
            let valuation = asset
                .valuations
                .iter()
                .filter(|valuation| valuation.date <= today())
                .max_by_key(|valuation| valuation.date);
            assets = assets.push(
                row![
                    text(&asset.name).font(design::SEMIBOLD).width(Length::Fill),
                    text(valuation.map_or_else(
                        || "No valuation".to_owned(),
                        |valuation| self.money(valuation.amount),
                    ))
                    .font(design::SEMIBOLD),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            );
        }
        let asset_actions = row![
            design::glyph_button("edit", "Record value", false)
                .on_press_maybe((!ledger.assets.is_empty()).then_some(Message::New("Valuation"))),
            design::glyph_button("plus", "Add asset", false).on_press(Message::New("Asset")),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let mut statements = column![].spacing(8);
        if ledger.reconciliations.is_empty() {
            statements =
                statements.push(text("No reconciled statements yet.").color(palette.muted));
        }
        for statement in &ledger.reconciliations {
            statements = statements.push(
                row![
                    column![
                        text(label_for(ledger, &statement.account)).font(design::SEMIBOLD),
                        text(statement.date.format("%b %-d, %Y").to_string())
                            .size(14)
                            .color(palette.muted),
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                    text(self.money(statement.balance)).font(design::SEMIBOLD),
                    design::text_action("back", "Reopen")
                        .on_press(Message::Delete("reconciliations", statement.id.clone())),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            );
        }

        column![
            design::title("Accounts"),
            design::panel("Account balances", Some(account_actions.into()), accounts),
            design::panel("Assets", Some(asset_actions.into()), assets),
            design::panel("Reconciled statements", None, statements),
        ]
        .spacing(16)
        .into()
    }
    fn planning<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let p = self.palette();
        let date = today();
        let options = limit_choices(
            with_empty(
                named_choices(&ledger.scenarios, |s| (&s.id, &s.name)),
                "Baseline",
            ),
            34,
        );
        let selected = options.iter().find(|s| s.value == self.scenario).cloned();
        let scenario = ledger.scenarios.iter().find(|s| s.id == self.scenario);
        let points = forecast(ledger, date, scenario);
        let mut outlook = column![
            design::action_text("Forecast scenario").color(p.muted),
            row![
                pick_list(options, selected, |choice| Message::Scenario(choice.value))
                    .style(design::select)
                    .padding([9, 11])
                    .width(320),
                design::glyph_button("plus", "Add scenario", false)
                    .on_press(Message::New("Scenario"))
            ]
            .spacing(10)
            .align_y(Alignment::Center)
        ]
        .spacing(8);
        if let Some(low) = points.iter().min_by_key(|point| point.scenario) {
            outlook = outlook.push(
                row![
                    text("Lowest projected cash balance")
                        .color(p.muted)
                        .width(Length::Fill),
                    text(self.money(low.scenario)).font(design::SEMIBOLD),
                    text(low.date.format("%b %-d").to_string()).color(p.muted),
                ]
                .spacing(8),
            );
        }
        if let (Some(first), Some(last)) = (points.first(), points.last()) {
            let heading = |title: String, color| {
                container(
                    row![
                        container(Space::new(10, 10)).style(move |_| design::box_style(
                            color,
                            Color::TRANSPARENT,
                            3.
                        )),
                        design::action_text(title),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .align_right(Length::Fill)
            };
            let mut header = row![
                design::action_text("Date")
                    .color(p.muted)
                    .width(Length::Fill),
                heading("Baseline".into(), chart::BASELINE)
            ]
            .spacing(12);
            if let Some(scenario) = scenario {
                header = header.push(heading(design::truncate(&scenario.name, 22), p.accent));
            }
            let mut values = column![header].spacing(5);
            for point in [first, last] {
                let mut values_row = row![
                    text(point.date.to_string()).width(Length::Fill),
                    container(text(self.money(point.baseline)).font(design::SEMIBOLD))
                        .align_right(Length::Fill)
                ]
                .spacing(8);
                if scenario.is_some() {
                    values_row = values_row.push(
                        container(text(self.money(point.scenario)).font(design::SEMIBOLD))
                            .align_right(Length::Fill),
                    );
                }
                values = values.push(design::divider(p.border)).push(values_row);
            }
            if !ledger.settings.hide {
                outlook = outlook.push(Element::new(chart::Forecast {
                    points,
                    accent: p.accent,
                    show_scenario: scenario.is_some(),
                }));
            }
            outlook = outlook.push(values);
        }
        let item_row = |label: String, amount: String, actions: Element<'a, Message>| {
            row![
                text(label).width(Length::Fill),
                text(amount).font(design::SEMIBOLD),
                actions
            ]
            .spacing(10)
            .align_y(Alignment::Center)
        };
        let mut assets = column![].spacing(8);
        if ledger.assets.is_empty() {
            assets = assets.push(text("No assets recorded.").color(p.muted));
        }
        for asset in &ledger.assets {
            let last = asset
                .valuations
                .iter()
                .filter(|value| value.date <= date)
                .max_by_key(|value| value.date)
                .map_or(0, |value| value.amount);
            assets = assets.push(item_row(
                asset.name.clone(),
                self.money(last),
                design::link("Revalue", Message::New("Valuation")),
            ));
        }
        let mut debt = column![].spacing(8);
        if ledger.debt_plans.is_empty() {
            debt = debt.push(text("No debt payment plans.").color(p.muted));
        }
        for plan in &ledger.debt_plans {
            debt = debt.push(item_row(
                plan.name.clone(),
                self.money(plan.amount),
                design::link("Remove", Message::Delete("debtPlans", plan.id.clone())),
            ));
        }
        let mut statements = column![].spacing(8);
        if ledger.reconciliations.is_empty() {
            statements = statements.push(text("No reconciled statements.").color(p.muted));
        }
        for statement in &ledger.reconciliations {
            statements = statements.push(item_row(
                format!(
                    "{} · {}",
                    label_for(ledger, &statement.account),
                    statement.date
                ),
                self.money(statement.balance),
                design::link(
                    "Reopen",
                    Message::Delete("reconciliations", statement.id.clone()),
                ),
            ));
        }
        let mut closes = column![].spacing(8);
        if ledger.month_closes.is_empty() {
            closes = closes.push(text("No month-close snapshots.").color(p.muted));
        }
        for close in &ledger.month_closes {
            closes = closes.push(item_row(
                close.period.clone(),
                self.money(close.income - close.expense),
                row![
                    design::link("Excel", Message::WriteMonth(close.id.clone(), "xlsx")),
                    design::link("PDF", Message::WriteMonth(close.id.clone(), "pdf"))
                ]
                .spacing(6)
                .into(),
            ));
        }
        column![
            design::title("Planning workspace"),
            design::panel("90-day cash forecast", None, outlook),
            self.scenario_comparison(ledger),
            row![
                design::panel(
                    "Assets",
                    Some(design::link("Add asset", Message::New("Asset"))),
                    assets
                ),
                design::panel(
                    "Debt plans",
                    Some(design::link("Add plan", Message::New("Debt plan"))),
                    debt
                )
            ]
            .spacing(16),
            row![
                design::panel(
                    "Statements",
                    Some(design::link("Reconcile", Message::New("Reconcile"))),
                    statements
                ),
                design::panel(
                    "Month close",
                    Some(design::link("Close month", Message::New("Month close"))),
                    closes
                )
            ]
            .spacing(16),
        ]
        .spacing(17)
        .into()
    }
    fn plan<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let palette = self.palette();
        let item = |name: String, detail: String, value: String, edit, remove| {
            row![
                column![
                    text(name).font(design::SEMIBOLD),
                    text(detail).size(14).color(palette.muted),
                ]
                .spacing(3)
                .width(Length::Fill),
                text(value).font(design::SEMIBOLD),
                design::text_action("edit", "Edit").on_press(edit),
                design::text_action("trash", "Remove").on_press(remove),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        };
        let mut schedules = column![].spacing(9);
        if ledger.bills.is_empty() {
            schedules =
                schedules.push(text("No scheduled bills or income yet.").color(palette.muted));
        }
        for (index, bill) in ledger.bills.iter().enumerate() {
            if index > 0 {
                schedules = schedules.push(design::divider(palette.border));
            }
            let kind = match bill.kind.as_str() {
                "paycheck" => "Income",
                "subscription" => "Subscription",
                _ => "Bill",
            };
            schedules = schedules.push(item(
                bill.name.clone(),
                format!("{kind} · {}", bill.interval),
                self.money(bill.amount),
                Message::EditRecord("Schedule", bill.id.clone()),
                Message::Delete("bills", bill.id.clone()),
            ));
        }

        let mut budgets = column![].spacing(9);
        if ledger.budgets.is_empty() {
            budgets = budgets
                .push(text("Add a spending limit for the current period.").color(palette.muted));
        }
        for (index, budget) in ledger.budgets.iter().enumerate() {
            let name = if budget.category.is_empty() {
                "Overall spending".to_owned()
            } else {
                label_for(ledger, &budget.category)
            };
            let filter = Filter {
                from: Some(cycle_start(today(), ledger.settings.start_day)),
                through: Some(today()),
                category: budget.category.clone(),
                ..Filter::default()
            };
            let spent = summarize(ledger, &filter).expense;
            let remaining = if spent > budget.amount {
                format!("{} over budget", self.money(spent - budget.amount))
            } else {
                format!("{} left", self.money(budget.amount - spent))
            };
            if index > 0 {
                budgets = budgets.push(design::divider(palette.border));
            }
            budgets = budgets.push(item(
                name,
                format!(
                    "{} of {} spent",
                    self.money(spent),
                    self.money(budget.amount)
                ),
                remaining,
                Message::EditRecord("Budget", budget.id.clone()),
                Message::Delete("budgets", budget.id.clone()),
            ));
        }

        let mut goals = column![].spacing(9);
        if ledger.goals.is_empty() {
            goals =
                goals.push(text("Add a goal and track your contributions.").color(palette.muted));
        }
        for (index, goal) in ledger.goals.iter().enumerate() {
            if index > 0 {
                goals = goals.push(design::divider(palette.border));
            }
            let saved = goal
                .contributions
                .iter()
                .map(|contribution| contribution.amount)
                .sum();
            goals = goals.push(item(
                goal.name.clone(),
                format!("Target {}", self.money(goal.target)),
                format!("{} saved", self.money(saved)),
                Message::EditRecord("Savings goal", goal.id.clone()),
                Message::Delete("goals", goal.id.clone()),
            ));
        }

        let mut projects = column![].spacing(9);
        if ledger.projects.is_empty() {
            projects =
                projects.push(text("Add a project to group related entries.").color(palette.muted));
        }
        for (index, project) in ledger.projects.iter().enumerate() {
            if index > 0 {
                projects = projects.push(design::divider(palette.border));
            }
            let spending = summarize(
                ledger,
                &Filter {
                    project: project.id.clone(),
                    ..Filter::default()
                },
            )
            .expense;
            projects = projects.push(item(
                project.name.clone(),
                String::from("Project spending"),
                self.money(spending),
                Message::EditRecord("Project", project.id.clone()),
                Message::Delete("projects", project.id.clone()),
            ));
        }

        column![
            design::title("Plan"),
            design::panel(
                "Scheduled bills and income",
                Some(
                    row![
                        design::glyph_button("check", "Confirm due item", false).on_press_maybe(
                            (!ledger.bills.is_empty()).then_some(Message::New("Confirm schedule"))
                        ),
                        design::primary_glyph("plus", "New schedule")
                            .on_press(Message::New("Schedule")),
                    ]
                    .spacing(8)
                    .into()
                ),
                schedules,
            ),
            design::panel(
                "Budgets",
                Some(
                    design::glyph_button("plus", "Add budget", false)
                        .on_press(Message::New("Budget"))
                        .into()
                ),
                budgets,
            ),
            design::panel(
                "Savings goals",
                Some(
                    row![
                        design::glyph_button("plus", "Add contribution", false).on_press_maybe(
                            (!ledger.goals.is_empty()).then_some(Message::New("Contribution"))
                        ),
                        design::glyph_button("target", "Add goal", false)
                            .on_press(Message::New("Savings goal")),
                    ]
                    .spacing(8)
                    .into()
                ),
                goals,
            ),
            design::panel(
                "Projects",
                Some(
                    design::glyph_button("plus", "Add project", false)
                        .on_press(Message::New("Project"))
                        .into()
                ),
                projects,
            ),
        ]
        .spacing(16)
        .into()
    }
    fn filters<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let palette = self.palette();
        let options = |mut items: Vec<Choice>, label: &str| {
            items.insert(
                0,
                Choice {
                    value: String::new(),
                    label: label.into(),
                    max_chars: None,
                },
            );
            items
        };
        let entry_types = [
            ("", "All types"),
            ("income", "Income"),
            ("expense", "Expense"),
            ("spending", "Spending"),
            ("cashflow", "Cash flow"),
            ("transfer", "Transfer"),
            ("refund", "Refund"),
        ]
        .into_iter()
        .map(|(value, label)| Choice {
            value: value.into(),
            label: label.into(),
            max_chars: None,
        })
        .collect();
        let by_record = row![
            filter_choice(
                "Account",
                "account",
                options(account_choices(ledger), "All accounts"),
                &self.filter.account
            ),
            filter_choice(
                "Category",
                "category",
                options(
                    named_choices(&ledger.categories, |c| (&c.id, &c.name)),
                    "All categories"
                ),
                &self.filter.category
            ),
            filter_choice(
                "Project",
                "project",
                options(
                    named_choices(&ledger.projects, |p| (&p.id, &p.name)),
                    "All projects"
                ),
                &self.filter.project
            )
        ]
        .spacing(10);
        let date = |index: usize, field, label| {
            column![
                text(label).size(15).color(palette.muted),
                text_input("YYYY-MM-DD", &self.dates[index])
                    .on_input(move |value| Message::Filter(field, value))
                    .padding([9, 11])
                    .style(design::field),
            ]
            .spacing(4)
            .width(Length::Fill)
        };
        let mut filters = column![
            by_record,
            row![
                filter_choice("Entry type", "kind", entry_types, &self.filter.kind),
                date(0, "from", "Start date"),
                date(1, "through", "End date")
            ]
            .spacing(10)
        ]
        .spacing(8);
        if self
            .dates
            .iter()
            .any(|date| date.len() >= 10 && date.parse::<NaiveDate>().is_err())
        {
            filters = filters.push(
                text("Enter dates as YYYY-MM-DD.")
                    .size(14)
                    .color(palette.danger),
            );
        } else if matches!((self.filter.from, self.filter.through), (Some(from), Some(through)) if from > through)
        {
            filters = filters.push(
                text("The end date must be on or after the start date.")
                    .size(14)
                    .color(palette.danger),
            );
        }
        filters.into()
    }
    fn reports<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let palette = self.palette();
        let selected_saved = ledger
            .reports
            .iter()
            .find(|report| report.id == self.report);
        let tabs = reporting::BUILT_INS
            .iter()
            .fold(row![].spacing(8), |tabs, title| {
                let caption = if *title == "Budget vs Actual" {
                    "Budget vs. actual"
                } else {
                    *title
                };
                tabs.push(
                    design::glyph_button("reports", caption, self.report == *title)
                        .on_press(Message::BuiltIn((*title).into())),
                )
            });
        let mut content = column![
            row![
                design::title("Reports").width(Length::Fill),
                design::glyph_button("plus", "New measure", false)
                    .on_press(Message::New("Calculated measure")),
                design::primary_glyph(
                    "plus",
                    if selected_saved.is_some() {
                        "Add tile"
                    } else {
                        "New report"
                    }
                )
                .on_press(Message::New("Report"))
            ]
            .align_y(Alignment::Center)
            .spacing(8),
            tabs.wrap()
        ]
        .spacing(12);
        if !ledger.reports.is_empty() {
            let report_list = ledger
                .reports
                .iter()
                .fold(row![].spacing(8), |list, report| {
                    list.push(
                        design::glyph_button("bookmark", &report.name, self.report == report.id)
                            .on_press(Message::SelectReport(report.id.clone())),
                    )
                });
            content = content.push(
                column![
                    text("Saved reports")
                        .font(design::SEMIBOLD)
                        .size(14)
                        .color(palette.muted),
                    report_list.wrap()
                ]
                .spacing(6),
            );
        }
        content = content.push(self.report_state.view(ledger)).push(
            row![
                design::text_action("bookmark", "Save view").on_press(Message::New("Save view")),
                design::text_action("download", "Export filtered CSV")
                    .on_press(Message::Write("CSV")),
                design::text_action("link", "Copy link").on_press(Message::CopyReportLink),
                design::text_action("link", "Open link").on_press(Message::New("Open link"))
            ]
            .spacing(8)
            .wrap(),
        );
        let tile =
            |report_tile: &Tile, chart: &str, editing: bool, multi_tile: bool| -> Element<'a, Message> {
            let title = report_tile.title.as_str();
            let measure = report_tile.measure.as_str();
            let group = report_tile.group.as_str();
            let column = report_tile.column.as_str();
            let tile_id = report_tile.id.as_str();
            let percentage = measure_is_percentage(ledger, measure);
            let format_value = |value| self.report_value(value, percentage);
            let mut header = row![design::section(title.to_owned()).width(Length::Fill)]
                .align_y(Alignment::Center)
                .spacing(12);
            if measure == "spending" && self.report == "Spending" {
                header = header.push(
                    container(
                        row![
                            design::segment(
                                "Donut",
                                chart == "donut",
                                Message::SpendingMode("donut")
                            ),
                            design::segment("Bars", chart == "bar", Message::SpendingMode("bar")),
                            design::segment(
                                "Table",
                                chart == "table",
                                Message::SpendingMode("table")
                            )
                        ]
                        .spacing(2),
                    )
                    .width(227)
                    .padding(3)
                    .style(|theme| {
                        let colors = design::palette(theme);
                        design::box_style(colors.bg, colors.border, 9.)
                    }),
                );
            }
            let mut widget = iced::widget::column![header].spacing(9);
            if editing {
                widget = widget.push(
                    row![
                        design::text_action("edit", "Edit tile")
                            .on_press(Message::EditTile(report_tile.id.clone())),
                        design::text_action("up", "Move up")
                            .on_press(Message::MoveTile(report_tile.id.clone(), -1)),
                        design::text_action("down", "Move down")
                            .on_press(Message::MoveTile(report_tile.id.clone(), 1)),
                        design::text_action("trash", "Remove tile")
                            .on_press(Message::RemoveTile(report_tile.id.clone()))
                    ]
                    .spacing(5)
                    .wrap(),
                );
            }
            if let Some(definition) = measure
                .strip_prefix("custom:")
                .and_then(|id| ledger.measures.iter().find(|m| m.id == id))
            {
                widget = widget.push(
                    text(format!(
                        "{} · {} {}",
                        definition.operation, definition.left, definition.right
                    ))
                    .size(14)
                    .color(palette.muted),
                );
            }
            let scope = match measure {
                "balance" | "debt" | "net worth" => "Uses date and account filters",
                "budget" | "budget actual" | "budget variance" => "Uses date and category filters",
                _ => "",
            };
            if !scope.is_empty() {
                widget = widget.push(text(scope).size(14).color(palette.muted));
            }
            let mut filter = self.report_state.filter.clone();
            if self.report_state.source.as_deref() == Some(tile_id) {
                filter.point = None;
            }
            let chart_source = (multi_tile
                && scope.is_empty()
                && (group != "none" || !matches!(column, "" | "none")))
            .then(|| (tile_id.to_owned(), group.to_owned(), column.to_owned()));
            let cell_label = |cell: &Cell| {
                let primary = reporting::dimension_value(ledger, group, &cell.row);
                if matches!(column, "" | "none") {
                    primary
                } else {
                    format!(
                        "{primary} · {}",
                        reporting::dimension_value(ledger, column, &cell.column)
                    )
                }
            };
            let controls = |cell: &Cell| {
                let mut actions = row![].spacing(4);
                if let Some((source, group, column_group)) = &chart_source {
                    let point = ReportPoint {
                        group: group.clone(),
                        row: cell.row.clone(),
                        column_group: column_group.clone(),
                        column: cell.column.clone(),
                    };
                    let selected = self.report_state.filter.point.as_ref() == Some(&point);
                    actions = actions.push(
                        design::text_action(
                            "filter",
                            if selected { "Clear filter" } else { "Filter" },
                        )
                        .on_press(Message::SelectReportPoint(source.clone(), point)),
                    );
                }
                if !cell.ids.is_empty() {
                    actions =
                        actions.push(design::text_action("activity", "View entries").on_press(
                            Message::ReportDrill(
                                tile_id.to_owned(),
                                cell.clone(),
                                format!("{title} · {}", cell_label(cell)),
                            ),
                        ));
                }
                actions
            };
            let swatch = |series| {
                container(Space::new(10, 10))
                    .style(move |_| design::box_style(series, Color::TRANSPARENT, 3.))
            };
            match report(ledger, &filter, measure, group, column, today()) {
                Ok(cells) => {
                    if cells.is_empty() {
                        widget = widget.push(
                            text("No records match these filters.")
                                .size(16)
                                .color(palette.muted),
                        );
                    }
                    let has_columns = !matches!(column, "" | "none");
                    let row_heading = reporting::dimension(group);
                    let col_heading = reporting::dimension(column);
                    let row_label = |key: &str| reporting::dimension_value(ledger, group, key);
                    let col_label = |key: &str| reporting::dimension_value(ledger, column, key);
                    let amount_heading = if percentage {
                        "Percentage".into()
                    } else {
                        format!("Amount ({})", ledger.settings.currency)
                    };
                    let max = cells
                        .iter()
                        .map(|cell| cell.amount.unsigned_abs())
                        .max()
                        .unwrap_or(0);
                    if chart == "metric"
                        && !cells.is_empty()
                        && (!percentage || (group == "none" && !has_columns))
                    {
                        widget = widget.push(
                            text(format_value(cells.iter().map(|c| c.amount).sum()))
                                .font(design::BOLD)
                                .size(28),
                        );
                        if group == "none" && !has_columns {
                            return container(widget)
                                .padding(18)
                                .width(Length::Fill)
                                .style(design::panel_surface)
                                .into();
                        }
                    }
                    let plot = match chart {
                        "donut" | "stacked bar" if percentage => "bar",
                        "donut" if cells.iter().any(|cell| cell.amount < 0) => "bar",
                        "stacked bar" if !has_columns => "bar",
                        kind => kind,
                    };
                    let colors = chart::series_colors(&cells, plot);
                    if !ledger.settings.hide
                        && matches!(plot, "line" | "bar" | "donut" | "stacked bar")
                        && max > 0
                    {
                        let canvas = Element::new(chart::Chart {
                            tile_id: tile_id.to_owned(),
                            kind: plot.into(),
                            cells: cells.clone(),
                            source: chart_source.clone(),
                            selected: self.report_state.filter.point.clone(),
                            title: title.to_owned(),
                            colors: colors.clone(),
                            labels: cells.iter().map(cell_label).collect(),
                            values: cells.iter().map(|cell| format_value(cell.amount)).collect(),
                        });
                        if plot == "donut" {
                            widget = widget.push(
                                column![
                                    row![
                                        text("Total").size(14).color(palette.muted),
                                        text(format_value(
                                            cells.iter().map(|cell| cell.amount).sum()
                                        ))
                                        .size(18)
                                        .font(design::SEMIBOLD)
                                    ]
                                    .spacing(8)
                                    .align_y(Alignment::Center),
                                    canvas,
                                ]
                                .spacing(6),
                            );
                        } else {
                            let extent = if plot == "stacked bar" {
                                chart::stack_extent(&cells)
                            } else {
                                max
                            };
                            let extent = i64::try_from(extent).unwrap_or(i64::MAX);
                            let tick = |value| {
                                text(format_value(value))
                                    .size(13)
                                    .color(palette.muted)
                                    .wrapping(text::Wrapping::None)
                                    .align_x(Alignment::End)
                            };
                            let positive_bars =
                                matches!(plot, "bar" | "stacked bar") && chart::positive_only(&cells);
                            let axis = container(
                                if positive_bars {
                                    column![
                                        tick(extent),
                                        Space::with_height(Length::Fill),
                                        tick(extent / 2),
                                        Space::with_height(Length::Fill),
                                        tick(0)
                                    ]
                                } else {
                                    column![
                                        tick(extent),
                                        Space::with_height(Length::Fill),
                                        tick(0),
                                        Space::with_height(Length::Fill),
                                        tick(-extent)
                                    ]
                                }
                                .align_x(Alignment::End),
                            )
                            .height(170)
                            .padding([4, 0]);
                            widget = widget.push(row![axis, canvas].spacing(8));
                        }
                    }
                    if (chart == "pivot" || plot == "stacked bar")
                        && has_columns
                        && !cells.is_empty()
                    {
                        let columns: BTreeSet<_> = cells.iter().map(|c| c.column.clone()).collect();
                        let names: BTreeSet<_> = cells.iter().map(|c| c.row.clone()).collect();
                        widget = widget.push(
                            text(format!(
                                "{} by {} and {}",
                                amount_heading,
                                row_heading.to_lowercase(),
                                col_heading.to_lowercase()
                            ))
                            .size(14)
                            .color(palette.muted),
                        );
                        const ROW_LABEL_WIDTH: f32 = 151.;
                        const COLUMN_WIDTH: f32 = 212.;
                        const TOTAL_WIDTH: f32 = 164.;
                        const CELL_GAP: f32 = 12.;

                        let heading = |label: String| {
                            text(label)
                                .font(design::SEMIBOLD)
                                .size(14)
                                .color(palette.muted)
                        };
                        let amount = |value: String, width: f32| {
                            text(value)
                                .width(width)
                                .wrapping(text::Wrapping::None)
                                .align_x(Alignment::End)
                        };
                        let mut header = row![heading(row_heading.into()).width(ROW_LABEL_WIDTH)]
                            .spacing(CELL_GAP)
                            .align_y(Alignment::Center);
                        for col in &columns {
                            let col_title = design::truncate(&col_label(col), 22);
                            let mut label = row![].spacing(5).align_y(Alignment::Center);
                            if plot == "stacked bar" && !ledger.settings.hide {
                                if let Some(index) = cells
                                    .iter()
                                    .position(|cell| &cell.column == col && cell.amount != 0)
                                {
                                    label = label.push(swatch(colors[index]));
                                }
                            }
                            header = header.push(
                                label
                                    .push(
                                        heading(col_title)
                                            .width(Length::Fill)
                                            .align_x(Alignment::End),
                                    )
                                    .width(COLUMN_WIDTH),
                            );
                        }
                        let table_width = ROW_LABEL_WIDTH
                            + (columns.len() as f32 * (COLUMN_WIDTH + CELL_GAP))
                            + CELL_GAP
                            + TOTAL_WIDTH;
                        let mut matrix = column![
                            header.push(
                                heading("Total".into())
                                    .width(TOTAL_WIDTH)
                                    .align_x(Alignment::End)
                            ),
                            design::divider(palette.border)
                        ]
                        .spacing(8)
                        .width(table_width);
                        for name in names {
                            let mut pivot = row![text(row_label(&name)).width(ROW_LABEL_WIDTH)]
                                .spacing(CELL_GAP);
                            let mut total = 0;
                            for col in &columns {
                                if let Some(cell) =
                                    cells.iter().find(|c| c.row == name && c.column == *col)
                                {
                                    total += cell.amount;
                                    let mut entry =
                                        column![amount(format_value(cell.amount), COLUMN_WIDTH)]
                                            .width(COLUMN_WIDTH)
                                            .spacing(3);
                                    if chart_source.is_some() || !cell.ids.is_empty() {
                                        entry = entry.push(
                                            container(controls(cell).wrap())
                                                .width(COLUMN_WIDTH)
                                                .align_x(Alignment::End),
                                        );
                                    }
                                    pivot = pivot.push(entry);
                                } else {
                                    pivot = pivot.push(
                                        amount("—".into(), COLUMN_WIDTH).color(palette.muted),
                                    );
                                }
                            }
                            matrix = matrix.push(
                                pivot.push(
                                    amount(
                                        if percentage {
                                            "—".into()
                                        } else {
                                            format_value(total)
                                        },
                                        TOTAL_WIDTH,
                                    )
                                    .font(design::SEMIBOLD),
                                ),
                            );
                        }
                        if !percentage {
                            let mut footer =
                                row![text("Total").font(design::SEMIBOLD).width(ROW_LABEL_WIDTH)]
                                    .spacing(CELL_GAP);
                            for col in &columns {
                                footer = footer.push(
                                    amount(
                                        format_value(
                                            cells
                                                .iter()
                                                .filter(|cell| cell.column == *col)
                                                .map(|cell| cell.amount)
                                                .sum(),
                                        ),
                                        COLUMN_WIDTH,
                                    )
                                    .font(design::SEMIBOLD),
                                );
                            }
                            matrix = matrix.push(design::divider(palette.border)).push(
                                footer.push(
                                    amount(
                                        format_value(cells.iter().map(|cell| cell.amount).sum()),
                                        TOTAL_WIDTH,
                                    )
                                    .font(design::SEMIBOLD),
                                ),
                            );
                        }
                        widget = widget.push(
                            scrollable(
                                container(matrix).padding(iced::Padding::ZERO.bottom(14)),
                            )
                            .direction(scrollable::Direction::Horizontal(
                                scrollable::Scrollbar::new(),
                            ))
                            .width(Length::Fill),
                        );
                        return container(widget)
                            .padding(18)
                            .width(Length::Fill)
                            .style(design::panel_surface)
                            .into();
                    }
                    if !cells.is_empty() {
                        let dimension_header = if has_columns {
                            format!("{row_heading} / {col_heading}")
                        } else {
                            row_heading.into()
                        };
                        widget = widget.push(
                            row![
                                text(dimension_header)
                                    .size(14)
                                    .font(design::SEMIBOLD)
                                    .color(palette.muted)
                                    .width(Length::Fill),
                                text(amount_heading)
                                    .size(14)
                                    .font(design::SEMIBOLD)
                                    .color(palette.muted)
                            ]
                            .spacing(8),
                        );
                    }
                    for (index, cell) in cells.iter().enumerate() {
                        let mut label =
                            column![text(row_label(&cell.row)).font(design::SEMIBOLD)].spacing(2);
                        if has_columns {
                            label = label
                                .push(text(col_label(&cell.column)).size(14).color(palette.muted));
                        }
                        let mut name = row![].spacing(8).align_y(Alignment::Center);
                        if matches!(plot, "donut" | "bar")
                            && !ledger.settings.hide
                            && cell.amount != 0
                        {
                            name = name.push(swatch(colors[index]));
                        }
                        let name = name.push(label).width(Length::Fill);
                        let amount = text(format_value(cell.amount))
                            .font(design::SEMIBOLD)
                            .wrapping(text::Wrapping::None);
                        let mut line = column![design::divider(palette.border)].spacing(5);
                        if report_tile.width == 2 {
                            line = line.push(
                                row![
                                    name,
                                    controls(cell),
                                    container(amount).align_right(160),
                                ]
                                .spacing(12)
                                .align_y(Alignment::Center),
                            );
                        } else {
                            line =
                                line.push(row![name, amount].spacing(8).align_y(Alignment::Center));
                            if chart_source.is_some() || !cell.ids.is_empty() {
                                line = line.push(controls(cell).wrap());
                            }
                        }
                        widget = widget.push(line);
                    }
                }
                Err(error) => widget = widget.push(text(error)),
            }
            container(widget)
                .padding(18)
                .width(Length::Fill)
                .style(design::panel_surface)
                .into()
        };
        if let Some(saved) = selected_saved {
            if saved.tiles.is_empty() {
                content = content.push(design::panel(
                    &saved.name,
                    None,
                    text("This report has no tiles yet. Choose Add tile to add a chart or table.")
                        .size(16)
                        .color(palette.muted),
                ));
            }
            let multi_tile = saved.tiles.len() > 1;
            let mut half = None;
            for t in &saved.tiles {
                let card = tile(t, &t.chart, true, multi_tile);
                if t.width == 2 {
                    if let Some(first) = half.take() {
                        content = content.push(first);
                    }
                    content = content.push(card);
                } else if let Some(first) = half.take() {
                    content = content.push(row![first, card].spacing(12));
                } else {
                    half = Some(card);
                }
            }
            if let Some(card) = half {
                content = content.push(card);
            }
        } else {
            let tiles = reporting::built_in(&self.report);
            let multi_tile = tiles.len() > 1;
            let mut half = None;
            for t in &tiles {
                let chart = if self.report == "Spending" {
                    self.spending_mode
                } else {
                    t.chart.as_str()
                };
                let card = tile(t, chart, false, multi_tile);
                if t.width == 2 {
                    content = content.push(card);
                } else if let Some(first) = half.take() {
                    content = content.push(row![first, card].spacing(12));
                } else {
                    half = Some(card);
                }
            }
            if let Some(card) = half {
                content = content.push(card);
            }
        }
        content.into()
    }
    fn form_view<'a>(
        &'a self,
        ledger: &'a Ledger,
        form: &'a Form,
    ) -> (Element<'a, Message>, Element<'a, Message>, Option<Element<'a, Message>>) {
        let p = self.palette();
        if form.kind == "Find an entry" {
            let (header, body) = self.find_entries(ledger, form);
            return (header, body, None);
        }
        let editing = ledger.transactions.iter().any(|t| t.id == form.id);
        let mut content = iced::widget::column![].spacing(13).max_width(700);
        let header: Element<'a, Message> = if !matches!(form.kind, "Entry" | "View entry") {
            let title = match form.kind {
                "Account" if !ledger.accounts.iter().any(|a| a.id == form.id) => "Add account",
                "Account" => "Edit account",
                "Asset" => "Add asset",
                "Valuation" => "Record asset value",
                "Scenario" => "Add forecast scenario",
                "Savings goal seek" => "Savings goal calculator",
                "Encrypted backup" => "Create encrypted backup",
                "Report" => "Report builder",
                "Choose worksheet" => "Choose an Excel worksheet",
                _ => form.kind,
            };
            column![
                row![
                    design::section(title).size(28).width(Length::Fill),
                    design::glyph_button("close", "Close", false).on_press(Message::Cancel),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                design::divider(p.border),
            ]
            .spacing(12)
            .into()
        } else {
            Space::with_height(0).into()
        };
        let input = |field, caption| field_ui(form, field, caption);
        let picker = |field, caption, options| select_ui(form, field, caption, options);
        let accounts = || account_choices(ledger);
        let categories = || {
            let query = form.get("search category").trim().to_lowercase();
            named_choices(
                &ledger
                    .categories
                    .iter()
                    .filter(|c| {
                        !c.archived
                            || c.id == form.get("category")
                            || form.parts.iter().any(|p| p.0 == c.id)
                    })
                    .collect::<Vec<_>>(),
                |c| (&c.id, &c.name),
            )
            .into_iter()
            .filter(|c| {
                c.value == form.get("category")
                    || form.parts.iter().any(|part| part.0 == c.value)
                    || c.label.to_lowercase().contains(&query)
            })
            .collect()
        };
        let value = || input("amount", "Amount");
        let date = || input("date", "Date (YYYY-MM-DD)");
        let name = || input("name", "Name");
        let note = || input("note", "Note");
        let category = || picker("category", "Category", categories());
        let account = || picker("account", "Account", accounts());
        let interval = || {
            picker(
                "interval",
                "Repeats",
                choices(&["weekly", "biweekly", "monthly", "quarterly", "yearly"]),
            )
        };
        content = match form.kind {
            "View entry" => {
                let entry = ledger
                    .transactions
                    .iter()
                    .find(|entry| entry.id == form.id)
                    .unwrap();
                content = content
                    .push(text(&entry.name).font(design::SEMIBOLD).size(22))
                    .push(text(format!(
                        "{} · {}",
                        entry.date,
                        self.money(activity_amount(entry))
                    )))
                    .push(text(form.get("locked reason")).size(15))
                    .push(text(format!(
                        "Account · {}",
                        label_for(ledger, &entry.account)
                    )));
                for part in entry.parts.as_deref().unwrap_or_default() {
                    content = content.push(text(format!(
                        "{} · {}",
                        label_for(ledger, &part.category),
                        self.money(part.amount)
                    )));
                }
                if let Some(category) = entry.category.as_ref().filter(|_| entry.parts.is_none()) {
                    content =
                        content.push(text(format!("Category · {}", label_for(ledger, category))));
                }
                if !entry.note.is_empty() {
                    content = content.push(text(&entry.note));
                }
                return (header, content.into(), None);
            }
            "Entry" => {
                let selected = form.get("type");
                let segment = |kind: &'static str, label| {
                    design::segment(
                        label,
                        selected == kind,
                        Message::FormField("type", kind.into()),
                    )
                };
                let tabs = row![
                    segment("expense", "Expense"),
                    segment("income", "Income"),
                    segment("transfer", "Transfer"),
                    segment("refund", "Refund")
                ]
                .spacing(3);
                let amount = column![
                    text("Amount").size(15).color(p.muted),
                    text_input("0.00", form.get("amount"))
                        .id(text_input::Id::new("entry amount"))
                        .size(35)
                        .font(design::SEMIBOLD)
                        .on_input(|amount| Message::FormField("amount", amount))
                        .on_submit(Message::SaveOpenForm)
                        .padding([8, 11])
                        .style(design::field)
                ]
                .spacing(4)
                .width(Length::Fill);
                content = content.push(
                    container(tabs)
                        .padding(3)
                        .style(move |_| design::box_style(p.bg, p.border, 10.)),
                );
                if !ledger.favorites.is_empty() && !editing {
                    content = content.push(
                        pick_list(
                            limit_choices(
                                named_choices(&ledger.favorites, |f| (&f.id, &f.name)),
                                36,
                            ),
                            None::<Choice>,
                            |choice| Message::Favorite(choice.value),
                        )
                        .placeholder("Use a favorite")
                        .width(Length::Fill)
                        .padding([9, 11])
                        .style(design::select),
                    );
                }
                if selected == "refund" {
                    let originals = ledger
                        .transactions
                        .iter()
                        .filter(|entry| entry.kind == "expense")
                        .map(|entry| Choice {
                            value: entry.id.clone(),
                            label: format!("{} · {}", entry.name, entry.date),
                            max_chars: Some(36),
                        })
                        .collect();
                    content = content.push(picker("original", "Original purchase", originals));
                }
                let currency: Element<'a, Message> = if selected == "refund" {
                    let original_currency = ledger
                        .transactions
                        .iter()
                        .find(|entry| entry.id == form.get("original"))
                        .and_then(|entry| entry.foreign.as_ref())
                        .map_or(ledger.settings.currency.as_str(), |foreign| {
                            foreign.currency.as_str()
                        });
                    column![
                        text("Currency").size(15).color(p.muted),
                        container(text(original_currency).size(17).font(design::SEMIBOLD))
                            .padding([13, 11])
                            .width(Length::Fill)
                            .style(move |_| design::box_style(p.bg, p.border, 8.)),
                    ]
                    .spacing(4)
                    .into()
                } else {
                    picker("currency", "Currency", choices(&["EGP", "USD"]))
                };
                content = content.push(
                    row![amount, container(currency).width(132)]
                        .spacing(13)
                        .align_y(Alignment::Start),
                );
                if form.get("currency") != ledger.settings.currency && selected != "refund" {
                    content = content.push(
                        column![
                            text(format!(
                                "Exchange rate · {} per {}",
                                ledger.settings.currency,
                                form.get("currency")
                            ))
                            .size(15)
                            .color(p.muted),
                            text_input("Exchange rate", form.get("rate"))
                                .id(text_input::Id::new("form:rate"))
                                .on_input(|value| Message::FormField("rate", value))
                                .on_submit(Message::SaveOpenForm)
                                .padding([9, 11])
                                .style(design::field),
                        ]
                        .spacing(4),
                    );
                    if let (Ok(amount), Ok(rate)) = (
                        form.amount("amount"),
                        form.get("rate").replace(',', ".").parse(),
                    ) {
                        if let Ok(total) = convert(amount, rate) {
                            content = content.push(
                                text(format!("Ledger amount · {}", self.money(total)))
                                    .size(15)
                                    .color(p.muted),
                            );
                        }
                    }
                }
                content = if selected == "transfer" {
                    content
                        .push(
                            row![
                                picker(
                                    "account",
                                    "From account",
                                    limit_choices(accounts(), 18)
                                ),
                                picker(
                                    "to",
                                    "To account",
                                    limit_choices(
                                        accounts()
                                            .into_iter()
                                            .filter(|account| account.value != form.get("account"))
                                            .collect(),
                                        18
                                    )
                                )
                            ]
                            .spacing(12),
                        )
                        .push(row![input("name", "Description"), date()].spacing(12))
                } else {
                    content
                        .push(
                            row![
                                picker("account", "Account", limit_choices(accounts(), 18)),
                                date()
                            ]
                            .spacing(12),
                        )
                        .push(input("name", "Description"))
                };
                match selected {
                    "transfer" | "refund" => (),
                    _ => {
                        content = content.push(
                            row![
                                text_input("Search categories", form.get("search category"))
                                    .on_input(|query| Message::FormField("search category", query))
                                    .padding([9, 11])
                                    .style(design::field),
                                design::glyph_button("plus", "New category", false)
                                    .on_press(Message::NewEntryCategory)
                            ]
                            .spacing(10)
                            .align_y(Alignment::Center),
                        );
                        if form.parts.is_empty() || selected != "expense" {
                            content = content.push(category());
                        } else {
                            content = content.push(
                                text("Split amounts must add up to the entry amount.")
                                    .size(15)
                                    .color(p.muted),
                            );
                        }
                        if selected == "expense" {
                            for (i, (category, amount)) in form.parts.iter().enumerate() {
                                let options = limit_choices(categories(), 18);
                                let selected = options
                                    .iter()
                                    .find(|choice| choice.value == *category)
                                    .cloned();
                                content = content.push(
                                    row![
                                        pick_list(options, selected, move |c| {
                                            Message::SplitCategory(i, c.value)
                                        })
                                        .placeholder("Category")
                                        .padding([9, 11])
                                        .style(design::select)
                                        .width(Length::Fill),
                                        text_input("Amount", amount)
                                            .on_input(move |value| Message::SplitAmount(i, value))
                                            .on_submit(Message::SaveOpenForm)
                                            .padding([9, 11])
                                            .style(design::field)
                                            .width(124),
                                        design::text_action("trash", "Remove")
                                            .on_press(Message::RemoveSplit(i)),
                                    ]
                                    .spacing(8)
                                    .align_y(Alignment::Center),
                                );
                            }
                            content = content.push(
                                design::glyph_button(
                                    "merge",
                                    if form.parts.is_empty() {
                                        "Split expense"
                                    } else {
                                        "Add split"
                                    },
                                    false,
                                )
                                .on_press(Message::Split),
                            );
                        }
                    }
                }
                let details = match form.get("details") {
                    "true" => true,
                    "false" => false,
                    _ => editing || !form.get("note").is_empty() || !form.get("project").is_empty(),
                };
                content = content.push(
                    design::glyph_button(
                        "plan",
                        if details {
                            "Hide details"
                        } else {
                            "Show details"
                        },
                        details,
                    )
                    .on_press(Message::FormField("details", (!details).to_string())),
                );
                if details {
                    if matches!(selected, "expense" | "income") {
                        content = content.push(picker(
                            "project",
                            "Project",
                            with_empty(
                                named_choices(&ledger.projects, |p| (&p.id, &p.name)),
                                "None",
                            ),
                        ));
                    }
                    content = content.push(note());
                    if selected != "refund" {
                        content = content.push(
                            checkbox("Save as a favorite", form.get("favorite") == "true")
                                .on_toggle(|saved| {
                                    Message::FormField("favorite", saved.to_string())
                                }),
                        );
                    }
                }
                return (header, content.into(), None);
            }
            "Account" => content
                .push(name())
                .push(picker(
                    "type",
                    "Account type",
                    choices(&["cash", "checking", "savings", "card", "loan"]),
                ))
                .push(input("amount", "Opening balance or amount owed")),
            "Category" => {
                content = content.push(name());
                if ledger
                    .categories
                    .iter()
                    .any(|category| category.id == form.id)
                {
                    content.push(
                        checkbox("Archived", form.get("archived") == "true")
                            .on_toggle(|value| Message::FormField("archived", value.to_string())),
                    )
                } else {
                    content.push(picker(
                        "type",
                        "Category type",
                        choices(&["expense", "income"]),
                    ))
                }
            }
            "Schedule" => content
                .push(name())
                .push(
                    row![
                        picker(
                            "type",
                            "Type",
                            choices(&["bill", "subscription", "paycheck"])
                        ),
                        interval()
                    ]
                    .spacing(12),
                )
                .push(row![value(), date()].spacing(12))
                .push(row![account(), category()].spacing(12)),
            "Confirm schedule" => content
                .push(picker(
                    "bill",
                    "Schedule",
                    named_choices(&ledger.bills, |b| (&b.id, &b.name)),
                ))
                .push(date())
                .push(input("paid date", "Paid date (YYYY-MM-DD)"))
                .push(value()),
            "Budget" => content
                .push(picker(
                    "category",
                    "Budget category",
                    with_empty(category_choices(ledger), "Overall spending"),
                ))
                .push(value()),
            "Savings goal" => content.push(name()).push(value()).push(date()),
            "Contribution" => content
                .push(picker(
                    "goal",
                    "Savings goal",
                    named_choices(&ledger.goals, |g| (&g.id, &g.name)),
                ))
                .push(value())
                .push(date()),
            "Project" => content
                .push(name())
                .push(input("amount", "Budget"))
                .push(note()),
            "Asset" => content.push(name()).push(value()).push(date()),
            "Valuation" => content
                .push(picker(
                    "asset",
                    "Asset",
                    named_choices(&ledger.assets, |a| (&a.id, &a.name)),
                ))
                .push(value())
                .push(date()),
            "Debt plan" => content
                .push(name())
                .push(
                    row![
                        picker(
                            "account",
                            "Debt account",
                            named_choices(
                                &ledger
                                    .accounts
                                    .iter()
                                    .filter(|a| matches!(a.kind.as_str(), "card" | "loan"))
                                    .collect::<Vec<_>>(),
                                |a| (&a.id, &a.name)
                            )
                        ),
                        picker(
                            "from",
                            "Payment account",
                            named_choices(
                                &ledger
                                    .accounts
                                    .iter()
                                    .filter(|a| matches!(
                                        a.kind.as_str(),
                                        "cash" | "checking" | "savings"
                                    ))
                                    .collect::<Vec<_>>(),
                                |a| (&a.id, &a.name)
                            )
                        )
                    ]
                    .spacing(12),
                )
                .push(row![value(), date(), interval()].spacing(12)),
            "Scenario" => {
                content = content
                    .push(name())
                    .push(picker(
                        "scenario kind",
                        "Change",
                        choices(&[
                            "Purchase",
                            "Late paycheck",
                            "Extra debt payment",
                            "Extra income",
                        ]),
                    ))
                    .push(value())
                    .push(date());
                if form.get("scenario kind") == "Late paycheck" {
                    content = content.push(input("new date", "New payday (YYYY-MM-DD)"));
                }
                content
            }
            "Reconcile" => content
                .push(account())
                .push(date())
                .push(input("amount", "Statement closing balance"))
                .push(text("Enter a negative balance for debt owed.")),
            "Review note" => content.push(note()),
            "Month close" => {
                content = content.push(date()).push(note());
                for (field, label) in CLOSE_CHECKS {
                    content =
                        content.push(checkbox(label, form.get(field) == "true").on_toggle(
                            move |checked| Message::FormField(field, checked.to_string()),
                        ));
                }
                content
            }
            "Import rule" => content
                .push(input("name", "Description contains"))
                .push(category()),
            "Set password" | "Change password" | "Turn off App lock" => {
                let mut fields = content;
                if form.kind != "Set password" {
                    fields = fields.push(password_ui(form, "current password", "Current password"));
                }
                if form.kind != "Turn off App lock" {
                    fields = fields
                        .push(password_ui(form, "password", "Password"))
                        .push(password_ui(form, "confirmation", "Confirm password"))
                        .push(text("Use 8 to 256 characters.").size(14).color(p.muted));
                }
                fields
            }
            "Savings goal seek" => content
                .push(input("amount", "Target amount"))
                .push(input("saved", "Already saved"))
                .push(input("date", "First payment (YYYY-MM-DD)"))
                .push(input("new date", "Deadline (YYYY-MM-DD)"))
                .push(
                    text("Uses equal monthly payments with no interest.")
                        .size(14)
                        .color(p.muted),
                ),
            "Calculated measure" => content
                .push(name())
                .push(picker(
                    "operation",
                    "Calculation",
                    choices(CALCULATION_OPERATIONS),
                ))
                .push(picker("left", "First measure", choices(CALCULATION_INPUTS)))
                .push(if form.get("operation") == "trailing 3 months" {
                    Space::with_height(0).into()
                } else {
                    picker("right", "Second measure", choices(CALCULATION_INPUTS))
                }),
            "Report" | "Edit tile" => {
                content = content.push(input(
                    "name",
                    if form.kind == "Report" && form.get("report").is_empty() {
                        "Report name"
                    } else {
                        "Tile name"
                    },
                ));
                if form.kind == "Report" {
                    content = content.push(picker(
                        "report",
                        "Destination",
                        with_empty(
                            named_choices(&ledger.reports, |r| (&r.id, &r.name)),
                            "New report",
                        ),
                    ));
                }
                content
                    .push(
                        row![
                            picker("chart", "Chart or table", choices(CHARTS)),
                            picker("measure", "Measure", self.measure_choices(ledger))
                        ]
                        .spacing(12),
                    )
                    .push(
                        row![
                            picker("group", "Row grouping", choices(GROUPS)),
                            picker("column", "Column grouping", choices(GROUPS)),
                            picker(
                                "width",
                                "Tile width",
                                vec![
                                    Choice {
                                        value: "1".into(),
                                        label: "Half width".into(),
                                        max_chars: None,
                                    },
                                    Choice {
                                        value: "2".into(),
                                        label: "Full width".into(),
                                        max_chars: None,
                                    },
                                ]
                            )
                        ]
                        .spacing(12),
                    )
            }
            "Save view" => content.push(name()),
            "Open link" => content
                .push(text("Open a report or entry link copied from this installation.").size(15))
                .push(input("link", "Local link")),
            "Encrypted backup" => content
                .push(
                    text("Keep this password to restore the backup.")
                        .size(15)
                        .color(p.muted),
                )
                .push(password_ui(form, "password", "Backup password"))
                .push(password_ui(form, "confirm", "Confirm backup password")),
            "Restore backup" | "Merge backup" => content.push(password_ui(
                form,
                "password",
                "Backup password, if encrypted",
            )),
            "Confirm restore" => {
                let count = if let Some(Pending::Merge(incoming, _)) = &self.pending {
                    incoming.transactions.len()
                } else {
                    0
                };
                content.push(text(format!(
                    "Replace this ledger with the backup containing {count} transactions?"
                )))
            }
            "Confirm merge" => {
                if let Some(Pending::Merge(incoming, choices)) = &self.pending {
                    if let Ok(preview) = preview_merge(ledger, incoming) {
                        content = content.push(text(format!(
                            "{} additions · {} conflicts",
                            preview.additions,
                            preview.conflicts.len()
                        )));
                        for (i, conflict) in preview.conflicts.iter().enumerate() {
                            content = content
                                .push(text(format!("{} · {}", conflict.section, conflict.id)))
                                .push(
                                    row![
                                        design::glyph_button(
                                            "check",
                                            format!(
                                                "Keep local · {}",
                                                record_name(&conflict.local)
                                            ),
                                            choices[i] == Some(false),
                                        )
                                        .on_press(Message::MergeChoice(i, false)),
                                        design::glyph_button(
                                            "upload",
                                            format!(
                                                "Use backup · {}",
                                                record_name(&conflict.incoming)
                                            ),
                                            choices[i] == Some(true),
                                        )
                                        .on_press(Message::MergeChoice(i, true)),
                                    ]
                                    .spacing(10)
                                    .wrap(),
                                );
                        }
                    }
                }
                content
            }
            "Choose worksheet" => {
                let sheets = match &self.pending {
                    Some(Pending::Workbook(_, sheets)) => sheets
                        .iter()
                        .map(|name| Choice {
                            value: name.clone(),
                            label: name.clone(),
                            max_chars: Some(40),
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                content.push(picker("sheet", "Worksheet", sheets))
            }
            "Map statement" => {
                let headers = if let Some(Pending::Csv(_, headers)) = &self.pending {
                    headers
                        .iter()
                        .enumerate()
                        .map(|(n, h)| Choice {
                            value: n.to_string(),
                            label: h.clone(),
                            max_chars: Some(18),
                        })
                        .collect::<Vec<_>>()
                } else {
                    vec![]
                };
                content
                    .push(account())
                    .push(picker(
                        "profile",
                        "Import profile",
                        with_empty(
                            named_choices(&ledger.import_profiles, |p| (&p.id, &p.name)),
                            "Map columns manually",
                        ),
                    ))
                    .push(if form.get("profile").is_empty() {
                        Element::<Message>::from(
                            row![
                                picker("date column", "Date column", headers.clone()),
                                picker("description column", "Description column", headers.clone()),
                                picker("amount column", "Amount column", headers)
                            ]
                            .spacing(12),
                        )
                    } else {
                        text("The saved profile maps columns by header name.")
                            .size(14)
                            .into()
                    })
                    .push(input("name", "Save this mapping as (optional)"))
                    .push(
                        checkbox(
                            "Day before month (manual mapping)",
                            form.get("day first") == "true",
                        )
                        .on_toggle(|v| Message::FormField("day first", v.to_string())),
                    )
                    .push(
                        checkbox("Reverse statement signs", form.get("invert") == "true")
                            .on_toggle(|v| Message::FormField("invert", v.to_string())),
                    )
            }
            "Import statement" => {
                if let Some(Pending::Statement(rows, selected, _)) = &self.pending {
                    for entry in rows {
                        let index = entry.row;
                        let duplicate = !entry.matches.is_empty() || entry.repeated_in_file;
                        let label = format!(
                            "{} · {} · {}{}",
                            entry.date,
                            entry.name,
                            self.money(entry.amount),
                            if duplicate {
                                " · Possible duplicate"
                            } else {
                                ""
                            }
                        );
                        content = content
                            .push(checkbox(label, selected.contains_key(&index)).on_toggle(
                                move |checked| Message::SelectStatement(index, checked),
                            ));
                        if let Some(value) = selected.get(&index) {
                            let options = limit_choices(category_choices(ledger), 38);
                            let choice = options.iter().find(|c| c.value == *value).cloned();
                            content = content.push(
                                pick_list(options, choice, move |c| {
                                    Message::ClassifyStatement(index, c.value)
                                })
                                .placeholder("Choose a category or use the default")
                                .width(Length::Fill)
                                .padding([9, 11])
                                .style(design::select),
                            );
                        }
                    }
                }
                content
            }
            _ => content,
        };
        let (action, label) = match form.kind {
            "Set password" => (Message::Save, "Enable lock"),
            "Change password" => (Message::Save, "Save password"),
            "Turn off App lock" => (Message::Save, "Turn off lock"),
            "Savings goal seek" => (Message::Save, "Calculate"),
            "Choose worksheet" => (Message::Save, "Map columns"),
            "Open link" => (Message::Save, "Open link"),
            "Encrypted backup" => (Message::Write("Encrypted backup"), "Save backup"),
            "Map statement" => (Message::Save, "Review statement"),
            "Import statement" => (Message::Save, "Import selected rows"),
            "Restore backup" | "Merge backup" => (Message::Save, "Review backup"),
            _ => (Message::Save, "Save"),
        };
        let actions = row![
            Space::with_width(Length::Fill),
            design::glyph_button("close", "Cancel", false).on_press(Message::Cancel),
            design::primary_glyph(
                if label == "Open link" {
                    "link"
                } else {
                    "check"
                },
                label
            )
            .on_press(action)
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .into();
        (header, content.into(), Some(actions))
    }
}

fn put_record<T>(records: &mut Vec<T>, key: impl Fn(&T) -> &str, value: T) {
    if let Some(record) = records.iter_mut().find(|row| key(row) == key(&value)) {
        *record = value;
    } else {
        records.push(value);
    }
}

fn record_name(row: &Value) -> String {
    if row.is_null() {
        "Removal".into()
    } else if let Some(name) = row["name"].as_str().or_else(|| row.as_str()) {
        name.into()
    } else if let Some(amount) = row["amount"].as_i64() {
        decimal(amount)
    } else {
        "Edited record".into()
    }
}
fn named_choices<T>(items: &[T], fields: impl Fn(&T) -> (&String, &String)) -> Vec<Choice> {
    items
        .iter()
        .map(|item| {
            let (id, name) = fields(item);
            Choice {
                value: id.clone(),
                label: name.clone(),
                max_chars: None,
            }
        })
        .collect()
}
fn account_choices(ledger: &Ledger) -> Vec<Choice> {
    named_choices(&ledger.accounts, |a| (&a.id, &a.name))
}
fn account_kind_label(kind: &str) -> &str {
    match kind {
        "cash" => "Cash",
        "checking" => "Checking",
        "savings" => "Savings",
        "card" => "Credit card",
        "loan" => "Loan",
        _ => kind,
    }
}
fn category_choices(ledger: &Ledger) -> Vec<Choice> {
    ledger
        .categories
        .iter()
        .filter(|c| !c.archived)
        .map(|c| Choice {
            value: c.id.clone(),
            label: c.name.clone(),
            max_chars: None,
        })
        .collect()
}
fn with_empty(mut options: Vec<Choice>, label: &str) -> Vec<Choice> {
    options.insert(
        0,
        Choice {
            value: String::new(),
            label: label.into(),
            max_chars: None,
        },
    );
    options
}
fn field_ui<'a>(
    form: &'a Form,
    field: &'static str,
    caption: &'static str,
) -> Element<'a, Message> {
    column![
        design::action_text(caption),
        text_input(caption, form.get(field))
            .id(text_input::Id::new(format!("form:{field}")))
            .on_input(move |value| Message::FormField(field, value))
            .on_submit(Message::SaveOpenForm)
            .padding([9, 11])
            .style(design::field)
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}
fn password_ui<'a>(
    form: &'a Form,
    field: &'static str,
    caption: &'static str,
) -> Element<'a, Message> {
    column![
        design::action_text(caption),
        text_input(caption, form.get(field))
            .id(text_input::Id::new(format!("form:{field}")))
            .secure(true)
            .on_input(move |value| Message::FormField(field, value))
            .on_submit(Message::SaveOpenForm)
            .padding([9, 11])
            .style(design::field)
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}
fn select_ui<'a>(
    form: &Form,
    field: &'static str,
    caption: &'static str,
    values: Vec<Choice>,
) -> Element<'a, Message> {
    let current = match (field, form.get(field)) {
        ("column", "") => "none",
        (_, current) => current,
    };
    let selected = values
        .iter()
        .find(|choice| choice.value == current)
        .cloned();
    column![
        design::action_text(caption),
        pick_list(values, selected, move |choice| Message::FormField(
            field,
            choice.value
        ))
        .placeholder(caption)
        .padding([9, 11])
        .style(design::select)
        .width(Length::Fill)
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}
fn filter_choice<'a>(
    caption: &'static str,
    field: &'static str,
    values: Vec<Choice>,
    current: &str,
) -> Element<'a, Message> {
    let values = limit_choices(values, 20);
    let selected = values
        .iter()
        .find(|choice| choice.value == current)
        .cloned();
    column![
        text(caption).size(15),
        pick_list(values, selected, move |choice| Message::Filter(
            field,
            choice.value
        ))
        .padding([9, 11])
        .style(design::select)
        .width(Length::Fill)
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}
fn label_for(ledger: &Ledger, id: &str) -> String {
    ledger
        .categories
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.name.clone())
        .or_else(|| {
            ledger
                .accounts
                .iter()
                .find(|a| a.id == id)
                .map(|a| a.name.clone())
        })
        .or_else(|| {
            ledger
                .projects
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.name.clone())
        })
        .unwrap_or_else(|| {
            if id.is_empty() {
                "None".into()
            } else {
                id.into()
            }
        })
}

async fn pick_statement() -> Result<Option<Vec<u8>>> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter("Statement", &["csv", "xlsx"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    if std::fs::metadata(file.path()).map_err(stringify)?.len() > 8 * 1024 * 1024 {
        return fail("Choose a statement up to 8 MiB.");
    }
    std::fs::read(file.path()).map(Some).map_err(stringify)
}

async fn pick_file(kind: &str) -> Result<Option<String>> {
    let extension = if kind == "Statement" { "csv" } else { "json" };
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter(kind, &[extension])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let size = std::fs::metadata(file.path()).map_err(stringify)?.len();
    if size > 48 * 1024 * 1024 {
        return fail("This file exceeds the supported file size.");
    }
    std::fs::read_to_string(file.path())
        .map(Some)
        .map_err(stringify)
}

async fn save_file(extension: &str, bytes: Vec<u8>) -> Result<Option<PathBuf>> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_file_name(format!("mizan-report-{}.{extension}", today()))
        .save_file()
        .await
    else {
        return Ok(None);
    };
    let path = file.path().to_path_buf();
    std::fs::write(&path, bytes).map_err(stringify)?;
    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_link_restores_slicers_and_chart_selection_after_restart() {
        let path = std::env::temp_dir().join(format!("mizan-links-{}.sqlite3", id()));
        let token = id();
        let filter = Filter {
            slicers: Slicers {
                currency: vec!["USD".into()],
                ..Slicers::default()
            },
            point: Some(ReportPoint {
                group: "category".into(),
                row: "groceries".into(),
                column_group: String::new(),
                column: String::new(),
            }),
            ..Filter::default()
        };
        {
            let mut app = App::from_store(Store::at(path.clone()));
            let target = LocalTarget::Report(ReportView {
                report: "Cash flow".into(),
                filter: filter.clone(),
                source: Some("1".into()),
            });
            let store = app.store.as_ref().unwrap();
            store.put_link(&token, false, &target).unwrap();
            assert!(store.get_link(&token, true).is_err());
            let _ = app.handle(Message::OpenPersonal).unwrap();
        }
        {
            let mut reopened = App::from_store(Store::at(path.clone()));
            assert!(reopened
                .open_link(&format!("mizan://local/{token}"))
                .is_err());
            let _ = reopened.handle(Message::OpenSample).unwrap();
            reopened
                .open_link(&format!("mizan://local/{token}"))
                .unwrap();
            assert!(reopened.page == Page::Reports);
            assert_eq!(reopened.report_state.filter, filter);
            assert_eq!(reopened.report_state.source.as_deref(), Some("1"));
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn creating_a_category_keeps_an_entry_draft_and_writes_only_personal_data() {
        let path = std::env::temp_dir().join(format!("mizan-ui-{}.sqlite3", id()));
        {
            let mut app = App::from_store(Store::at(path.clone()));
            assert!(app.personal.is_some());
            assert!(!app.ledger.as_ref().unwrap().transactions.is_empty());
            let _ = app.handle(Message::OpenPersonal).unwrap();
            assert!(app.ledger.as_ref().unwrap().transactions.is_empty());
            let _ = app.handle(Message::New("Entry")).unwrap();
            let _ = app
                .handle(Message::FormField("amount", "25.30".into()))
                .unwrap();
            let _ = app
                .handle(Message::FormField("name", "Native entry".into()))
                .unwrap();
            let _ = app.handle(Message::NewEntryCategory).unwrap();
            let _ = app
                .handle(Message::FormField("name", "Pet supplies".into()))
                .unwrap();
            let _ = app.handle(Message::Save).unwrap();
            assert_eq!(app.form.as_ref().unwrap().get("amount"), "25.30");
            let _ = app.handle(Message::Save).unwrap();
            let _ = app.handle(Message::OpenSample).unwrap();
            let _ = app.handle(Message::OpenPersonal).unwrap();
            let (_, saved) = Store::at(path.clone()).unwrap();
            assert_eq!(saved.transactions.len(), 1);
            let entry = &saved.transactions[0];
            assert_eq!(entry.name, "Native entry");
            assert_eq!(entry.amount, 2530);
            assert!(saved
                .categories
                .iter()
                .any(|c| Some(&c.id) == entry.category.as_ref() && c.name == "Pet supplies"));
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn overview_drill_filters_kind_and_clear_report_dates_clears_point() {
        let path = std::env::temp_dir().join(format!("mizan-drill-{}.sqlite3", id()));
        {
            let mut app = App::from_store(Store::at(path.clone()));
            app.report_detail = Some((1000, "Old detail".into(), false));
            let _ = app
                .handle(Message::OverviewDrill("income", String::new()))
                .unwrap();
            assert_eq!(app.page, Page::Transactions);
            assert_eq!(app.filter.kind, "income");
            assert!(app.report_detail.is_none());

            let _ = app.handle(Message::Filter("kind", String::new())).unwrap();
            assert!(app.filter.kind.is_empty());

            let _ = app
                .handle(Message::SelectReportPoint(
                    "1".into(),
                    ReportPoint {
                        group: "category".into(),
                        row: "food".into(),
                        column_group: String::new(),
                        column: String::new(),
                    },
                ))
                .unwrap();
            assert!(app.report_state.filter.point.is_some());
            let _ = app.handle(Message::ClearReportDates).unwrap();
            assert!(app.report_state.filter.point.is_none());
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn shortcuts_guards_escape_and_report_drawer_refresh_on_edit() {
        let path = std::env::temp_dir().join(format!("mizan-ux-{}.sqlite3", id()));
        {
            let mut app = App::from_store(Store::at(path.clone()));
            let _ = app.handle(Message::BuiltIn("Spending".into())).unwrap();
            let ledger = app.ledger.as_ref().unwrap().clone();
            let cells = report(
                &ledger,
                &app.report_state.filter,
                "spending",
                "category",
                "",
                today(),
            )
            .unwrap();
            let cell = cells.into_iter().find(|c| !c.ids.is_empty()).unwrap();
            let entry_id = cell.ids[0].clone();
            let original_amount = cell.amount;

            app.set_notice("Stale notice");
            let _ = app
                .handle(Message::ReportDrill("0".into(), cell, "Spending · Test".into()))
                .unwrap();
            assert!(app.notice.is_empty());

            // Ctrl+N and Ctrl+F must be blocked while report_drawer is open
            let _ = app.handle(Message::Shortcut).unwrap();
            assert!(app.form.is_none());
            let _ = app.handle(Message::Find).unwrap();
            assert!(app.form.is_none());

            // Editing an entry inside the drawer refreshes the drawer's cell total on commit
            let _ = app.handle(Message::EditEntry(entry_id)).unwrap();
            let _ = app
                .handle(Message::FormField("amount", "1.00".into()))
                .unwrap();
            let _ = app.handle(Message::SaveOpenForm).unwrap();
            assert!(app.form.is_none());
            let (_, updated_cell, _) = app.report_drawer.as_ref().unwrap();
            assert_ne!(updated_cell.amount, original_amount);

            // Escape closes report_drawer and clears notice
            let _ = app.handle(Message::Escape).unwrap();
            assert!(app.report_drawer.is_none());
            assert!(app.notice.is_empty());

            // Shortcuts blocked while deletion confirm is open
            let _ = app
                .handle(Message::Delete("accounts", "cash".into()))
                .unwrap();
            let _ = app.handle(Message::Shortcut).unwrap();
            assert!(app.form.is_none());
            let _ = app.handle(Message::Cancel).unwrap();

            // SaveOpenForm works for non-Entry forms and validates Encrypted backup password before file dialog
            let _ = app.handle(Message::New("Encrypted backup")).unwrap();
            let _ = app
                .handle(Message::FormField("password", "short".into()))
                .unwrap();
            let _ = app
                .handle(Message::FormField("confirm", "short".into()))
                .unwrap();
            assert!(app.handle(Message::SaveOpenForm).is_err());
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn currency_formatting_and_entry_category_labels_handle_foreign_refund_transfer_split() {
        assert_eq!(format_currency("USD", 245_075), "USD 2,450.75");
        assert_eq!(format_currency("EGP", -245_000_000), "−EGP 2,450,000.00");

        let mut ledger = sample_ledger().unwrap();
        let cat_id = ledger.categories[0].id.clone();
        let cat_name = ledger.categories[0].name.clone();
        let acct_id = ledger.accounts[0].id.clone();

        let purchase = Entry {
            id: "orig-1".into(),
            kind: "expense".into(),
            amount: 10_000,
            account: acct_id.clone(),
            date: today(),
            category: Some(cat_id.clone()),
            name: "Purchase".into(),
            note: String::new(),
            project: String::new(),
            to: None,
            original: None,
            parts: Some(vec![
                Part {
                    category: cat_id.clone(),
                    amount: 6_000,
                },
                Part {
                    category: cat_id,
                    amount: 4_000,
                },
            ]),
            foreign: None,
            bill_id: None,
            due: None,
            created: None,
        };
        let refund = Entry {
            id: "ref-1".into(),
            kind: "refund".into(),
            amount: 2_000,
            account: acct_id.clone(),
            date: today(),
            category: None,
            name: "Refund".into(),
            note: String::new(),
            project: String::new(),
            to: None,
            original: Some("orig-1".into()),
            parts: None,
            foreign: None,
            bill_id: None,
            due: None,
            created: None,
        };
        let transfer = Entry {
            id: "tr-1".into(),
            kind: "transfer".into(),
            amount: 5_000,
            account: acct_id,
            date: today(),
            category: None,
            name: "Transfer".into(),
            note: String::new(),
            project: String::new(),
            to: ledger.accounts.get(1).map(|a| a.id.clone()),
            original: None,
            parts: None,
            foreign: None,
            bill_id: None,
            due: None,
            created: None,
        };
        ledger.transactions.push(purchase.clone());
        assert_eq!(
            entry_category_meta(&ledger, &purchase),
            format!("{cat_name} · Split")
        );
        assert_eq!(
            entry_category_meta(&ledger, &refund),
            format!("{cat_name} · Refund")
        );
        assert_eq!(entry_category_meta(&ledger, &transfer), "Transfer");
    }
}
