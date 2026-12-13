use chrono::{Days, NaiveDate};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::Tree;
use iced::advanced::Widget;
use iced::gradient::Linear;
use iced::widget::{button, column, container, row, scrollable, text, tooltip, Space};
use iced::{
    color, mouse, Alignment, Background, Border, Color, Element, Gradient, Length, Point, Radians,
    Rectangle, Size, Theme,
};
use mizan_core::{balance, occurrences, report, summarize, Entry, Filter, Ledger, Totals};
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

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
                    .height(276),
                self.spending_card(ledger, &query, &totals, false)
                    .width(Length::FillPortion(41))
                    .height(276),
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
        let last_amount = running.last().copied().unwrap_or(0);
        let spark = column![
            text("Cumulative cash flow").size(13).color(p.muted),
            Element::new(CashTrend { values: running }),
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
                    text(self.money(last_amount)).size(13).color(p.ink)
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
            let raw_name = crate::reporting::dimension_value(ledger, "category", &c.row);
            let name = text(if expanded {
                raw_name
            } else {
                ui::truncate(&raw_name, 24)
            })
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
            let total = cells.iter().map(|cell| cell.amount.max(0)).sum::<i64>();
            let slices = if total == 0 {
                Vec::new()
            } else {
                cells
                    .iter()
                    .enumerate()
                    .filter(|(_, cell)| cell.amount > 0)
                    .map(|(i, cell)| (cell.amount as f32 / total as f32, colors[i % colors.len()]))
                    .collect()
            };
            content = content.push(
                column![
                    Element::new(DonutArt {
                        slices,
                        empty_color: color!(0xcbd5c9),
                    }),
                    text("Total spending")
                        .size(13)
                        .color(p.muted)
                        .width(Length::Fill)
                        .align_x(Alignment::Center),
                    text(self.money(totals.expense))
                        .size(14)
                        .font(ui::SEMIBOLD)
                        .wrapping(text::Wrapping::None)
                        .width(Length::Fill)
                        .align_x(Alignment::Center)
                ]
                .spacing(3)
                .align_x(Alignment::Center)
                .width(140),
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
                    .max_height(if expanded { 340 } else { 196 }),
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
                    text("ENTRY").size(12).color(p.muted).width(Length::Fill),
                    container(text("AMOUNT").size(12).color(p.muted)).align_right(164),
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
            let account_name = label_for(ledger, &entry.account);
            let meta = format!(
                "{} · {} · {}",
                entry.date.format("%b %-d"),
                ui::truncate(category_name, 22),
                ui::truncate(&account_name, 22),
            );
            list = list.push(ui::divider(p.border)).push(
                button(
                    row![
                        ui::badge(glyph, p),
                        column![
                            text(ui::truncate(&entry.name, 42))
                                .size(16)
                                .font(ui::SEMIBOLD),
                            text(meta).size(14).color(p.muted)
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        container(
                            text(self.money(activity_amount(entry)))
                                .size(16)
                                .font(ui::SEMIBOLD)
                                .wrapping(text::Wrapping::None),
                        )
                        .align_right(164),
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

struct DonutArt {
    slices: Vec<(f32, Color)>,
    empty_color: Color,
}

impl Widget<Message, Theme, iced::Renderer> for DonutArt {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(96.), Length::Fixed(96.))
    }

    fn layout(
        &self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fixed(96.),
            Length::Fixed(96.),
            Size::new(96., 96.),
        ))
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let side = bounds.width.min(bounds.height);
        if side <= 0. || !side.is_normal() {
            return;
        }
        let scale = side / 112.0;
        let center = bounds.center();
        let radius = 49.5 * scale;
        let stroke_width = 13.0 * scale;
        if self.slices.is_empty() {
            ui::quad_ring(renderer, center, radius, stroke_width, self.empty_color);
        } else {
            let mut angle = -FRAC_PI_2;
            for &(fraction, color) in &self.slices {
                let sweep = fraction * TAU;
                if sweep <= 1e-5 {
                    continue;
                }
                ui::quad_arc(renderer, center, radius, angle, angle + sweep, stroke_width, color);
                angle += sweep;
            }
        }
    }
}

struct CashTrend {
    values: Vec<i64>,
}

impl Widget<Message, Theme, iced::Renderer> for CashTrend {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(100.))
    }

    fn layout(
        &self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fill,
            Length::Fixed(100.),
            Size::new(limits.max().width.min(340.), 100.),
        ))
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let w = bounds.width;
        let h = bounds.height;
        if w <= 0. || h <= 0. || !w.is_normal() || !h.is_normal() || self.values.is_empty() {
            return;
        }
        let grid_color = Color {
            a: 0.16,
            ..color!(0x9fb0d2)
        };
        for ratio in [0.24_f32, 0.53, 0.83] {
            let y = bounds.y + h * ratio;
            ui::quad_rect(
                renderer,
                Rectangle::new(Point::new(bounds.x, y), Size::new(w, 1.0)),
                grid_color,
                Border::default(),
            );
        }
        let min = self.values.iter().copied().min().unwrap_or(0);
        let delta = self.values.iter().copied().max().unwrap_or(0) - min;
        let count = (self.values.len().saturating_sub(1)).max(1) as f32;
        let points: Vec<Point> = self
            .values
            .iter()
            .enumerate()
            .map(|(i, amount)| {
                let ratio = if delta == 0 {
                    0.45
                } else {
                    (amount - min) as f32 / delta as f32
                };
                Point::new(
                    bounds.x + i as f32 * w / count,
                    bounds.y + h * (0.83 - 0.68 * ratio),
                )
            })
            .collect();
        if points.len() >= 2 {
            let step = 2.0_f32;
            let strips = (w / step).ceil().max(1.0) as usize;
            let base_y = bounds.y + h;
            let fill_rgb = color!(0x7d96ff);
            for i in 0..strips {
                let x0 = bounds.x + i as f32 * step;
                let strip_w = (bounds.x + w - x0).min(step);
                if strip_w <= 0.0 {
                    continue;
                }
                let xc = x0 + strip_w * 0.5;
                let t = ((xc - bounds.x) / w).clamp(0.0, 1.0) * count;
                let idx = (t.floor() as usize).min(points.len() - 2);
                let frac = t - idx as f32;
                let y = points[idx].y + (points[idx + 1].y - points[idx].y) * frac;
                let strip_h = base_y - y;
                if strip_h > 0.5 {
                    let top_alpha = 0.22 * (strip_h / h).clamp(0.0, 1.0);
                    let gradient = Linear::new(Radians(PI))
                        .add_stop(0.0, Color { a: top_alpha, ..fill_rgb })
                        .add_stop(1.0, Color { a: 0.0, ..fill_rgb });
                    ui::quad_rect(
                        renderer,
                        Rectangle::new(Point::new(x0, y), Size::new(strip_w, strip_h)),
                        Background::Gradient(Gradient::Linear(gradient)),
                        Border::default(),
                    );
                }
            }
            for pair in points.windows(2) {
                ui::quad_segment(renderer, pair[0], pair[1], 1.8, color!(0x3c65f0));
            }
        }
    }
}
