use crate::{design, named_choices, today, Choice, Message};
use iced::widget::{checkbox, column, row, scrollable, text, text_input};
use iced::{Element, Length};
use mizan_core::{Filter, Ledger, ReportPoint, Tile};
use serde::{Deserialize, Serialize};

pub const BUILT_INS: &[&str] = &[
    "Spending",
    "Cash flow",
    "Budget vs Actual",
    "Budgets",
    "Net worth & debt",
];

pub fn dimension(group: &str) -> &'static str {
    match group {
        "month" => "Month",
        "day" => "Date",
        "category" => "Category",
        "account" => "Account",
        "project" => "Project",
        "type" => "Entry type",
        _ => "Result",
    }
}

pub fn dimension_value(ledger: &Ledger, group: &str, key: &str) -> String {
    let name = match group {
        "category" => ledger
            .categories
            .iter()
            .find(|item| item.id == key)
            .map(|item| item.name.as_str()),
        "account" => ledger
            .accounts
            .iter()
            .find(|item| item.id == key)
            .map(|item| item.name.as_str()),
        "project" => ledger
            .projects
            .iter()
            .find(|item| item.id == key)
            .map(|item| item.name.as_str()),
        "type" => Some(match key {
            "income" => "Income",
            "expense" => "Expense",
            "transfer" => "Transfer",
            "refund" => "Refund",
            _ => key,
        }),
        _ => None,
    };
    name.unwrap_or(if key.is_empty() {
        match group {
            "category" => "Uncategorized",
            "project" => "No project",
            "account" => "No account",
            _ => "None",
        }
    } else {
        key
    })
    .to_owned()
}

pub fn built_in(name: &str) -> Vec<Tile> {
    if name == "Budget vs Actual" {
        return [
            ("Budget", "budget"),
            ("Actual spending", "budget actual"),
            ("Budget remaining", "budget variance"),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (title, measure))| Tile {
            id: i.to_string(),
            title: title.into(),
            chart: "pivot".into(),
            measure: measure.into(),
            group: "category".into(),
            column: "month".into(),
            width: 2,
        })
        .collect();
    }
    let tiles: &[(&str, &str, &str, &str)] = match name {
        "Spending" => &[("Spending by category", "donut", "spending", "category")],
        "Budgets" => &[("Budget remaining", "bar", "budget variance", "category")],
        "Net worth" | "Debt" | "Net worth & debt" => &[
            ("Net worth", "line", "net worth", "month"),
            ("Debt by account", "table", "debt", "account"),
        ],
        _ => &[
            ("Net cash flow", "line", "cash flow", "day"),
            ("Spending by category", "donut", "spending", "category"),
            ("Income by source", "bar", "income", "category"),
        ],
    };
    tiles
        .iter()
        .enumerate()
        .map(|(i, &(title, chart, measure, group))| Tile {
            id: i.to_string(),
            title: title.into(),
            chart: chart.into(),
            measure: measure.into(),
            group: group.into(),
            column: String::new(),
            width: if i == 0 { 2 } else { 1 },
        })
        .collect()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportView {
    pub report: String,
    pub filter: Filter,
    pub source: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum LocalTarget {
    Entry(String),
    Report(ReportView),
}

pub struct ReportState {
    pub filter: Filter,
    pub source: Option<String>,
    pub dates: [String; 2],
    pub open_slicer: Option<&'static str>,
}

impl ReportState {
    pub fn new(mut filter: Filter) -> Self {
        for (legacy, values) in [
            (&mut filter.account, &mut filter.slicers.account),
            (&mut filter.category, &mut filter.slicers.category),
            (&mut filter.project, &mut filter.slicers.project),
            (&mut filter.kind, &mut filter.slicers.kind),
        ] {
            if values.is_empty() && !legacy.is_empty() {
                values.push(std::mem::take(legacy));
            }
            legacy.clear();
        }
        let dates =
            [filter.from, filter.through].map(|d| d.map_or(String::new(), |d| d.to_string()));
        Self {
            filter,
            dates,
            source: None,
            open_slicer: None,
        }
    }

    pub fn defaults(ledger: &Ledger) -> Self {
        Self::new(Filter {
            from: Some(mizan_core::cycle_start(today(), ledger.settings.start_day)),
            through: Some(today()),
            ..Filter::default()
        })
    }

    pub fn date(&mut self, index: usize, value: String) {
        self.dates[index] = value;
    }

    pub fn apply_dates(&mut self) -> mizan_core::Result<()> {
        let parse = |index: usize| {
            let value = &self.dates[index];
            if value.is_empty() {
                Ok(None)
            } else {
                value
                    .parse::<chrono::NaiveDate>()
                    .map(Some)
                    .map_err(|_| "Enter dates in YYYY-MM-DD format.".to_owned())
            }
        };
        let (from, through) = (parse(0)?, parse(1)?);
        if from
            .zip(through)
            .is_some_and(|(from, through)| from > through)
        {
            return Err("The start date must be on or before the end date.".into());
        }
        self.filter.from = from;
        self.filter.through = through;
        Ok(())
    }

    pub fn select(&mut self, source: String, point: ReportPoint) {
        if self.filter.point.as_ref() == Some(&point) {
            self.clear_point();
        } else {
            self.filter.point = Some(point);
            self.source = Some(source);
        }
    }

    pub fn clear_point(&mut self) {
        self.filter.point = None;
        self.source = None;
    }

    pub fn view(&self, ledger: &Ledger) -> Element<'_, Message> {
        let dimensions = [
            (
                "account",
                "Account",
                named_choices(&ledger.accounts, |a| (&a.id, &a.name)),
                &self.filter.slicers.account,
            ),
            (
                "category",
                "Category",
                named_choices(&ledger.categories, |c| (&c.id, &c.name)),
                &self.filter.slicers.category,
            ),
            (
                "project",
                "Project",
                named_choices(&ledger.projects, |p| (&p.id, &p.name)),
                &self.filter.slicers.project,
            ),
            (
                "kind",
                "Type",
                [
                    ("expense", "Expense"),
                    ("income", "Income"),
                    ("transfer", "Transfer"),
                    ("refund", "Refund"),
                ]
                .into_iter()
                .map(|(value, label)| Choice {
                    value: value.into(),
                    label: label.into(),
                })
                .collect(),
                &self.filter.slicers.kind,
            ),
            (
                "currency",
                "Currency",
                crate::choices(&["EGP", "USD"])
                    .into_iter()
                    .chain(
                        (!matches!(ledger.settings.currency.as_str(), "EGP" | "USD")).then(|| {
                            Choice {
                                value: ledger.settings.currency.clone(),
                                label: ledger.settings.currency.clone(),
                            }
                        }),
                    )
                    .collect(),
                &self.filter.slicers.currency,
            ),
        ];
        let date = |index: usize, label| {
            column![
                text(label).size(14),
                text_input("YYYY-MM-DD", &self.dates[index])
                    .width(142)
                    .padding(7)
                    .style(design::field)
                    .on_input(move |value| Message::ReportDate(index, value))
                    .on_submit(Message::ApplyReportDates)
            ]
            .spacing(4)
        };
        let mut bar = row![].spacing(7);
        let mut picked = row![].spacing(6);
        if self.filter.from.is_some() || self.filter.through.is_some() {
            let limit = |date: Option<chrono::NaiveDate>| {
                date.map_or("Any date".into(), |date| date.to_string())
            };
            picked = picked.push(
                design::glyph_button(
                    "close",
                    format!(
                        "{} to {}",
                        limit(self.filter.from),
                        limit(self.filter.through)
                    ),
                    true,
                )
                .on_press(Message::ClearReportDates),
            );
        }
        let mut options = None;
        for (key, caption, choices, selected) in dimensions {
            let title = if selected.is_empty() {
                caption.into()
            } else {
                format!("{caption} ({})", selected.len())
            };
            let active = self.open_slicer == Some(key);
            bar = bar.push(
                design::glyph_button("filter", title, active).on_press(Message::OpenSlicer(key)),
            );
            for id in selected {
                let label = choices
                    .iter()
                    .find(|choice| choice.value == *id)
                    .map_or(id.as_str(), |choice| &choice.label);
                picked = picked.push(
                    design::glyph_button("close", format!("{caption}: {label}"), true)
                        .on_press(Message::ToggleSlicer(key, id.clone())),
                );
            }
            if active {
                let rows = choices
                    .into_iter()
                    .fold(column![].spacing(9), |rows, choice| {
                        rows.push(
                            checkbox(choice.label, selected.contains(&choice.value)).on_toggle(
                                move |_| Message::ToggleSlicer(key, choice.value.clone()),
                            ),
                        )
                    });
                options = Some(
                    design::panel(
                        caption,
                        None,
                        scrollable(rows).height(Length::Shrink).width(Length::Fill),
                    )
                    .max_height(210),
                );
            }
        }
        if let Some(point) = &self.filter.point {
            picked = picked.push(
                design::glyph_button(
                    "close",
                    if matches!(point.column_group.as_str(), "" | "none") {
                        format!(
                            "Chart: {}",
                            dimension_value(ledger, &point.group, &point.row)
                        )
                    } else {
                        format!(
                            "Chart: {} · {}",
                            dimension_value(ledger, &point.group, &point.row),
                            dimension_value(ledger, &point.column_group, &point.column)
                        )
                    },
                    true,
                )
                .on_press(Message::ClearReportPoint),
            );
        }
        let mut panel = column![
            row![
                date(0, "From"),
                date(1, "Through"),
                design::glyph_button("check", "Apply dates", false)
                    .on_press(Message::ApplyReportDates),
                design::glyph_button("close", "Clear all", false).on_press(Message::ClearReport)
            ]
            .align_y(iced::Alignment::End)
            .spacing(9),
            bar.wrap(),
            picked.wrap()
        ]
        .spacing(8);
        if let Some(options) = options {
            panel = panel.push(options);
        }
        panel.into()
    }
}
