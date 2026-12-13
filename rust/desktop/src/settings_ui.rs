use iced::widget::{checkbox, column, row, text, Space};
use iced::{Alignment, Element, Length};
use mizan_core::Ledger;

use crate::{design, label_for, App, Message};

impl App {
    pub(super) fn settings<'a>(&'a self, ledger: &'a Ledger) -> Element<'a, Message> {
        let palette = self.palette();
        let dark = ledger.settings.theme == "dark";
        let appearance = design::panel(
            "Appearance",
            None,
            column![
                row![
                    design::glyph_button("sun", "Light", !dark)
                        .on_press(Message::Settings("theme", "light".into())),
                    design::glyph_button("moon", "Dark", dark)
                        .on_press(Message::Settings("theme", "dark".into())),
                ]
                .spacing(8),
                checkbox("Hide amounts", ledger.settings.hide)
                    .on_toggle(|hide| Message::Settings("hide", hide.to_string())),
            ]
            .spacing(14),
        );
        let backups = design::panel(
            "Data and backups",
            None,
            column![
                row![
                    design::glyph_button("lock", "Encrypted backup", false)
                        .on_press(Message::New("Encrypted backup")),
                    design::glyph_button("download", "Unencrypted backup", false)
                        .on_press(Message::Write("Plain")),
                    design::glyph_button("upload", "Restore backup", false)
                        .on_press(Message::OpenFile("Restore backup")),
                    design::glyph_button("merge", "Merge backup", false)
                        .on_press(Message::OpenFile("Merge backup")),
                ]
                .spacing(8)
                .wrap(),
                text("Restore replaces your ledger. Merge lets you review additions and conflicts first.")
                    .size(15)
                    .color(palette.muted),
            ]
            .spacing(10),
        );

        let mut rules = column![row![
            design::action_text("Category rules").width(Length::Fill),
            design::text_action("plus", "Add category rule").on_press(Message::New("Import rule")),
        ]
        .spacing(8)
        .align_y(Alignment::Center)]
        .spacing(8);
        if ledger.rules.is_empty() {
            rules = rules.push(
                text("Add a rule to suggest a category when a statement description matches.")
                    .size(15)
                    .color(palette.muted),
            );
        }
        for rule in &ledger.rules {
            rules = rules.push(
                row![
                    text(&rule.contains)
                        .font(design::SEMIBOLD)
                        .width(Length::Fill),
                    text(label_for(ledger, &rule.category))
                        .color(palette.muted)
                        .width(Length::Fill),
                    design::text_action("trash", "Remove")
                        .on_press(Message::Delete("rules", rule.id.clone())),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            );
        }
        let statements = design::panel(
            "Statement import",
            Some(
                design::glyph_button("upload", "Import CSV or Excel statement", false)
                    .on_press(Message::OpenFile("Statement"))
                    .into(),
            ),
            rules,
        );
        let links = design::panel(
            "Local links",
            Some(
                design::glyph_button("link", "Open link", false)
                    .on_press(Message::New("Open link"))
                    .into(),
            ),
            text("Paste a report or entry link copied on this computer.")
                .size(15)
                .color(palette.muted),
        );

        let mut categories = column![].spacing(6);
        if ledger.categories.is_empty() {
            categories = categories.push(
                text("Add a category to group income or expenses.")
                    .size(15)
                    .color(palette.muted),
            );
        }
        for (index, category) in ledger.categories.iter().enumerate() {
            if index > 0 {
                categories = categories.push(design::divider(palette.border));
            }
            let status = match (category.kind.as_str(), category.archived) {
                ("income", false) => "Income",
                ("income", true) => "Income · Archived",
                (_, false) => "Expense",
                (_, true) => "Expense · Archived",
            };
            let move_category = |icon, label, direction, enabled| -> Element<'a, Message> {
                if enabled {
                    design::text_action(icon, label)
                        .width(116)
                        .on_press(Message::MoveCategory(category.id.clone(), direction))
                        .into()
                } else {
                    Space::with_width(116).into()
                }
            };
            categories = categories.push(
                row![
                    design::badge(&category.icon, palette),
                    column![
                        text(&category.name).font(design::SEMIBOLD),
                        text(status).size(14).color(palette.muted),
                    ]
                    .spacing(1)
                    .width(Length::Fill),
                    design::text_action("edit", "Edit")
                        .on_press(Message::EditCategory(category.id.clone())),
                    move_category("up", "Move up", -1, index > 0),
                    move_category("down", "Move down", 1, index + 1 < ledger.categories.len()),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
        }
        let categories = design::panel(
            "Categories",
            Some(
                design::glyph_button("plus", "Add category", false)
                    .on_press(Message::New("Category"))
                    .into(),
            ),
            categories,
        );

        let mut favorites = column![].spacing(6);
        if ledger.favorites.is_empty() {
            favorites = favorites.push(
                text("Save an entry as a favorite to use it again.")
                    .size(15)
                    .color(palette.muted),
            );
        }
        for (index, favorite) in ledger.favorites.iter().enumerate() {
            if index > 0 {
                favorites = favorites.push(design::divider(palette.border));
            }
            favorites = favorites.push(
                row![
                    design::icon("bookmark", 16., palette.muted),
                    text(&favorite.name)
                        .font(design::SEMIBOLD)
                        .width(Length::Fill),
                    design::text_action("right", "Use favorite")
                        .on_press(Message::Favorite(favorite.id.clone())),
                    design::text_action("trash", "Remove")
                        .on_press(Message::Delete("favorites", favorite.id.clone())),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
        }
        let favorites = design::panel("Favorites", None, favorites);

        let mut about = row![design::glyph_button("download", "Check for updates", false)
            .on_press(Message::OpenReleases),]
        .spacing(8);
        if self.personal.is_none() {
            about = about.push(
                design::glyph_button("activity", "Open sample ledger", false)
                    .on_press(Message::OpenSample),
            );
        }
        let about = design::panel(
            "About",
            None,
            column![
                text(concat!("Mizan ", env!("CARGO_PKG_VERSION"))).font(design::SEMIBOLD),
                text("Local-first personal finance for Windows. Ledger data stays on this device.")
                    .size(15)
                    .color(palette.muted),
                text("Published by CipherVaults. Credits to Mohamed Sayed.")
                    .size(15)
                    .color(palette.muted),
                about.wrap(),
            ]
            .spacing(8),
        );

        column![
            design::title("Settings"),
            row![appearance, self.lock_section()].spacing(14),
            backups,
            statements,
            links,
            categories,
            favorites,
            about,
        ]
        .spacing(14)
        .into()
    }
}
