use crate::choices;
use crate::{
    activity_amount, design, entry_category_meta, format_currency, label_for, today, App, Choice,
    Form, Message,
};
use iced::widget::{column, container, row, text, text_input};
use iced::{Alignment, Color, Element, Length};
use mizan_core::{compare_scenarios, fail, Cell, Ledger, Result, MEASURES};

impl App {
    pub(super) fn report_entries_drawer<'a>(
        &'a self,
        ledger: &'a Ledger,
        cell: &'a Cell,
        title: &'a str,
    ) -> (Element<'a, Message>, Element<'a, Message>) {
        let p = self.palette();
        let mut rows = ledger
            .transactions
            .iter()
            .filter(|e| cell.ids.contains(&e.id))
            .collect::<Vec<_>>();
        rows.sort_by_key(|entry| std::cmp::Reverse((entry.date, entry.created)));
        let count = rows.len();
        let header = column![
            row![
                design::section(title).width(Length::Fill),
                design::glyph_button("close", "Close", false).on_press(Message::Cancel)
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            text(self.report_value(cell.amount, cell.percentage))
                .size(30)
                .font(design::BOLD),
            text(if count == 1 {
                "1 matching entry".into()
            } else {
                format!("{count} matching entries")
            })
            .color(p.muted),
            design::primary_glyph("activity", "Open in Activity")
                .on_press_maybe((!rows.is_empty()).then_some(Message::OpenDrillActivity)),
            design::divider(p.border),
        ]
        .spacing(12)
        .into();

        let mut list = column![].spacing(10);
        if rows.is_empty() {
            list = list.push(
                text("No matching entries remain for this selection.")
                    .size(15)
                    .color(p.muted),
            );
        }
        for (index, entry) in rows.into_iter().enumerate() {
            if index > 0 {
                list = list.push(design::divider(p.border));
            }
            let category = entry_category_meta(ledger, entry);
            let amount = self.money(activity_amount(entry));
            let original = entry
                .foreign
                .as_ref()
                .filter(|_| !ledger.settings.hide)
                .map(|value| format!(" · {}", format_currency(&value.currency, value.amount)))
                .unwrap_or_default();
            list = list.push(
                design::secondary(
                    column![
                        row![
                            text(&entry.name).width(Length::Fill).font(design::SEMIBOLD),
                            text(amount)
                                .font(design::SEMIBOLD)
                                .wrapping(text::Wrapping::None)
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                        text(format!("{category} · {}{original}", entry.date))
                            .size(13)
                            .color(p.muted)
                    ]
                    .spacing(4),
                )
                .width(Length::Fill)
                .on_press(Message::EditEntry(entry.id.clone())),
            );
        }
        (header, list.into())
    }
    pub(super) fn locked_view(&self) -> Element<'_, Message> {
        let p = self.palette();
        let mut form = column![
            container(design::icon("lock", 27., p.accent))
                .center(54)
                .style(move |_| design::box_style(p.tint, Color::TRANSPARENT, 13.)),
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
        let can_unlock = !self.lock_password.is_empty();
        let lock_color = if can_unlock { Color::WHITE } else { p.muted };
        form = form.push(
            design::primary(
                container(
                    row![
                        design::icon("lock", 16., lock_color),
                        design::action_text("Unlock"),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .center_x(Length::Fill),
            )
            .width(Length::Fill)
            .on_press_maybe(can_unlock.then_some(Message::Unlock)),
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
                    design::glyph_button("edit", "Change password", false)
                        .on_press(Message::New("Change password")),
                )
                .push(
                    design::secondary(design::action_text("Turn off lock"))
                        .on_press(Message::New("Turn off App lock")),
                );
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
                    "On · Password required at startup"
                } else {
                    "Off · Set a password to lock Mizan"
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
        self.set_notice(if self.lock_enabled {
            "App lock is on."
        } else {
            "App lock is off."
        });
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
            self.set_notice("Entry updated.");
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
                max_chars: None,
            }))
            .collect()
    }

    pub(super) fn find_entries<'a>(
        &'a self,
        ledger: &'a Ledger,
        form: &'a Form,
    ) -> (Element<'a, Message>, Element<'a, Message>) {
        let p = self.palette();
        let search = form.get("query");
        let needle = search.trim().to_lowercase();
        let mut entries: Vec<_> = ledger
            .transactions
            .iter()
            .filter(|entry| {
                entry.name.to_lowercase().contains(&needle)
                    || entry_category_meta(ledger, entry)
                        .to_lowercase()
                        .contains(&needle)
                    || label_for(ledger, &entry.account)
                        .to_lowercase()
                        .contains(&needle)
            })
            .collect();
        entries.sort_by_key(|entry| std::cmp::Reverse((entry.date, entry.created)));
        let first_id = entries.first().map(|entry| entry.id.clone());
        let mut input = text_input("Search by entry name, category, or account", search)
            .id(text_input::Id::new("global search"))
            .style(design::field)
            .padding(11)
            .on_input(|value| Message::FormField("query", value));
        if let Some(id) = first_id {
            input = input.on_submit(Message::EditEntry(id));
        }
        let label = if entries.is_empty() {
            if needle.is_empty() {
                "No entries yet".into()
            } else {
                "No entries match your search".into()
            }
        } else if needle.is_empty() {
            "Recent entries".into()
        } else if entries.len() > 40 {
            format!("Showing 40 of {} matches", entries.len())
        } else if entries.len() == 1 {
            "1 matching entry".into()
        } else {
            format!("{} matching entries", entries.len())
        };
        let header = column![
            row![
                design::section("Find an entry").size(28).width(Length::Fill),
                design::glyph_button("close", "Close", false).on_press(Message::Cancel),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            design::divider(p.border),
            input,
            text(label)
                .size(14)
                .font(design::SEMIBOLD)
                .color(p.muted),
        ]
        .spacing(10)
        .into();

        let mut rows = column![].spacing(9);
        for entry in entries.into_iter().take(40) {
            rows = rows.push(
                design::secondary(
                    row![
                        column![
                            text(&entry.name).font(design::SEMIBOLD),
                            text(format!(
                                "{} · {} · {}",
                                entry_category_meta(ledger, entry),
                                label_for(ledger, &entry.account),
                                entry.date
                            ))
                            .size(13)
                            .color(p.muted)
                        ]
                        .width(Length::Fill),
                        text(self.money(activity_amount(entry)))
                            .font(design::SEMIBOLD)
                            .wrapping(text::Wrapping::None),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .on_press(Message::EditEntry(entry.id.clone())),
            );
        }
        (header, rows.into())
    }

    pub(super) fn scenario_comparison(&self, ledger: &Ledger) -> Element<'_, Message> {
        let p = self.palette();
        let header = |label, portion, numeric| {
            container(text(label).font(design::SEMIBOLD).size(14).color(p.muted))
                .width(Length::FillPortion(portion))
                .align_x(if numeric {
                    Alignment::End
                } else {
                    Alignment::Start
                })
        };
        let amount = |value| {
            container(text(self.money(value)).font(design::SEMIBOLD))
                .align_right(Length::FillPortion(2))
        };
        let mut table = column![row![
            header("Scenario", 3, false),
            header("Lowest balance", 2, true),
            header("Lowest on", 2, false),
            header("Ending balance", 2, true),
            header("Vs. baseline", 2, true)
        ]
        .spacing(12)
        .align_y(Alignment::Center)]
        .spacing(9);
        for scenario in compare_scenarios(ledger, today()) {
            table = table.push(design::divider(self.palette().border)).push(
                row![
                    text(scenario.name)
                        .font(design::SEMIBOLD)
                        .width(Length::FillPortion(3)),
                    amount(scenario.lowest),
                    text(scenario.low_date.to_string()).width(Length::FillPortion(2)),
                    amount(scenario.ending),
                    amount(scenario.change)
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            );
        }
        design::panel(
            "Compare scenarios",
            Some(
                design::glyph_button("target", "Savings goal calculator", false)
                    .on_press(Message::New("Savings goal seek"))
                    .into(),
            ),
            table,
        )
        .into()
    }
}
