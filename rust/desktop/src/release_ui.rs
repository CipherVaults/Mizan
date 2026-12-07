use crate::choices;
use crate::{activity_amount, design, label_for, today, App, Choice, Form, Message};
use iced::widget::{column, container, row, text, text_input};
use iced::{Alignment, Element, Length};
use mizan_core::{
    compare_scenarios, decimal, fail, measure_is_percentage, Cell, Ledger, Result, MEASURES,
};

impl App {
    pub(super) fn report_entries_drawer<'a>(
        &'a self,
        ledger: &'a Ledger,
        cell: &'a Cell,
        title: &'a str,
    ) -> Element<'a, Message> {
        let mut content = column![
            row![
                design::section(title).width(Length::Fill),
                design::glyph_button("close", "Close", false).on_press(Message::Cancel)
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            text(self.report_value(cell.amount, cell.percentage))
                .size(30)
                .font(design::BOLD),
            text(format!("{} matching entries", cell.ids.len())).color(self.palette().muted),
            design::primary_glyph("activity", "Open in Activity")
                .on_press(Message::OpenDrillActivity)
        ]
        .spacing(12);
        let mut rows = ledger
            .transactions
            .iter()
            .filter(|e| cell.ids.contains(&e.id))
            .collect::<Vec<_>>();
        rows.sort_by_key(|entry| std::cmp::Reverse((entry.date, entry.created)));
        for entry in rows {
            let category = label_for(ledger, entry.category.as_deref().unwrap_or_default());
            let amount = self.money(activity_amount(entry));
            let original = entry
                .foreign
                .as_ref()
                .filter(|_| !ledger.settings.hide)
                .map(|value| format!(" · {} {}", value.currency, decimal(value.amount)))
                .unwrap_or_default();
            content = content.push(design::divider(self.palette().border)).push(
                design::secondary(
                    column![
                        row![
                            text(&entry.name).width(Length::Fill).font(design::SEMIBOLD),
                            text(amount)
                        ]
                        .spacing(7),
                        text(format!("{category} · {}{original}", entry.date))
                            .size(13)
                            .color(self.palette().muted)
                    ]
                    .spacing(4),
                )
                .width(Length::Fill)
                .on_press(Message::EditEntry(entry.id.clone())),
            );
        }
        content.into()
    }
    pub(super) fn locked_view(&self) -> Element<'_, Message> {
        let p = self.palette();
        let mut form = column![
            iced::widget::svg(iced::widget::svg::Handle::from_memory(include_bytes!(
                "../assets/app-lock.svg"
            )))
            .width(54)
            .height(54),
            design::section("Mizan is locked").size(30),
            text("Enter your password to open your ledger.").color(p.muted),
            text_input("Password", &self.lock_password)
                .id(text_input::Id::new("unlock password"))
                .secure(true)
                .padding(11)
                .style(design::field)
                .on_input(Message::UnlockInput)
                .on_submit(Message::Unlock)
        ]
        .spacing(12);
        if !self.notice.is_empty() {
            form = form.push(text(&self.notice).color(p.danger));
        }
        form = form.push(
            design::primary("Unlock")
                .width(Length::Fill)
                .on_press_maybe((!self.lock_password.is_empty()).then_some(Message::Unlock)),
        );
        container(
            container(form)
                .width(435)
                .padding(28)
                .style(design::panel_surface),
        )
        .center(Length::Fill)
        .into()
    }

    pub(super) fn lock_section(&self) -> Element<'_, Message> {
        let mut controls = row![].spacing(8);
        if self.lock_enabled {
            controls = controls
                .push(design::primary_glyph("lock", "Lock now").on_press(Message::LockNow))
                .push(
                    design::secondary("Change password").on_press(Message::New("Change password")),
                )
                .push(design::secondary("Turn off").on_press(Message::New("Turn off App lock")));
        } else {
            controls = controls.push(
                design::primary_glyph("lock", "Set password")
                    .on_press(Message::New("Set password")),
            );
        }
        design::panel(
            "App lock",
            None,
            column![
                text(if self.lock_enabled {
                    "On · Mizan asks for a password at startup."
                } else {
                    "Off · Require a password when Mizan opens."
                }),
                controls.wrap(),
                text(
                    "App lock covers the Mizan window. Windows controls access to the ledger file."
                )
                .size(14)
                .color(self.palette().muted),
            ]
            .spacing(10),
        )
        .into()
    }

    pub(super) fn save_lock(&mut self, form: &Form) -> Result<()> {
        let password = if form.kind == "Turn off App lock" {
            None
        } else {
            let password = form.get("password");
            if password != form.get("confirmation") {
                return fail("The passwords don’t match.");
            }
            Some(password)
        };
        self.store
            .as_ref()
            .ok_or("The local database is unavailable.")?
            .save_app_lock(form.get("current password"), password)?;
        self.lock_enabled = password.is_some();
        self.form = None;
        self.notice = if self.lock_enabled {
            "App lock is on."
        } else {
            "App lock is off."
        }
        .into();
        Ok(())
    }

    pub(super) fn save_with_undo(&mut self) -> Result<()> {
        let undo = self
            .form
            .as_ref()
            .filter(|form| form.kind == "Entry")
            .and_then(|form| {
                self.ledger
                    .as_ref()
                    .filter(|ledger| ledger.transactions.iter().any(|t| t.id == form.id))
                    .map(|ledger| (ledger.clone(), form.id.clone()))
            });
        self.save_form()?;
        if let Some((ledger, id)) = undo {
            self.highlighted = Some(id.clone());
            self.notice = "Entry updated.".into();
            self.undo = Some((ledger, id));
        }
        Ok(())
    }

    pub(super) fn report_value(&self, value: i64, percentage: bool) -> String {
        if percentage && self.ledger.as_ref().is_some_and(|l| !l.settings.hide) {
            format!("{:.2}%", value as f64 / 100.)
        } else {
            self.money(value)
        }
    }

    pub(super) fn measure_choices(&self, ledger: &Ledger) -> Vec<Choice> {
        choices(MEASURES)
            .into_iter()
            .chain(ledger.measures.iter().map(|measure| Choice {
                value: format!("custom:{}", measure.id),
                label: measure.name.clone(),
            }))
            .collect()
    }

    pub(super) fn find_entries<'a>(
        &'a self,
        ledger: &'a Ledger,
        form: &'a Form,
    ) -> Element<'a, Message> {
        let search = form.get("query");
        let needle = search.trim().to_lowercase();
        let mut entries: Vec<_> = ledger
            .transactions
            .iter()
            .filter(|entry| {
                entry.name.to_lowercase().contains(&needle)
                    || label_for(ledger, entry.category.as_deref().unwrap_or_default())
                        .to_lowercase()
                        .contains(&needle)
                    || label_for(ledger, &entry.account)
                        .to_lowercase()
                        .contains(&needle)
            })
            .collect();
        entries.sort_by_key(|entry| std::cmp::Reverse((entry.date, entry.created)));
        let input = text_input("Search name, category, or account", search)
            .id(text_input::Id::new("global search"))
            .style(design::field)
            .padding(11)
            .on_input(|value| Message::FormField("query", value));
        let label = if needle.is_empty() {
            "Recent entries".into()
        } else {
            format!("{} matching entries", entries.len())
        };
        let mut rows = column![input, text(label).size(14).font(design::SEMIBOLD)].spacing(9);
        for entry in entries.into_iter().take(40) {
            rows = rows.push(
                design::secondary(
                    row![
                        column![
                            text(&entry.name).font(design::SEMIBOLD),
                            text(format!(
                                "{} · {}",
                                label_for(ledger, entry.category.as_deref().unwrap_or_default()),
                                entry.date
                            ))
                            .size(13)
                            .color(self.palette().muted)
                        ]
                        .width(Length::Fill),
                        text(self.money(activity_amount(entry))),
                    ]
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .on_press(Message::EditEntry(entry.id.clone())),
            );
        }
        rows.into()
    }

    pub(super) fn scenario_comparison(&self, ledger: &Ledger) -> Element<'_, Message> {
        let mut table = column![row![
            text("Scenario").width(Length::Fill),
            text("Lowest balance").width(155),
            text("On date").width(112),
            text("Ending balance").width(155),
            text("Vs baseline").width(155)
        ]
        .spacing(8)]
        .spacing(9);
        for scenario in compare_scenarios(ledger, today()) {
            table = table.push(design::divider(self.palette().border)).push(
                row![
                    text(scenario.name).width(Length::Fill),
                    text(self.money(scenario.lowest)).width(155),
                    text(scenario.low_date.to_string()).width(112),
                    text(self.money(scenario.ending)).width(155),
                    text(self.money(scenario.change)).width(155)
                ]
                .spacing(8),
            );
        }
        design::panel(
            "Compare scenarios",
            Some(
                design::glyph_button("target", "Savings goal seek", false)
                    .on_press(Message::New("Savings goal seek"))
                    .into(),
            ),
            table,
        )
        .into()
    }
}
