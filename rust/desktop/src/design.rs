use iced::widget::{
    button, column, container, pick_list, row, svg, text, text_input, Button, Container, Text,
};
use iced::{color, Alignment, Border, Color, Element, Font, Length, Theme};

use crate::{icon_paths, Message};

pub const REGULAR: Font = Font::with_name("Source Sans 3");
pub const SEMIBOLD: Font = Font {
    weight: iced::font::Weight::Semibold,
    ..REGULAR
};
pub const BOLD: Font = Font {
    weight: iced::font::Weight::Bold,
    ..REGULAR
};
pub const FONTS: [&[u8]; 3] = [
    include_bytes!("../assets/source-sans-3-regular.ttf"),
    include_bytes!("../assets/source-sans-3-semibold.ttf"),
    include_bytes!("../assets/source-sans-3-bold.ttf"),
];

const ACTION_PADDING: [u16; 2] = [9, 13];

pub fn window_icon() -> Option<iced::window::Icon> {
    let mut decoder = png::Decoder::new(&include_bytes!("../assets/window-icon.png")[..]);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).ok()?;
    pixels.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::Rgb => pixels
            .chunks_exact(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        _ => return None,
    };
    iced::window::icon::from_rgba(rgba, info.width, info.height).ok()
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub rail: Color,
    pub paper: Color,
    pub ink: Color,
    pub muted: Color,
    pub border: Color,
    pub control_border: Color,
    pub accent: Color,
    pub tint: Color,
    pub selection: Color,
    pub danger: Color,
    pub fill: Color,
    pub fill_hovered: Color,
    pub fill_pressed: Color,
    pub rail_text: Color,
    pub rail_line: Color,
    pub rail_selected: Color,
}

pub const LIGHT: Palette = Palette {
    bg: color!(0xf3f6fb),
    rail: color!(0x121b2b),
    paper: color!(0xffffff),
    ink: color!(0x172238),
    muted: color!(0x536480),
    border: color!(0xd7e0ec),
    control_border: color!(0x798ba6),
    accent: color!(0x254bd6),
    fill: color!(0x254bd6),
    fill_hovered: color!(0x3155df),
    fill_pressed: color!(0x203bb0),
    tint: color!(0xe8eeff),
    selection: color!(0xb8caff),
    danger: color!(0xa3324b),
    rail_text: color!(0xb9c6dc),
    rail_line: color!(0x28364d),
    rail_selected: color!(0x243653),
};
pub const DARK: Palette = Palette {
    bg: color!(0x101825),
    rail: color!(0x0d1421),
    paper: color!(0x182233),
    ink: color!(0xf1f5fc),
    muted: color!(0xafbbd1),
    border: color!(0x35435b),
    control_border: color!(0x65748e),
    accent: color!(0x9bb2ff),
    fill: color!(0x3659dc),
    fill_hovered: color!(0x3f61e1),
    fill_pressed: color!(0x2947b7),
    tint: color!(0x243760),
    selection: color!(0x425992),
    danger: color!(0xff9fb2),
    rail_text: color!(0xb9c6dc),
    rail_line: color!(0x243047),
    rail_selected: color!(0x213251),
};

pub fn palette(theme: &Theme) -> Palette {
    if theme.palette().background == DARK.bg {
        DARK
    } else {
        LIGHT
    }
}

pub fn theme(p: Palette) -> Theme {
    Theme::custom(
        "Mizan".into(),
        iced::theme::Palette {
            background: p.bg,
            text: p.ink,
            primary: p.accent,
            success: p.accent,
            danger: p.danger,
        },
    )
}

pub fn icon<'a>(name: &str, size: f32, color: Color) -> svg::Svg<'a> {
    stroke_icon(name, size).style(move |_, _| svg::Style { color: Some(color) })
}

fn stroke_icon<'a>(name: &str, size: f32) -> svg::Svg<'a> {
    let path = icon_paths::path(name);
    let xml = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="{path}"/></svg>"#
    );
    svg(svg::Handle::from_memory(xml.into_bytes()))
        .width(size)
        .height(size)
}

pub fn badge<'a>(name: &str, p: Palette) -> Container<'a, Message> {
    container(icon(name, 17., p.accent))
        .center(34)
        .style(move |_| box_style(p.tint, Color::TRANSPARENT, 10.))
}

pub fn title<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> Text<'a> {
    text(label).size(36).font(BOLD).line_height(1.12)
}

pub fn section<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> Text<'a> {
    text(label).size(22).font(SEMIBOLD).line_height(1.2)
}

pub fn action_text<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> Text<'a> {
    text(label).size(15).font(SEMIBOLD).line_height(1.25)
}

pub fn box_style(fill: Color, border: Color, radius: f32) -> container::Style {
    let line = if border == Color::TRANSPARENT { 0. } else { 1. };
    container::Style::default().background(fill).border(Border {
        color: border,
        width: line,
        radius: radius.into(),
    })
}

pub fn panel_surface(theme: &Theme) -> container::Style {
    let colors = palette(theme);
    box_style(colors.paper, colors.border, 13.)
}

pub fn panel<'a>(
    label: &'a str,
    action: Option<Element<'a, Message>>,
    body: impl Into<Element<'a, Message>>,
) -> Container<'a, Message> {
    let mut header = row![section(label).width(Length::Fill)].align_y(Alignment::Center);
    if let Some(action) = action {
        header = header.push(action);
    }
    container(column![header, body.into()].spacing(13))
        .padding([18, 21])
        .width(Length::Fill)
        .style(panel_surface)
}

pub fn primary<'a>(content: impl Into<Element<'a, Message>>) -> Button<'a, Message> {
    button(content)
        .padding(ACTION_PADDING)
        .style(|theme, status| {
            let p = palette(theme);
            let fill = match status {
                button::Status::Hovered => p.fill_hovered,
                button::Status::Pressed => p.fill_pressed,
                button::Status::Disabled => p.tint,
                _ => p.fill,
            };
            button::Style {
                background: Some(fill.into()),
                text_color: if status == button::Status::Disabled {
                    p.muted
                } else {
                    Color::WHITE
                },
                border: Border {
                    radius: 9.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        })
}

pub fn secondary<'a>(content: impl Into<Element<'a, Message>>) -> Button<'a, Message> {
    button(content)
        .padding(ACTION_PADDING)
        .style(|theme, status| outline_style(theme, status, false))
}

fn outline_style(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let p = palette(theme);
    let fill = match status {
        button::Status::Hovered => p.tint,
        button::Status::Pressed => p.border,
        button::Status::Disabled => p.bg,
        button::Status::Active if selected => p.tint,
        button::Status::Active => p.paper,
    };
    let text_color = match status {
        button::Status::Disabled => p.muted,
        _ if selected => p.accent,
        _ => p.ink,
    };
    let border_color = match status {
        button::Status::Disabled => p.border,
        button::Status::Pressed => p.accent,
        _ if selected => p.accent,
        button::Status::Hovered => p.control_border,
        button::Status::Active => p.border,
    };
    button::Style {
        background: Some(fill.into()),
        text_color,
        border: Border {
            radius: 9.into(),
            color: border_color,
            width: if selected && status == button::Status::Hovered {
                2.
            } else {
                1.
            },
        },
        ..button::Style::default()
    }
}

pub fn glyph_label<'a>(name: &str, label: impl Into<String>) -> Element<'a, Message> {
    action_label(name, label, false)
}

pub fn primary_glyph<'a>(name: &str, label: impl Into<String>) -> Button<'a, Message> {
    primary(action_label(name, label, true))
}

fn action_label<'a>(name: &str, label: impl Into<String>, on_accent: bool) -> Element<'a, Message> {
    let label: String = label.into();
    let glyph = stroke_icon(name, 16.).style(move |theme, _| {
        let p = palette(theme);
        svg::Style {
            color: Some(if on_accent { Color::WHITE } else { p.accent }),
        }
    });
    row![glyph, action_text(label)]
        .spacing(7)
        .align_y(Alignment::Center)
        .into()
}

pub fn glyph_button<'a>(
    name: &str,
    label: impl Into<String>,
    selected: bool,
) -> Button<'a, Message> {
    secondary(glyph_label(name, label))
        .style(move |theme, status| outline_style(theme, status, selected))
}

pub fn text_action<'a>(name: &str, label: impl Into<String>) -> Button<'a, Message> {
    button(glyph_label(name, label))
        .padding([5, 7])
        .style(|theme, status| {
            let p = palette(theme);
            button::Style {
                background: match status {
                    button::Status::Hovered => Some(p.tint.into()),
                    button::Status::Pressed => Some(p.border.into()),
                    _ => None,
                },
                text_color: p.accent,
                border: iced::border::rounded(7),
                ..button::Style::default()
            }
        })
}

pub fn segment(label: &'static str, selected: bool, action: Message) -> Button<'static, Message> {
    button(container(action_text(label)).center_x(Length::Fill))
        .padding([9, 12])
        .width(Length::Fill)
        .style(move |theme, state| {
            let p = palette(theme);
            button::Style {
                background: match state {
                    button::Status::Pressed => Some(p.border.into()),
                    _ if selected || state == button::Status::Hovered => Some(p.tint.into()),
                    _ => None,
                },
                text_color: if selected { p.accent } else { p.muted },
                border: if selected {
                    iced::border::rounded(7).color(p.accent).width(1.)
                } else {
                    iced::border::rounded(7)
                },
                ..button::Style::default()
            }
        })
        .on_press(action)
}

pub fn link<'a>(label: &'a str, action: Message) -> Element<'a, Message> {
    button(action_text(label))
        .padding(3)
        .style(|theme, status| {
            let p = palette(theme);
            button::Style {
                background: match status {
                    button::Status::Hovered => Some(p.tint.into()),
                    button::Status::Pressed => Some(p.border.into()),
                    _ => None,
                },
                text_color: p.accent,
                border: Border {
                    radius: 6.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        })
        .on_press(action)
        .into()
}

pub fn nav<'a>(
    label: &'a str,
    glyph: &str,
    selected: bool,
    action: Message,
    p: Palette,
) -> Button<'a, Message> {
    let font = if selected { BOLD } else { SEMIBOLD };
    let color = if selected { Color::WHITE } else { p.rail_text };
    button(
        row![
            icon(glyph, 18., color),
            text(label).font(font).size(16).line_height(1.2)
        ]
        .spacing(11)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([9, 11])
    .style(move |_, status| button::Style {
        background: match status {
            button::Status::Pressed => Some(p.rail_line.into()),
            _ if selected || status == button::Status::Hovered => Some(p.rail_selected.into()),
            _ => None,
        },
        text_color: color,
        border: Border {
            radius: 9.into(),
            ..Border::default()
        },
        ..button::Style::default()
    })
    .on_press(action)
}

pub fn field(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let p = palette(theme);
    let mut style = text_input::default(theme, status);
    let disabled = status == text_input::Status::Disabled;
    style.background = (if disabled { p.bg } else { p.paper }).into();
    style.border = Border {
        radius: 9.into(),
        color: match status {
            text_input::Status::Focused | text_input::Status::Hovered => p.accent,
            text_input::Status::Disabled => p.border,
            text_input::Status::Active => p.control_border,
        },
        width: if status == text_input::Status::Focused {
            2.
        } else {
            1.
        },
    };
    style.icon = p.muted;
    style.placeholder = p.muted;
    style.value = if disabled { p.muted } else { p.ink };
    style.selection = p.selection;
    style
}

pub fn select(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let p = palette(theme);
    let active = status == pick_list::Status::Active;
    let opened = status == pick_list::Status::Opened;
    pick_list::Style {
        background: (if active { p.paper } else { p.tint }).into(),
        text_color: p.ink,
        handle_color: if active { p.muted } else { p.accent },
        placeholder_color: p.muted,
        border: Border {
            radius: 9.into(),
            color: if active { p.control_border } else { p.accent },
            width: if opened { 2. } else { 1. },
        },
    }
}

pub fn divider<'a>(color: Color) -> Element<'a, Message> {
    container(iced::widget::Space::with_height(1))
        .width(Length::Fill)
        .style(move |_| box_style(color, Color::TRANSPARENT, 0.))
        .into()
}
