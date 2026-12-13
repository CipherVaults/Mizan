use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{self, tree, Tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::event::{self, Event};
use iced::mouse;
use iced::widget::{
    button, column, container, pick_list, row, text, text_input, Button, Container, Text,
};
use iced::{
    color, Alignment, Background, Border, Color, Element, Font, Length, Point, Rectangle, Shadow,
    Size, Theme, Vector,
};
use std::f64::consts::{FRAC_PI_2, TAU};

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

#[derive(Debug, Clone, Copy)]
enum IconColor {
    Fixed(Color),
    Accent,
    OnAccent,
}

struct IconWidget {
    path: &'static str,
    size: f32,
    color: IconColor,
}

impl Widget<Message, Theme, iced::Renderer> for IconWidget {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn layout(
        &self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fixed(self.size),
            Length::Fixed(self.size),
            Size::new(self.size, self.size),
        ))
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let side = bounds.width.min(bounds.height);
        if side <= 0.0 || !side.is_normal() {
            return;
        }
        let scale = side / 24.0;
        let origin = Point::new(
            bounds.x + (bounds.width - side) * 0.5,
            bounds.y + (bounds.height - side) * 0.5,
        );
        let color = match self.color {
            IconColor::Fixed(color) => color,
            IconColor::Accent => palette(theme).accent,
            IconColor::OnAccent => Color::WHITE,
        };
        let stroke_w = (1.65 * scale).max(1.0);
        let commands = parse_svg_path(self.path).unwrap_or_default();
        let map = |pt: Point| Point::new(origin.x + pt.x * scale, origin.y + pt.y * scale);
        for (a, b) in flatten_svg_commands(&commands) {
            quad_segment(renderer, map(a), map(b), stroke_w, color);
        }
    }
}

pub fn icon<'a>(name: &str, size: f32, color: Color) -> Element<'a, Message> {
    Element::new(IconWidget {
        path: icon_paths::path(name),
        size,
        color: IconColor::Fixed(color),
    })
}

fn themed_icon<'a>(name: &str, size: f32, on_accent: bool) -> Element<'a, Message> {
    Element::new(IconWidget {
        path: icon_paths::path(name),
        size,
        color: if on_accent {
            IconColor::OnAccent
        } else {
            IconColor::Accent
        },
    })
}

pub(crate) fn quad_rect(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    background: impl Into<Background>,
    border: Border,
) {
    if bounds.width <= 0.0
        || bounds.height <= 0.0
        || !bounds.width.is_normal()
        || !bounds.height.is_normal()
        || !bounds.x.is_finite()
        || !bounds.y.is_finite()
    {
        return;
    }
    renderer.fill_quad(
        Quad {
            bounds,
            border,
            shadow: Shadow::default(),
        },
        background,
    );
}

pub(crate) fn quad_circle(
    renderer: &mut iced::Renderer,
    center: Point,
    diameter: f32,
    color: Color,
) {
    if diameter <= 0.0
        || !diameter.is_normal()
        || !center.x.is_finite()
        || !center.y.is_finite()
    {
        return;
    }
    let radius = diameter * 0.5;
    quad_rect(
        renderer,
        Rectangle::new(
            Point::new(center.x - radius, center.y - radius),
            Size::new(diameter, diameter),
        ),
        color,
        Border {
            radius: radius.into(),
            ..Border::default()
        },
    );
}

pub(crate) fn quad_ring(
    renderer: &mut iced::Renderer,
    center: Point,
    radius: f32,
    thickness: f32,
    color: Color,
) {
    if radius <= 0.0 || thickness <= 0.0 || !radius.is_normal() || !thickness.is_normal() {
        return;
    }
    let diameter = 2.0 * radius + thickness;
    let outer_radius = diameter * 0.5;
    quad_rect(
        renderer,
        Rectangle::new(
            Point::new(center.x - outer_radius, center.y - outer_radius),
            Size::new(diameter, diameter),
        ),
        Color::TRANSPARENT,
        Border {
            color,
            width: thickness.min(outer_radius),
            radius: outer_radius.into(),
        },
    );
}

pub(crate) fn quad_segment(
    renderer: &mut iced::Renderer,
    from: Point,
    to: Point,
    width: f32,
    color: Color,
) {
    if width <= 0.0 || !width.is_normal() {
        return;
    }
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let len = dx.hypot(dy);
    let radius = width * 0.5;
    if len <= 1e-2 {
        quad_circle(renderer, from, width, color);
        return;
    }
    if dy.abs() <= 1e-3 {
        let min_x = from.x.min(to.x) - radius;
        quad_rect(
            renderer,
            Rectangle::new(Point::new(min_x, from.y - radius), Size::new(len + width, width)),
            color,
            Border {
                radius: radius.into(),
                ..Border::default()
            },
        );
        return;
    }
    if dx.abs() <= 1e-3 {
        let min_y = from.y.min(to.y) - radius;
        quad_rect(
            renderer,
            Rectangle::new(Point::new(from.x - radius, min_y), Size::new(width, len + width)),
            color,
            Border {
                radius: radius.into(),
                ..Border::default()
            },
        );
        return;
    }
    let step = (width * 0.35).clamp(0.45, 1.25);
    let steps = (len / step).ceil().max(1.0) as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        quad_circle(
            renderer,
            Point::new(from.x + dx * t, from.y + dy * t),
            width,
            color,
        );
    }
}

pub(crate) fn quad_arc(
    renderer: &mut iced::Renderer,
    center: Point,
    radius: f32,
    start: f32,
    end: f32,
    thickness: f32,
    color: Color,
) {
    let sweep = end - start;
    if sweep <= 1e-5 || radius <= 0.0 || thickness <= 0.0 {
        return;
    }
    if sweep >= std::f32::consts::TAU - 1e-4 {
        quad_ring(renderer, center, radius, thickness, color);
        return;
    }
    let layers = (thickness / 5.0).ceil().clamp(2.0, 5.0) as usize;
    let layer_w = thickness / layers as f32;
    let dot_d = layer_w + 1.0;
    let inner = (radius - thickness * 0.5).max(0.5);
    for layer in 0..layers {
        let r = inner + (layer as f32 + 0.5) * layer_w;
        let inset = (dot_d * 0.5 / r).min(sweep * 0.5);
        let a0 = start + inset;
        let a1 = end - inset;
        if a1 <= a0 + 1e-4 {
            let mid = (start + end) * 0.5;
            let d = (sweep * r).clamp(1.5, dot_d);
            quad_circle(
                renderer,
                Point::new(center.x + r * mid.cos(), center.y + r * mid.sin()),
                d,
                color,
            );
        } else {
            let arc_len = (a1 - a0) * r;
            let step = (dot_d * 0.35).clamp(0.75, 1.8);
            let steps = (arc_len / step).ceil().max(1.0) as usize;
            for i in 0..=steps {
                let a = a0 + (a1 - a0) * (i as f32 / steps as f32);
                quad_circle(
                    renderer,
                    Point::new(center.x + r * a.cos(), center.y + r * a.sin()),
                    dot_d,
                    color,
                );
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PathCommand {
    MoveTo(Point),
    LineTo(Point),
    CubicTo(Point, Point, Point),
    QuadTo(Point, Point),
    Close,
}

fn flatten_svg_commands(commands: &[PathCommand]) -> Vec<(Point, Point)> {
    let mut segments = Vec::new();
    let mut current = Point::ORIGIN;
    let mut start = Point::ORIGIN;
    for &command in commands {
        match command {
            PathCommand::MoveTo(pt) => {
                current = pt;
                start = pt;
            }
            PathCommand::LineTo(pt) => {
                segments.push((current, pt));
                current = pt;
            }
            PathCommand::CubicTo(c1, c2, to) => {
                const STEPS: usize = 12;
                let mut prev = current;
                for i in 1..=STEPS {
                    let t = i as f32 / STEPS as f32;
                    let mt = 1.0 - t;
                    let pt = Point::new(
                        mt * mt * mt * current.x
                            + 3.0 * mt * mt * t * c1.x
                            + 3.0 * mt * t * t * c2.x
                            + t * t * t * to.x,
                        mt * mt * mt * current.y
                            + 3.0 * mt * mt * t * c1.y
                            + 3.0 * mt * t * t * c2.y
                            + t * t * t * to.y,
                    );
                    segments.push((prev, pt));
                    prev = pt;
                }
                current = to;
            }
            PathCommand::QuadTo(ctrl, to) => {
                const STEPS: usize = 8;
                let mut prev = current;
                for i in 1..=STEPS {
                    let t = i as f32 / STEPS as f32;
                    let mt = 1.0 - t;
                    let pt = Point::new(
                        mt * mt * current.x + 2.0 * mt * t * ctrl.x + t * t * to.x,
                        mt * mt * current.y + 2.0 * mt * t * ctrl.y + t * t * to.y,
                    );
                    segments.push((prev, pt));
                    prev = pt;
                }
                current = to;
            }
            PathCommand::Close => {
                if (current.x - start.x).hypot(current.y - start.y) > 1e-4 {
                    segments.push((current, start));
                }
                current = start;
            }
        }
    }
    segments
}

pub(crate) fn parse_svg_path(d: &str) -> Result<Vec<PathCommand>, String> {
    struct Lexer<'a> {
        bytes: &'a [u8],
        pos: usize,
    }

    impl<'a> Lexer<'a> {
        fn skip_sep(&mut self) {
            while let Some(&b) = self.bytes.get(self.pos) {
                if b.is_ascii_whitespace() || b == b',' {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }

        fn peek(&mut self) -> Option<u8> {
            self.skip_sep();
            self.bytes.get(self.pos).copied()
        }

        fn next_is_number(&mut self) -> bool {
            matches!(self.peek(), Some(b'0'..=b'9' | b'+' | b'-' | b'.'))
        }

        fn read_number(&mut self) -> Result<f64, String> {
            self.skip_sep();
            let start = self.pos;
            if matches!(self.bytes.get(self.pos), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let mut has_digits = false;
            while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                has_digits = true;
                self.pos += 1;
            }
            if matches!(self.bytes.get(self.pos), Some(b'.')) {
                self.pos += 1;
                while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    has_digits = true;
                    self.pos += 1;
                }
            }
            if !has_digits {
                return Err(format!("Expected number at byte {start}"));
            }
            if matches!(self.bytes.get(self.pos), Some(b'e' | b'E')) {
                let exp_pos = self.pos;
                self.pos += 1;
                if matches!(self.bytes.get(self.pos), Some(b'+' | b'-')) {
                    self.pos += 1;
                }
                let mut exp_digits = false;
                while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    exp_digits = true;
                    self.pos += 1;
                }
                if !exp_digits {
                    self.pos = exp_pos;
                }
            }
            std::str::from_utf8(&self.bytes[start..self.pos])
                .map_err(|e| e.to_string())?
                .parse::<f64>()
                .map_err(|e| format!("Invalid number at byte {start}: {e}"))
        }

        fn read_flag(&mut self) -> Result<bool, String> {
            self.skip_sep();
            match self.bytes.get(self.pos).copied() {
                Some(b'0') => {
                    self.pos += 1;
                    Ok(false)
                }
                Some(b'1') => {
                    self.pos += 1;
                    Ok(true)
                }
                other => Err(format!("Expected arc flag at byte {}: {other:?}", self.pos)),
            }
        }
    }

    let mut lexer = Lexer {
        bytes: d.as_bytes(),
        pos: 0,
    };
    let mut commands = Vec::new();
    let mut current = (0.0_f64, 0.0_f64);
    let mut subpath_start = (0.0_f64, 0.0_f64);
    let mut last_cubic_ctrl: Option<(f64, f64)> = None;
    let mut last_quad_ctrl: Option<(f64, f64)> = None;
    let mut active_cmd: Option<u8> = None;

    let pt = |(x, y): (f64, f64)| Point::new(x as f32, y as f32);

    while let Some(byte) = lexer.peek() {
        let cmd = if byte.is_ascii_alphabetic() {
            lexer.pos += 1;
            active_cmd = Some(byte);
            byte
        } else if let Some(prev) = active_cmd {
            prev
        } else {
            return Err(format!("Unexpected byte '{}' at {}", byte as char, lexer.pos));
        };

        match cmd {
            b'M' | b'm' => {
                let rel = cmd == b'm';
                let mut first = true;
                while first || lexer.next_is_number() {
                    let x = lexer.read_number()?;
                    let y = lexer.read_number()?;
                    let next = if rel {
                        (current.0 + x, current.1 + y)
                    } else {
                        (x, y)
                    };
                    if first {
                        commands.push(PathCommand::MoveTo(pt(next)));
                        subpath_start = next;
                        first = false;
                        active_cmd = Some(if rel { b'l' } else { b'L' });
                    } else {
                        commands.push(PathCommand::LineTo(pt(next)));
                    }
                    current = next;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
            }
            b'L' | b'l' => {
                let rel = cmd == b'l';
                let mut first = true;
                while first || lexer.next_is_number() {
                    first = false;
                    let x = lexer.read_number()?;
                    let y = lexer.read_number()?;
                    current = if rel {
                        (current.0 + x, current.1 + y)
                    } else {
                        (x, y)
                    };
                    commands.push(PathCommand::LineTo(pt(current)));
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
            }
            b'H' | b'h' => {
                let rel = cmd == b'h';
                let mut first = true;
                while first || lexer.next_is_number() {
                    first = false;
                    let x = lexer.read_number()?;
                    current.0 = if rel { current.0 + x } else { x };
                    commands.push(PathCommand::LineTo(pt(current)));
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
            }
            b'V' | b'v' => {
                let rel = cmd == b'v';
                let mut first = true;
                while first || lexer.next_is_number() {
                    first = false;
                    let y = lexer.read_number()?;
                    current.1 = if rel { current.1 + y } else { y };
                    commands.push(PathCommand::LineTo(pt(current)));
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
            }
            b'C' | b'c' => {
                let rel = cmd == b'c';
                let mut first = true;
                while first || lexer.next_is_number() {
                    first = false;
                    let x1 = lexer.read_number()?;
                    let y1 = lexer.read_number()?;
                    let x2 = lexer.read_number()?;
                    let y2 = lexer.read_number()?;
                    let x = lexer.read_number()?;
                    let y = lexer.read_number()?;
                    let c1 = if rel {
                        (current.0 + x1, current.1 + y1)
                    } else {
                        (x1, y1)
                    };
                    let c2 = if rel {
                        (current.0 + x2, current.1 + y2)
                    } else {
                        (x2, y2)
                    };
                    let to = if rel {
                        (current.0 + x, current.1 + y)
                    } else {
                        (x, y)
                    };
                    commands.push(PathCommand::CubicTo(pt(c1), pt(c2), pt(to)));
                    current = to;
                    last_cubic_ctrl = Some(c2);
                    last_quad_ctrl = None;
                }
            }
            b'S' | b's' => {
                let rel = cmd == b's';
                let mut first = true;
                while first || lexer.next_is_number() {
                    first = false;
                    let x2 = lexer.read_number()?;
                    let y2 = lexer.read_number()?;
                    let x = lexer.read_number()?;
                    let y = lexer.read_number()?;
                    let c1 = last_cubic_ctrl.map_or(current, |(cx, cy)| {
                        (2.0 * current.0 - cx, 2.0 * current.1 - cy)
                    });
                    let c2 = if rel {
                        (current.0 + x2, current.1 + y2)
                    } else {
                        (x2, y2)
                    };
                    let to = if rel {
                        (current.0 + x, current.1 + y)
                    } else {
                        (x, y)
                    };
                    commands.push(PathCommand::CubicTo(pt(c1), pt(c2), pt(to)));
                    current = to;
                    last_cubic_ctrl = Some(c2);
                    last_quad_ctrl = None;
                }
            }
            b'Q' | b'q' => {
                let rel = cmd == b'q';
                let mut first = true;
                while first || lexer.next_is_number() {
                    first = false;
                    let x1 = lexer.read_number()?;
                    let y1 = lexer.read_number()?;
                    let x = lexer.read_number()?;
                    let y = lexer.read_number()?;
                    let ctrl = if rel {
                        (current.0 + x1, current.1 + y1)
                    } else {
                        (x1, y1)
                    };
                    let to = if rel {
                        (current.0 + x, current.1 + y)
                    } else {
                        (x, y)
                    };
                    commands.push(PathCommand::QuadTo(pt(ctrl), pt(to)));
                    current = to;
                    last_quad_ctrl = Some(ctrl);
                    last_cubic_ctrl = None;
                }
            }
            b'T' | b't' => {
                let rel = cmd == b't';
                let mut first = true;
                while first || lexer.next_is_number() {
                    first = false;
                    let x = lexer.read_number()?;
                    let y = lexer.read_number()?;
                    let ctrl = last_quad_ctrl.map_or(current, |(cx, cy)| {
                        (2.0 * current.0 - cx, 2.0 * current.1 - cy)
                    });
                    let to = if rel {
                        (current.0 + x, current.1 + y)
                    } else {
                        (x, y)
                    };
                    commands.push(PathCommand::QuadTo(pt(ctrl), pt(to)));
                    current = to;
                    last_quad_ctrl = Some(ctrl);
                    last_cubic_ctrl = None;
                }
            }
            b'A' | b'a' => {
                let rel = cmd == b'a';
                let mut first = true;
                while first || lexer.next_is_number() {
                    first = false;
                    let rx = lexer.read_number()?;
                    let ry = lexer.read_number()?;
                    let x_rot = lexer.read_number()?;
                    let large_arc = lexer.read_flag()?;
                    let sweep = lexer.read_flag()?;
                    let x = lexer.read_number()?;
                    let y = lexer.read_number()?;
                    let to = if rel {
                        (current.0 + x, current.1 + y)
                    } else {
                        (x, y)
                    };
                    append_svg_arc(&mut commands, current, rx, ry, x_rot, large_arc, sweep, to);
                    current = to;
                    last_cubic_ctrl = None;
                    last_quad_ctrl = None;
                }
            }
            b'Z' | b'z' => {
                commands.push(PathCommand::Close);
                current = subpath_start;
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
                active_cmd = None;
            }
            other => return Err(format!("Unsupported SVG path command '{}'", other as char)),
        }
    }
    Ok(commands)
}

#[allow(clippy::too_many_arguments)]
fn append_svg_arc(
    commands: &mut Vec<PathCommand>,
    from: (f64, f64),
    rx_in: f64,
    ry_in: f64,
    x_rot_deg: f64,
    large_arc: bool,
    sweep: bool,
    to: (f64, f64),
) {
    let pt = |(x, y): (f64, f64)| Point::new(x as f32, y as f32);
    if (from.0 - to.0).abs() < 1e-9 && (from.1 - to.1).abs() < 1e-9 {
        return;
    }
    let mut rx = rx_in.abs();
    let mut ry = ry_in.abs();
    if rx < 1e-9 || ry < 1e-9 {
        commands.push(PathCommand::LineTo(pt(to)));
        return;
    }
    let phi = x_rot_deg.to_radians();
    let cos_phi = phi.cos();
    let sin_phi = phi.sin();
    let dx2 = (from.0 - to.0) * 0.5;
    let dy2 = (from.1 - to.1) * 0.5;
    let x1p = cos_phi * dx2 + sin_phi * dy2;
    let y1p = -sin_phi * dx2 + cos_phi * dy2;

    let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lambda > 1.0 {
        let scale = lambda.sqrt();
        rx *= scale;
        ry *= scale;
    }

    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let den = (rx2 * y1p2 + ry2 * x1p2).max(1e-18);
    let coef = (num / den).sqrt() * if large_arc == sweep { -1.0 } else { 1.0 };
    let cxp = coef * (rx * y1p / ry);
    let cyp = coef * -(ry * x1p / rx);

    let cx = cos_phi * cxp - sin_phi * cyp + (from.0 + to.0) * 0.5;
    let cy = sin_phi * cxp + cos_phi * cyp + (from.1 + to.1) * 0.5;

    let angle = |ux: f64, uy: f64, vx: f64, vy: f64| -> f64 {
        let dot = ux * vx + uy * vy;
        let len = ((ux * ux + uy * uy) * (vx * vx + vy * vy)).sqrt().max(1e-18);
        let mut rad = (dot / len).clamp(-1.0, 1.0).acos();
        if ux * vy - uy * vx < 0.0 {
            rad = -rad;
        }
        rad
    };

    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;

    let theta1 = angle(1.0, 0.0, ux, uy);
    let mut dtheta = angle(ux, uy, vx, vy);
    if !sweep && dtheta > 0.0 {
        dtheta -= TAU;
    } else if sweep && dtheta < 0.0 {
        dtheta += TAU;
    }

    let segments = (dtheta.abs() / (FRAC_PI_2 + 1e-6)).ceil().max(1.0) as usize;
    let delta = dtheta / segments as f64;
    let alpha = 4.0 / 3.0 * (delta * 0.25).tan();
    let transform = |x: f64, y: f64| {
        (
            cx + cos_phi * rx * x - sin_phi * ry * y,
            cy + sin_phi * rx * x + cos_phi * ry * y,
        )
    };

    for i in 0..segments {
        let t1 = theta1 + i as f64 * delta;
        let t2 = t1 + delta;
        let (cos1, sin1) = (t1.cos(), t1.sin());
        let (cos2, sin2) = (t2.cos(), t2.sin());
        let c1 = transform(cos1 - alpha * sin1, sin1 + alpha * cos1);
        let c2 = transform(cos2 + alpha * sin2, sin2 - alpha * cos2);
        let end = if i + 1 == segments {
            to
        } else {
            transform(cos2, sin2)
        };
        commands.push(PathCommand::CubicTo(pt(c1), pt(c2), pt(end)));
    }
}

pub fn inert<'a>(content: impl Into<Element<'a, Message>>, disabled: bool) -> Element<'a, Message> {
    Element::new(Inert {
        content: content.into(),
        disabled,
    })
}

struct Inert<'a> {
    content: Element<'a, Message>,
    disabled: bool,
}

impl Widget<Message, Theme, iced::Renderer> for Inert<'_> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let effective_cursor = if self.disabled {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        self.content.as_widget().draw(
            tree,
            renderer,
            theme,
            style,
            layout,
            effective_cursor,
            viewport,
        );
    }

    fn operate(
        &self,
        state: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        if !self.disabled {
            self.content
                .as_widget()
                .operate(state, layout, renderer, operation);
        }
    }

    fn on_event(
        &mut self,
        state: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> event::Status {
        if self.disabled {
            event::Status::Ignored
        } else {
            self.content.as_widget_mut().on_event(
                state, event, layout, cursor, renderer, clipboard, shell, viewport,
            )
        }
    }

    fn mouse_interaction(
        &self,
        state: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.disabled {
            mouse::Interaction::None
        } else {
            self.content
                .as_widget()
                .mouse_interaction(state, layout, cursor, viewport, renderer)
        }
    }

    fn overlay<'a>(
        &'a mut self,
        state: &'a mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Message, Theme, iced::Renderer>> {
        if self.disabled {
            None
        } else {
            self.content
                .as_widget_mut()
                .overlay(state, layout, renderer, translation)
        }
    }
}

pub fn modal_frame<'a>(
    header: impl Into<Element<'a, Message>>,
    body: impl Into<Element<'a, Message>>,
    footer: impl Into<Element<'a, Message>>,
    spacing: f32,
    fill_height: bool,
) -> Element<'a, Message> {
    Element::new(ModalFrame {
        children: [header.into(), body.into(), footer.into()],
        spacing,
        fill_height,
    })
}

struct ModalFrame<'a> {
    children: [Element<'a, Message>; 3],
    spacing: f32,
    fill_height: bool,
}

impl Widget<Message, Theme, iced::Renderer> for ModalFrame<'_> {
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fill,
            if self.fill_height {
                Length::Fill
            } else {
                Length::Shrink
            },
        )
    }

    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max = limits.max();
        let header_node = self.children[0].as_widget().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, max),
        );
        let header_h = header_node.size().height;
        let header_gap = if header_h > 0.0 { self.spacing } else { 0.0 };
        let after_header = (max.height - header_h - header_gap).max(0.0);

        let footer_node = self.children[2].as_widget().layout(
            &mut tree.children[2],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(max.width, after_header)),
        );
        let footer_h = footer_node.size().height;
        let footer_gap = if footer_h > 0.0 { self.spacing } else { 0.0 };
        let body_max_h = (after_header - footer_h - footer_gap).max(0.0);
        let body_min_h = if self.fill_height { body_max_h } else { 0.0 };

        let body_node = self.children[1].as_widget().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(Size::new(0.0, body_min_h), Size::new(max.width, body_max_h)),
        );
        let body_h = body_node.size().height;

        let mut y = 0.0_f32;
        let mut placed_any = false;
        let mut positioned = Vec::with_capacity(3);
        for (mut node, visible) in [
            (header_node, header_h > 0.0),
            (body_node, body_h > 0.0 || self.fill_height),
            (footer_node, footer_h > 0.0),
        ] {
            if visible && placed_any {
                y += self.spacing;
            }
            node = node.move_to(Point::new(0.0, y));
            if visible {
                y += node.size().height;
                placed_any = true;
            }
            positioned.push(node);
        }

        let total_height = if self.fill_height { max.height } else { y };
        let size = limits.resolve(
            Length::Fill,
            if self.fill_height {
                Length::Fill
            } else {
                Length::Shrink
            },
            Size::new(max.width, total_height),
        );
        layout::Node::with_children(size, positioned)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for ((child, state), layout) in self
            .children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
        {
            child
                .as_widget()
                .draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn operate(
        &self,
        state: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        operation.container(None, layout.bounds(), &mut |operation| {
            self.children
                .iter()
                .zip(&mut state.children)
                .zip(layout.children())
                .for_each(|((child, state), layout)| {
                    child
                        .as_widget()
                        .operate(state, layout, renderer, operation);
                });
        });
    }

    fn on_event(
        &mut self,
        state: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> event::Status {
        self.children
            .iter_mut()
            .zip(&mut state.children)
            .zip(layout.children())
            .map(|((child, state), layout)| {
                child.as_widget_mut().on_event(
                    state,
                    event.clone(),
                    layout,
                    cursor,
                    renderer,
                    clipboard,
                    shell,
                    viewport,
                )
            })
            .fold(event::Status::Ignored, event::Status::merge)
    }

    fn mouse_interaction(
        &self,
        state: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.children
            .iter()
            .zip(&state.children)
            .zip(layout.children())
            .map(|((child, state), layout)| {
                child
                    .as_widget()
                    .mouse_interaction(state, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn overlay<'a>(
        &'a mut self,
        state: &'a mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Message, Theme, iced::Renderer>> {
        overlay::from_children(&mut self.children, state, layout, renderer, translation)
    }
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
    let mut header = row![section(label).width(Length::Fill)]
        .spacing(12)
        .align_y(Alignment::Center);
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
    let glyph = themed_icon(name, 16., on_accent);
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

pub fn truncate(value: &str, max_chars: usize) -> String {
    let mut chars = value.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        let trimmed = prefix.trim_end();
        format!("{trimmed}…")
    } else {
        value.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_icon_path_in_icon_paths() {
        let names = [
            "brand",
            "home",
            "activity",
            "plan",
            "insights",
            "wallet",
            "settings",
            "sun",
            "moon",
            "plus",
            "grid",
            "search",
            "close",
            "left",
            "right",
            "lock",
            "eye",
            "eye-off",
            "up",
            "down",
            "house",
            "basket",
            "coffee",
            "train",
            "bag",
            "bolt",
            "ticket",
            "plane",
            "briefcase",
            "card",
            "transfer",
            "refund",
            "clock",
            "info",
            "check",
            "reports",
            "forecast",
            "target",
            "filter",
            "link",
            "bookmark",
            "upload",
            "merge",
            "back",
            "copy",
            "trash",
            "edit",
            "download",
            "unknown-fallback",
        ];
        for name in names {
            let commands = parse_svg_path(icon_paths::path(name))
                .unwrap_or_else(|err| panic!("icon '{name}' failed to parse: {err}"));
            assert!(
                !commands.is_empty(),
                "icon '{name}' produced no path commands"
            );
            for cmd in &commands {
                let points: Vec<Point> = match *cmd {
                    PathCommand::MoveTo(p) | PathCommand::LineTo(p) => vec![p],
                    PathCommand::QuadTo(c, p) => vec![c, p],
                    PathCommand::CubicTo(c1, c2, p) => vec![c1, c2, p],
                    PathCommand::Close => vec![],
                };
                for p in points {
                    assert!(
                        p.x.is_finite() && p.y.is_finite(),
                        "icon '{name}' has non-finite point {p:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn svg_path_parser_handles_implicit_relatives_smooth_curves_and_arcs() {
        // Implicit relative lineto after m, compact negative coordinates, close
        let cmds = parse_svg_path("m6 6 12 12M18 6 6 18z").unwrap();
        assert_eq!(
            cmds,
            vec![
                PathCommand::MoveTo(Point::new(6., 6.)),
                PathCommand::LineTo(Point::new(18., 18.)),
                PathCommand::MoveTo(Point::new(18., 6.)),
                PathCommand::LineTo(Point::new(6., 18.)),
                PathCommand::Close,
            ]
        );

        // Smooth cubic (S/s) reflection and quadratic (Q/T)
        let cmds = parse_svg_path("M0 0 C1 2 3 4 5 6 S9 10 11 12 Q13 14 15 16 T19 20").unwrap();
        assert!(matches!(
            cmds[1],
            PathCommand::CubicTo(c1, c2, to)
                if c1 == Point::new(1., 2.) && c2 == Point::new(3., 4.) && to == Point::new(5., 6.)
        ));
        assert!(matches!(
            cmds[2],
            PathCommand::CubicTo(c1, c2, to)
                if c1 == Point::new(7., 8.) && c2 == Point::new(9., 10.) && to == Point::new(11., 12.)
        ));
        assert!(matches!(
            cmds[3],
            PathCommand::QuadTo(ctrl, to)
                if ctrl == Point::new(13., 14.) && to == Point::new(15., 16.)
        ));
        assert!(matches!(
            cmds[4],
            PathCommand::QuadTo(ctrl, to)
                if ctrl == Point::new(17., 18.) && to == Point::new(19., 20.)
        ));

        // Elliptical arc with compact flags (01) and exact endpoint landing
        let cmds = parse_svg_path("M2 12a5 5 0 0110 0").unwrap();
        assert!(cmds.len() >= 3);
        let last = cmds.last().unwrap();
        assert!(matches!(
            last,
            PathCommand::CubicTo(_, _, to)
                if (to.x - 12.).abs() < 1e-3 && (to.y - 12.).abs() < 1e-3
        ));
    }
}
