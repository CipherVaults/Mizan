use chrono::{Days, NaiveDate};
use iced::widget::{button, column, container, row, scrollable, svg, text, tooltip, Space};
use iced::{color, Alignment, Color, ContentFit, Element, Length};
use mizan_core::{balance, occurrences, report, summarize, Entry, Filter, Ledger, Totals};
use std::collections::BTreeMap;

use crate::{
    account_kind_label, activity_amount, design as ui, label_for, today, App, Message, Page,
};

impl App {
    pub fn overview<'a>(&'a self, ledger: &'a Ledger, insights: bool) -> Element<'a, Message> {
        let p = self.palette();
        let (from, through) = self.period_bounds();
        let query = Filter {
            from: Some(from),
            through: Some(through),
            ..Filter::default()
        };
        let totals = summarize(ledger, &query);
        let mut entries: Vec<_> = ledger
            .transactions
            .iter()
            .filter(|entry| (from..=through).contains(&entry.date))
            .collect();
        entries.sort_by_key(|entry| std::cmp::Reverse((entry.date, entry.created)));
        let caption = if ledger.settings.start_day == 1 {
            from.format("%B %Y").to_string()
        } else {
            format!("{} – {}", from.format("%b %-d"), through.format("%b %-d"))
        };
        let hint = |control, label| {
            tooltip(control, text(label).size(14), tooltip::Position::Bottom)
                .padding(7)
                .style(ui::panel_surface)
        };
        let date_control = container(
            row![
                hint(
                    button(ui::icon("left", 17., p.muted))
                        .padding(8)
                        .style(button::text)
                        .on_press(Message::Period(-1)),
                    "Previous period",
                ),
                text(caption).font(ui::SEMIBOLD).size(15),
                hint(
                    button(ui::icon("right", 17., p.muted))
                        .padding(8)
                        .style(button::text)
                        .on_press(Message::Period(1)),
                    "Next period",
                ),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding([3, 4])
        .style(move |_| ui::box_style(p.paper, p.border, 11.));
        let tools = row![
            date_control,
            hint(
                ui::secondary(ui::icon(
                    if ledger.settings.hide {
                        "eye-off"
                    } else {
                        "eye"
                    },
                    17.,
                    p.ink,
                ))
                .on_press(Message::ToggleHide),
                if ledger.settings.hide {
                    "Show amounts"
                } else {
                    "Hide amounts"
                },
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        let title = if insights {
            Page::Insights.label()
        } else {
            Page::Overview.label()
        };
        let mut page = column![
            row![ui::title(title).width(Length::Fill), tools]
                .spacing(12)
                .align_y(Alignment::Center),
            self.period_summary(&totals),
        ]
        .spacing(17);
        if insights {
            return page
                .push(self.cash_trend_panel(ledger, &entries, from, through))
                .push(self.spending_card(ledger, &query, &totals, true))
                .push(ui::panel(
                    "Period review",
                    Some(ui::link("Edit note", Message::New("Review note"))),
                    text(
                        ledger
                            .notes
                            .get(&from.format("%Y-%m").to_string())
                            .map_or("Keep a note about anything unusual this period.", |note| {
                                note.as_str()
                            }),
                    )
                    .color(p.muted),
                ))
                .into();
        }
        page = page.push(
            row![
                self.cash_trend_panel(ledger, &entries, from, through)
                    .width(Length::FillPortion(59))
                    .height(254),
                self.spending_card(ledger, &query, &totals, false)
                    .width(Length::FillPortion(41))
                    .height(254),
            ]
            .spacing(16),
        );
        page.push(
            row![
                self.recent_card(ledger, &entries)
                    .width(Length::FillPortion(59)),
                self.account_card(ledger).width(Length::FillPortion(41)),
            ]
            .spacing(16),
        )
        .push(
            row![
                self.upcoming_card(ledger),
                self.budget_card(ledger, &totals)
            ]
            .spacing(16),
        )
        .into()
    }

    fn period_summary(&self, totals: &Totals) -> iced::widget::Container<'_, Message> {
        let p = self.palette();
        let stat = |label, amount, kind, color, detail| {
            button(
                column![
                    text(label).size(15).color(p.muted),
                    text(self.money(amount))
                        .size(29)
                        .font(ui::BOLD)
                        .color(color),
                    text(detail).size(13).color(p.muted)
                ]
                .spacing(3),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(button::text)
            .on_press(Message::OverviewDrill(kind, String::new()))
        };
        container(
            row![
                stat(
                    "Net cash flow",
                    totals.net,
                    "cashflow",
                    p.accent,
                    "Income less spending"
                ),
                stat(
                    "Income",
                    totals.income,
                    "income",
                    if p.bg == ui::DARK.bg {
                        color!(0x78dbb8)
                    } else {
                        color!(0x06775c)
                    },
                    "Posted income"
                ),
                stat(
                    "Spending",
                    totals.expense,
                    "spending",
                    p.ink,
                    "Expenses less refunds"
                ),
            ]
            .spacing(12),
        )
        .width(Length::Fill)
        .padding([10, 12])
        .style(ui::panel_surface)
    }

    fn cash_trend_panel<'a>(
        &self,
        ledger: &Ledger,
        entries: &[&Entry],
        from: NaiveDate,
        through: NaiveDate,
    ) -> iced::widget::Container<'a, Message> {
        let p = self.palette();
        let mut daily = BTreeMap::<NaiveDate, i64>::new();
        for entry in entries.iter().filter(|e| e.kind != "transfer") {
            *daily.entry(entry.date).or_default() += activity_amount(entry);
        }
        let end = entries
            .first()
            .map_or(today(), |entry| entry.date.max(today()))
            .clamp(from, through);
        let mut running = vec![0_i64];
        for offset in 0..=(end - from).num_days() {
            let date = from + Days::new(offset as u64);
            let sum = running.last().copied().unwrap_or(0) + daily.get(&date).copied().unwrap_or(0);
            running.push(sum);
        }
        if ledger.settings.hide {
            running.fill(0);
        }
        let spark = column![
            text("Cumulative cash flow").size(13).color(p.muted),
            svg(svg::Handle::from_memory(cash_trend(&running).into_bytes()))
                .width(Length::Fill)
                .height(100)
                .content_fit(ContentFit::Fill),
            row![
                column![
                    text(from.format("%b %-d").to_string())
                        .size(13)
                        .color(p.muted),
                    text(self.money(0)).size(13).color(p.ink)
                ],
                Space::with_width(Length::Fill),
                column![
                    text(end.format("%b %-d").to_string())
                        .size(13)
                        .color(p.muted),
                    text(self.money(running.last().copied().unwrap_or(0)))
                        .size(13)
                        .color(p.ink)
                ]
                .align_x(Alignment::End),
            ],
        ]
        .spacing(7)
        .width(Length::Fill);
        ui::panel(
            "Cash flow",
            Some(ui::link("Open reports", Message::Go(Page::Reports))),
            spark,
        )
    }

    fn spending_card<'a>(
        &self,
        ledger: &Ledger,
        query: &Filter,
        totals: &Totals,
        expanded: bool,
    ) -> iced::widget::Container<'a, Message> {
        let p = self.palette();
        let mut cells =
            report(ledger, query, "spending", "category", "", today()).unwrap_or_default();
        cells.retain(|cell| cell.amount != 0);
        cells.sort_by_key(|c| std::cmp::Reverse(c.amount));
        let jump = if expanded {
            Some(ui::link("Open reports", Message::Go(Page::Reports)))
        } else {
            Some(ui::link("View insights", Message::Go(Page::Insights)))
        };
        if cells.is_empty() {
            return ui::panel(
                "Spending by category",
                jump,
                text("No net spending for this period.")
                    .color(p.muted)
                    .size(15),
            );
        }
        let show_ring = !ledger.settings.hide && cells.iter().all(|cell| cell.amount > 0);
        let mut legend = column![].width(Length::Fill).spacing(4);
        let colors = [
            color!(0x39776b),
            color!(0xdc9a63),
            color!(0xb48ba4),
            color!(0x82a6bc),
            color!(0xa7a875),
        ];
        for (i, c) in cells.iter().enumerate() {
            let color = if show_ring {
                colors[i % colors.len()]
            } else {
                p.border
            };
            let dot = container(Space::new(8, 8))
                .style(move |_| ui::box_style(color, Color::TRANSPARENT, 4.));
            let name = text(crate::reporting::dimension_value(
                ledger, "category", &c.row,
            ))
            .size(14)
            .color(p.muted)
            .width(Length::Fill);
            let amount = text(self.money(c.amount)).font(ui::SEMIBOLD).size(14);
            let details: Element<'a, Message> = if expanded || !show_ring {
                row![name, amount]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .into()
            } else {
                column![name, amount].spacing(2).into()
            };
            legend = legend.push(
                button(row![dot, details].spacing(8).align_y(Alignment::Center))
                    .padding([4, 6])
                    .style(button::text)
                    .width(Length::Fill)
                    .on_press(Message::OverviewDrill("spending", c.row.clone())),
            );
        }
        let legend = scrollable(container(legend).padding(iced::Padding::ZERO.right(9)))
            .height(Length::Shrink)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ));
        let mut content = row![].spacing(12).align_y(Alignment::Center);
        if show_ring {
            let ring = donut_art(&cells, &colors);
            content = content.push(
                column![
                    svg(svg::Handle::from_memory(ring.into_bytes()))
                        .width(96)
                        .height(96),
                    text("Total spending").size(13).color(p.muted),
                    text(self.money(totals.expense))
                        .size(15)
                        .font(ui::SEMIBOLD)
                        .align_x(Alignment::Center)
                ]
                .spacing(3)
                .align_x(Alignment::Center)
                .width(110),
            );
        }
        ui::panel(
            if expanded {
                "Spending by category"
            } else {
                "Spending"
            },
            jump,
            content.push(
                container(legend)
                    .width(Length::Fill)
                    .max_height(if expanded { 340 } else { 177 }),
            ),
        )
    }

    fn account_card<'a>(&self, ledger: &'a Ledger) -> iced::widget::Container<'a, Message> {
        let p = self.palette();
        let mut items = column![].spacing(2);
        if ledger.accounts.is_empty() {
            items = items.push(text("Add an account to track balances here.").color(p.muted));
        }
        for (index, account) in ledger.accounts.iter().take(3).enumerate() {
            if index != 0 {
                items = items.push(ui::divider(p.border));
            }
            let account_type = account_kind_label(&account.kind);
            items = items.push(
                button(
                    row![
                        ui::badge(
                            if account.kind == "card" {
                                "card"
                            } else {
                                "wallet"
                            },
                            p
                        ),
                        column![
                            text(&account.name).font(ui::SEMIBOLD).size(16),
                            text(account_type).color(p.muted).size(14)
                        ]
                        .width(Length::Fill),
                        text(self.money(balance(ledger, &account.id, None)))
                            .font(ui::SEMIBOLD)
                            .size(16),
                    ]
                    .spacing(11)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([7, 0])
                .style(button::text)
                .on_press(Message::OverviewDrill("account", account.id.clone())),
            );
        }
        ui::panel(
            "Accounts",
            Some(ui::link("All accounts", Message::Go(Page::Accounts))),
            items,
        )
    }

    fn upcoming_card<'a>(&self, ledger: &'a Ledger) -> iced::widget::Container<'a, Message> {
        let p = self.palette();
        let start = today();
        let end = start + Days::new(14);
        let mut unpaid = Vec::new();
        for bill in &ledger.bills {
            for date in occurrences(bill.start, &bill.interval, start, end) {
                if !ledger.transactions.iter().any(|entry| {
                    entry.bill_id.as_deref() == Some(&bill.id) && entry.due == Some(date)
                }) {
                    unpaid.push((date, bill));
                }
            }
        }
        unpaid.sort_by_key(|(date, _)| *date);
        let mut rows = column![].spacing(9);
        if unpaid.is_empty() {
            rows = rows.push(text("Nothing due in the next two weeks.").color(p.muted));
        }
        for (date, bill) in unpaid.into_iter().take(3) {
            rows = rows.push(
                row![
                    ui::badge(
                        if bill.kind == "paycheck" {
                            "wallet"
                        } else {
                            "clock"
                        },
                        p
                    ),
                    column![
                        text(&bill.name).font(ui::SEMIBOLD),
                        text(date.format("%b %-d").to_string())
                            .size(14)
                            .color(p.muted)
                    ]
                    .width(Length::Fill),
                    text(self.money(bill.amount)).font(ui::SEMIBOLD),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            );
        }
        ui::panel(
            "Upcoming bills and income",
            Some(ui::link("Open plan", Message::Go(Page::Plan))),
            rows,
        )
    }

    fn budget_card<'a>(
        &self,
        ledger: &Ledger,
        totals: &Totals,
    ) -> iced::widget::Container<'a, Message> {
        let p = self.palette();
        let mut rows = column![].spacing(11);
        if ledger.budgets.is_empty() {
            rows = rows.push(text("Set a spending limit to see what’s left.").color(p.muted));
        }
        for budget in ledger.budgets.iter().take(3) {
            let label = if budget.category.is_empty() {
                "Overall spending".to_owned()
            } else {
                label_for(ledger, &budget.category)
            };
            let spent = if budget.category.is_empty() {
                totals.expense
            } else {
                totals
                    .categories
                    .get(&budget.category)
                    .copied()
                    .unwrap_or(0)
            };
            rows = rows.push(
                row![
                    text(label).font(ui::SEMIBOLD).width(Length::Fill),
                    text(if spent > budget.amount {
                        format!("{} over", self.money(spent - budget.amount))
                    } else {
                        format!("{} left", self.money(budget.amount - spent))
                    })
                    .font(ui::SEMIBOLD)
                    .color(p.muted),
                ]
                .spacing(8),
            );
        }
        ui::panel(
            "Budget watch",
            Some(ui::link("Budgets", Message::Go(Page::Plan))),
            rows,
        )
    }

    fn recent_card<'a>(
        &self,
        ledger: &'a Ledger,
        entries: &[&'a Entry],
    ) -> iced::widget::Container<'a, Message> {
        let p = self.palette();
        let mut list = column![];
        if entries.is_empty() {
            list = list.push(text("No entries for this period.").size(15).color(p.muted));
        } else {
            list = list.push(
                row![
                    Space::with_width(34),
                    text("ENTRY")
                        .size(12)
                        .color(p.muted)
                        .width(Length::FillPortion(34)),
                    text("CATEGORY")
                        .size(12)
                        .color(p.muted)
                        .width(Length::FillPortion(19)),
                    text("ACCOUNT")
                        .size(12)
                        .color(p.muted)
                        .width(Length::FillPortion(21)),
                    container(text("AMOUNT").size(12).color(p.muted))
                        .align_right(Length::FillPortion(26)),
                ]
                .spacing(11)
                .padding([4, 0]),
            );
        }
        for entry in entries.iter().take(5) {
            let category = ledger
                .categories
                .iter()
                .find(|cat| Some(cat.id.as_str()) == entry.category.as_deref());
            let (glyph, category_name) = match entry.kind.as_str() {
                "refund" => ("refund", "Refund"),
                "transfer" => ("transfer", "Transfer"),
                _ => category.map_or(("grid", "Uncategorized"), |c| {
                    (c.icon.as_str(), c.name.as_str())
                }),
            };
            list = list.push(ui::divider(p.border)).push(
                button(
                    row![
                        ui::badge(glyph, p),
                        column![
                            text(&entry.name).size(16).font(ui::SEMIBOLD),
                            text(entry.date.format("%b %-d").to_string())
                                .size(14)
                                .color(p.muted)
                        ]
                        .width(Length::FillPortion(34)),
                        text(category_name)
                            .size(14)
                            .color(p.muted)
                            .width(Length::FillPortion(19)),
                        text(label_for(ledger, &entry.account))
                            .size(14)
                            .color(p.muted)
                            .width(Length::FillPortion(21)),
                        container(
                            text(self.money(activity_amount(entry)))
                                .size(16)
                                .font(ui::SEMIBOLD),
                        )
                        .align_right(Length::FillPortion(26)),
                    ]
                    .spacing(11)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 0])
                .style(button::text)
                .on_press(Message::EditEntry(entry.id.clone())),
            );
        }
        ui::panel(
            "Recent activity",
            Some(ui::link("All activity", Message::Go(Page::Transactions))),
            list,
        )
        .padding([12, 0])
        .style(|theme| {
            let palette = ui::palette(theme);
            ui::box_style(palette.bg, Color::TRANSPARENT, 0.)
        })
    }
}

fn donut_art(cells: &[mizan_core::Cell], colors: &[Color]) -> String {
    use std::fmt::Write;

    let radius = 49.5;
    let circumference = std::f64::consts::TAU * radius;
    let mut out = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 112 112"><g fill="none" stroke-width="13">"#,
    );
    let mut offset = 0.;
    let total = cells.iter().map(|cell| cell.amount.max(0)).sum::<i64>();
    if total == 0 {
        out.push_str(r##"<circle cx="56" cy="56" r="49.5" stroke="#cbd5c9"/>"##);
    } else {
        for (i, cell) in cells.iter().enumerate().filter(|(_, cell)| cell.amount > 0) {
            let length = cell.amount as f64 / total as f64 * circumference;
            let [r, g, b, _] = colors[i % colors.len()].into_rgba8();
            let _ = write!(
                out,
                r##"<circle cx="56" cy="56" r="{radius}" stroke="#{r:02x}{g:02x}{b:02x}" stroke-dasharray="{length} {circumference}" stroke-dashoffset="{}" transform="rotate(-90 56 56)"/>"##,
                -offset
            );
            offset += length;
        }
    }
    out.push_str("</g></svg>");
    out
}

fn cash_trend(values: &[i64]) -> String {
    let min = values.iter().copied().min().unwrap_or(0);
    let delta = values.iter().copied().max().unwrap_or(0) - min;
    let points: Vec<_> = values
        .iter()
        .enumerate()
        .map(|(i, amount)| {
            let ratio = if delta == 0 {
                0.45
            } else {
                (amount - min) as f32 / delta as f32
            };
            format!(
                "{:.2},{:.2}",
                i as f32 * 340. / (values.len() - 1).max(1) as f32,
                83. - 68. * ratio
            )
        })
        .collect();
    let points = points.join(" ");
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="340" height="100" viewBox="0 0 340 100" preserveAspectRatio="none">
        <defs><linearGradient id="fill" x2="0" y2="1"><stop stop-color="#7d96ff" stop-opacity=".22"/><stop offset="1" stop-color="#7d96ff" stop-opacity="0"/></linearGradient></defs>
        <path d="M0 24h340M0 53h340M0 83h340" fill="none" stroke="#9fb0d2" opacity=".16"/>
        <polygon points="0,100 {points} 340,100" fill="url(#fill)"/>
        <polyline points="{points}" fill="none" stroke="#3c65f0" stroke-width="1.8" stroke-linejoin="round"/>
    </svg>"##
    )
}
