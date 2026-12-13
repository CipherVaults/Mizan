use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::{self, Paragraph as _, Renderer as _};
use iced::advanced::widget::Tree;
use iced::advanced::{Clipboard, Shell, Widget};
use iced::event::{self, Event};
use iced::{mouse, Border, Color, Length, Point, Rectangle, Size, Theme};
use mizan_core::{Cell, ReportPoint};
use std::f32::consts::TAU;

use crate::design::{quad_arc, quad_circle, quad_rect, quad_segment};
use crate::Message;

pub struct Chart {
    pub tile_id: String,
    pub kind: String,
    pub cells: Vec<Cell>,
    pub source: Option<(String, String, String)>,
    pub selected: Option<ReportPoint>,
    pub title: String,
    pub colors: Vec<Color>,
    pub labels: Vec<String>,
    pub values: Vec<String>,
}

const PALETTE: [Color; 8] = [
    Color::from_rgb(0.22, 0.49, 0.41),
    Color::from_rgb(0.76, 0.46, 0.28),
    Color::from_rgb(0.36, 0.54, 0.73),
    Color::from_rgb(0.65, 0.41, 0.62),
    Color::from_rgb(0.49, 0.58, 0.35),
    Color::from_rgb(0.70, 0.32, 0.43),
    Color::from_rgb(0.39, 0.42, 0.76),
    Color::from_rgb(0.63, 0.50, 0.22),
];

pub fn series_colors(cells: &[Cell], kind: &str) -> Vec<Color> {
    if kind == "stacked bar" {
        let columns = cells
            .iter()
            .map(|cell| cell.column.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let colors: std::collections::BTreeMap<_, _> = columns
            .into_iter()
            .enumerate()
            .map(|(index, key)| (key, PALETTE[index % PALETTE.len()]))
            .collect();
        cells
            .iter()
            .map(|cell| colors[cell.column.as_str()])
            .collect()
    } else {
        (0..cells.len())
            .map(|index| PALETTE[index % PALETTE.len()])
            .collect()
    }
}

pub fn stack_extent(cells: &[Cell]) -> u64 {
    let mut sums = std::collections::BTreeMap::<(&str, bool), u64>::new();
    for cell in cells {
        let total = sums.entry((&cell.row, cell.amount < 0)).or_default();
        *total = total.saturating_add(cell.amount.unsigned_abs());
    }
    sums.into_values().max().unwrap_or(0)
}

pub fn positive_only(cells: &[Cell]) -> bool {
    cells.iter().all(|cell| cell.amount >= 0)
}

impl Chart {
    fn point(&self, cell: &Cell) -> Option<ReportPoint> {
        let (_, group, column_group) = self.source.as_ref()?;
        Some(ReportPoint {
            group: group.clone(),
            row: cell.row.clone(),
            column_group: column_group.clone(),
            column: cell.column.clone(),
        })
    }

    fn is_selected(&self, index: usize) -> bool {
        self.selected
            .as_ref()
            .is_some_and(|selected| self.point(&self.cells[index]).as_ref() == Some(selected))
    }

    fn click_index(&self, size: Size, position: Point) -> Option<usize> {
        if matches!(self.kind.as_str(), "donut" | "stacked bar") {
            return self.mark_at(size, position);
        }
        // Clicking a category band also works when the bar is too small to target.
        let band = size.width / self.cells.len().max(1) as f32;
        let index = (position.x / band) as usize;
        (index < self.cells.len()).then_some(index)
    }

    fn click_message(&self, size: Size, position: Point) -> Option<Message> {
        self.click_index(size, position).and_then(|index| {
            let cell = self.cells.get(index)?;
            if let Some((source, _, _)) = &self.source {
                self.point(cell)
                    .map(|point| Message::SelectReportPoint(source.clone(), point))
            } else {
                (!cell.ids.is_empty()).then(|| {
                    Message::ReportDrill(
                        self.tile_id.clone(),
                        cell.clone(),
                        format!("{} · {}", self.title, self.labels[index]),
                    )
                })
            }
        })
    }
}

impl Widget<Message, Theme, iced::Renderer> for Chart {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(170.))
    }

    fn layout(
        &self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fill,
            Length::Fixed(170.),
            Size::new(limits.max().width.min(400.), 170.),
        ))
    }

    fn on_event(
        &mut self,
        _: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) -> event::Status {
        let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event else {
            return event::Status::Ignored;
        };
        let bounds = layout.bounds();
        let Some(position) = cursor.position_in(bounds) else {
            return event::Status::Ignored;
        };
        if let Some(message) = self.click_message(bounds.size(), position) {
            shell.publish(message);
        }
        event::Status::Captured
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &iced::Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let target = cursor
            .position_in(bounds)
            .and_then(|position| self.click_index(bounds.size(), position))
            .and_then(|index| self.cells.get(index));
        if target.is_some_and(|cell| self.source.is_some() || !cell.ids.is_empty()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if self.cells.is_empty()
            || bounds.width <= 0.
            || bounds.height <= 0.
            || !bounds.width.is_normal()
            || !bounds.height.is_normal()
        {
            return;
        }
        let origin = bounds.position();
        let size = bounds.size();
        let mid = size.height / 2.;
        let max = self
            .cells
            .iter()
            .map(|c| c.amount.unsigned_abs())
            .max()
            .unwrap_or(1)
            .max(1) as f32;
        if self.kind == "line" {
            let grid = crate::design::palette(theme);
            for y in [12., mid, size.height - 12.] {
                quad_rect(
                    renderer,
                    Rectangle::new(Point::new(origin.x, origin.y + y), Size::new(size.width, 1.)),
                    grid.border,
                    Border::default(),
                );
            }
            let hover = cursor.position_in(bounds).and_then(|position| {
                self.mark_at(size, position)
                    .map(|index| (index, position))
            });
            let points: Vec<Point> = self
                .line_points(size, max)
                .into_iter()
                .map(|pt| Point::new(origin.x + pt.x, origin.y + pt.y))
                .collect();
            if let Some((hover_index, _)) = hover {
                if let Some(&pt) = points.get(hover_index) {
                    quad_rect(
                        renderer,
                        Rectangle::new(
                            Point::new(pt.x - 0.5, origin.y + 12.),
                            Size::new(1., (size.height - 24.).max(1.)),
                        ),
                        grid.border,
                        Border::default(),
                    );
                }
            }
            for pair in points.windows(2) {
                quad_segment(renderer, pair[0], pair[1], 2.5, PALETTE[0]);
            }
            for (index, point) in points.into_iter().enumerate() {
                let diameter = if self.is_selected(index) {
                    13.0
                } else if hover.is_some_and(|(hovered, _)| hovered == index) {
                    11.0
                } else {
                    7.0
                };
                quad_circle(renderer, point, diameter, PALETTE[0]);
            }
            if let Some((index, position)) = hover {
                self.draw_tooltip(renderer, theme, bounds, viewport, index, position);
            }
        } else {
            let hover = cursor.position_in(bounds).and_then(|position| {
                self.mark_at(size, position)
                    .map(|index| (index, position))
            });
            self.draw_marks(renderer, theme, bounds, hover.map(|(index, _)| index));
            if let Some((index, position)) = hover {
                self.draw_tooltip(renderer, theme, bounds, viewport, index, position);
            }
        }
    }
}
impl Chart {
    fn line_points(&self, size: Size, max: f32) -> Vec<Point> {
        let mid = size.height / 2.;
        let band = size.width / self.cells.len().max(1) as f32;
        self.cells
            .iter()
            .enumerate()
            .map(|(i, cell)| {
                Point::new(
                    band * (i as f32 + 0.5),
                    mid - cell.amount as f32 / max * (mid - 12.),
                )
            })
            .collect()
    }

    fn mark_at(&self, size: Size, position: Point) -> Option<usize> {
        if self.kind == "line" {
            if self.cells.is_empty() || position.x < 0. || position.x > size.width {
                return None;
            }
            let band = size.width / self.cells.len() as f32;
            let index = (position.x / band) as usize;
            return (index < self.cells.len()).then_some(index);
        }
        if self.kind == "donut" {
            let offset = position - Point::new(size.width / 2., size.height / 2.);
            let angle = offset.y.atan2(offset.x).rem_euclid(TAU);
            let distance = offset.x.hypot(offset.y);
            return self
                .arc_ranges()
                .into_iter()
                .enumerate()
                .find(|&(index, (start, end))| {
                    angle >= start
                        && angle < end
                        && (distance - donut_radius(size)).abs() <= self.ring_width(index) / 2.
                })
                .map(|(index, _)| index);
        }
        self.bar_rectangles(size)
            .into_iter()
            .find(|(_, rect)| rect.height > 0. && rect.contains(position))
            .map(|(index, _)| index)
    }

    fn ring_width(&self, index: usize) -> f32 {
        if self.is_selected(index) {
            32.
        } else {
            24.
        }
    }

    fn draw_marks(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        bounds: Rectangle,
        hovered: Option<usize>,
    ) {
        let origin = bounds.position();
        let size = bounds.size();
        let mid = size.height / 2.;
        let palette = crate::design::palette(theme);
        if self.kind == "donut" {
            let radius = donut_radius(size);
            let center = bounds.center();
            for (index, (start, end)) in self.arc_ranges().into_iter().enumerate() {
                let sweep = end - start;
                if sweep <= 1e-5 {
                    continue;
                }
                let color = self.mark_color(index, hovered, palette.ink);
                let thickness = self.ring_width(index);
                quad_arc(renderer, center, radius, start, end, thickness, color);
            }
        } else {
            let lines = if positive_only(&self.cells) {
                [(12., 1.), (mid, 1.), (size.height - 12., 1.5)]
            } else {
                [(12., 1.), (mid, 1.5), (size.height - 12., 1.)]
            };
            for (y, width) in lines {
                quad_rect(
                    renderer,
                    Rectangle::new(
                        Point::new(origin.x, origin.y + y - width * 0.5),
                        Size::new(size.width, width),
                    ),
                    palette.border,
                    Border::default(),
                );
            }
            for (index, rect) in self.bar_rectangles(size) {
                if rect.height <= 0. {
                    continue;
                }
                let color = self.mark_color(index, hovered, palette.ink);
                let border = if self.is_selected(index) {
                    Border {
                        color: palette.ink,
                        width: 2.,
                        ..Border::default()
                    }
                } else {
                    Border::default()
                };
                quad_rect(
                    renderer,
                    Rectangle::new(
                        Point::new(origin.x + rect.x, origin.y + rect.y),
                        rect.size(),
                    ),
                    color,
                    border,
                );
            }
        }
    }

    fn mark_color(&self, index: usize, hovered: Option<usize>, ink: Color) -> Color {
        let color = self.colors[index];
        if hovered != Some(index) {
            return color;
        }
        Color::from_rgb(
            color.r * 0.76 + ink.r * 0.24,
            color.g * 0.76 + ink.g * 0.24,
            color.b * 0.76 + ink.b * 0.24,
        )
    }

    fn draw_tooltip(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        bounds: Rectangle,
        viewport: &Rectangle,
        index: usize,
        cursor: Point,
    ) {
        use crate::design::{palette, REGULAR, SEMIBOLD};

        const GAP: f32 = 8.;
        const HEIGHT: f32 = 54.;
        let size = bounds.size();
        let origin = bounds.position();
        let palette = palette(theme);
        let room = size.width - 2. * GAP;
        if room < 40. || size.height < HEIGHT + 2. * GAP {
            return;
        }
        let mut label = self.labels[index]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let value = &self.values[index];
        let available = room - 34.;
        if text_width(&label, SEMIBOLD, 15.) > available {
            let boundaries: Vec<_> = label.char_indices().map(|(index, _)| index).collect();
            let end = boundaries.partition_point(|&end| {
                text_width(&format!("{}…", &label[..end]), SEMIBOLD, 15.) <= available
            });
            label.truncate(boundaries[end.saturating_sub(1)]);
            label.push('…');
        }
        let width = (text_width(&label, SEMIBOLD, 15.).max(text_width(value, REGULAR, 14.)) + 34.)
            .min(room);
        let x = origin.x
            + if cursor.x + width + 2. * GAP <= size.width {
                cursor.x + GAP
            } else {
                (cursor.x - width - GAP).max(GAP)
            };
        let y = origin.y
            + if cursor.y + HEIGHT + 2. * GAP <= size.height {
                cursor.y + GAP
            } else {
                (cursor.y - HEIGHT - GAP).max(GAP)
            };
        let swatch = if self.kind == "line" {
            PALETTE[0]
        } else {
            self.colors[index]
        };
        quad_rect(
            renderer,
            Rectangle::new(Point::new(x, y), Size::new(width, HEIGHT)),
            palette.paper,
            Border {
                color: palette.border,
                width: 1.,
                radius: 8.0.into(),
            },
        );
        quad_circle(renderer, Point::new(x + 15., y + 18.), 8., swatch);
        renderer.fill_text(
            text::Text {
                content: label,
                bounds: Size::new((width - 32.).max(1.), 20.),
                size: 15.0.into(),
                line_height: text::LineHeight::default(),
                font: SEMIBOLD,
                horizontal_alignment: iced::alignment::Horizontal::Left,
                vertical_alignment: iced::alignment::Vertical::Top,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::None,
            },
            Point::new(x + 26., y + 8.),
            palette.ink,
            *viewport,
        );
        renderer.fill_text(
            text::Text {
                content: value.clone(),
                bounds: Size::new((width - 32.).max(1.), 20.),
                size: 14.0.into(),
                line_height: text::LineHeight::default(),
                font: REGULAR,
                horizontal_alignment: iced::alignment::Horizontal::Left,
                vertical_alignment: iced::alignment::Vertical::Top,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::None,
            },
            Point::new(x + 26., y + 29.),
            palette.muted,
            *viewport,
        );
    }

    fn bar_rectangles(&self, size: Size) -> Vec<(usize, Rectangle)> {
        if self.kind == "stacked bar" {
            return self.segments(size);
        }
        let positive = positive_only(&self.cells);
        let baseline = if positive {
            size.height - 12.
        } else {
            size.height / 2.
        };
        let scale = (baseline - 12.).max(1.);
        let band = size.width / self.cells.len().max(1) as f32;
        let max = self
            .cells
            .iter()
            .map(|cell| cell.amount.unsigned_abs())
            .max()
            .unwrap_or(0)
            .max(1) as f32;
        self.cells
            .iter()
            .enumerate()
            .map(|(index, cell)| {
                let height = cell.amount as f32 / max * scale;
                (
                    index,
                    Rectangle::new(
                        Point::new(band * (index as f32 + 0.19), baseline - height.max(0.)),
                        Size::new(band * 0.62, height.abs()),
                    ),
                )
            })
            .collect()
    }

    fn arc_ranges(&self) -> Vec<(f32, f32)> {
        let total = self
            .cells
            .iter()
            .map(|c| c.amount.unsigned_abs() as f64)
            .sum::<f64>()
            .max(1.);
        let mut begin = 0.;
        self.cells
            .iter()
            .map(|c| {
                let start = begin;
                begin += c.amount.unsigned_abs() as f64 / total * f64::from(TAU);
                (start as f32, begin as f32)
            })
            .collect()
    }
    fn stacks(&self) -> Vec<Vec<usize>> {
        let mut groups: std::collections::BTreeMap<&str, Vec<usize>> =
            std::collections::BTreeMap::new();
        for (i, cell) in self.cells.iter().enumerate() {
            groups.entry(&cell.row).or_default().push(i);
        }
        groups.into_values().collect()
    }
    fn segments(&self, bounds: Size) -> Vec<(usize, Rectangle)> {
        let groups = self.stacks();
        let band = bounds.width / groups.len().max(1) as f32;
        let positive = positive_only(&self.cells);
        let baseline = if positive {
            bounds.height - 12.
        } else {
            bounds.height / 2.
        };
        let scale = (baseline - 12.).max(1.);
        let max = stack_extent(&self.cells).max(1) as f32;
        let mut rectangles = Vec::new();
        for (i, indices) in groups.iter().enumerate() {
            let mut up = baseline;
            let mut down = baseline;
            for &index in indices {
                let amount = self.cells[index].amount;
                let height = amount.unsigned_abs() as f32 / max * scale;
                let y = if amount < 0 {
                    let y = down;
                    down += height;
                    y
                } else {
                    up -= height;
                    up
                };
                rectangles.push((
                    index,
                    Rectangle {
                        x: band * (i as f32 + 0.18),
                        y,
                        width: band * 0.64,
                        height,
                    },
                ));
            }
        }
        rectangles
    }
}

fn donut_radius(size: Size) -> f32 {
    (size.height.min(size.width) / 2. - 22.).max(1.)
}

fn text_width(content: &str, font: iced::Font, size: f32) -> f32 {
    type Paragraph = <iced::Renderer as text::Renderer>::Paragraph;
    Paragraph::with_text(text::Text {
        content,
        bounds: Size::INFINITY,
        size: size.into(),
        line_height: text::LineHeight::default(),
        font,
        horizontal_alignment: iced::alignment::Horizontal::Left,
        vertical_alignment: iced::alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
    })
    .min_width()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chart(kind: &str, amounts: &[i64]) -> Chart {
        let cells: Vec<_> = amounts
            .iter()
            .enumerate()
            .map(|(index, &amount)| Cell {
                row: format!("category-{index}"),
                column: String::new(),
                amount,
                ids: Vec::new(),
                percentage: false,
            })
            .collect();
        Chart {
            tile_id: "0".into(),
            kind: kind.into(),
            colors: series_colors(&cells, kind),
            labels: cells.iter().map(|cell| cell.row.clone()).collect(),
            values: amounts.iter().map(ToString::to_string).collect(),
            cells,
            source: Some(("spending".into(), "category".into(), String::new())),
            selected: None,
            title: "Spending".into(),
        }
    }

    #[test]
    fn donut_hover_hits_each_slice_and_skips_the_hole() {
        let chart = chart("donut", &[250, 0, 250]);
        let size = Size::new(400., 170.);

        assert_eq!(chart.mark_at(size, Point::new(200., 148.)), Some(0));
        assert_eq!(chart.mark_at(size, Point::new(200., 22.)), Some(2));
        assert_eq!(chart.mark_at(size, Point::new(200., 85.)), None);
        assert_eq!(chart.mark_at(size, Point::new(200., 4.)), None);
    }

    #[test]
    fn bar_hover_tracks_the_visible_marks_and_keeps_band_clicks() {
        let chart = chart("bar", &[800, -400, 0]);
        let size = Size::new(300., 170.);

        assert_eq!(chart.mark_at(size, Point::new(50., 50.)), Some(0));
        assert_eq!(chart.mark_at(size, Point::new(150., 105.)), Some(1));
        assert_eq!(chart.mark_at(size, Point::new(150., 60.)), None);
        assert_eq!(chart.mark_at(size, Point::new(99., 50.)), None);
        assert_eq!(chart.mark_at(size, Point::new(250., 85.)), None);

        let message = chart.click_message(size, Point::new(150., 60.));
        assert!(
            matches!(message, Some(Message::SelectReportPoint(source, point))
            if source == "spending" && point.row == "category-1")
        );
    }

    #[test]
    fn positive_only_bars_use_full_bottom_baseline_and_line_hover_tracks_points() {
        let positive_bars = chart("bar", &[1000, 500]);
        let size = Size::new(200., 170.);
        let rects = positive_bars.bar_rectangles(size);
        assert!((rects[0].1.y - 12.).abs() < 1e-3);
        assert!((rects[0].1.height - 146.).abs() < 1e-3);
        assert!((rects[1].1.y - 85.).abs() < 1e-3);
        assert!((rects[1].1.height - 73.).abs() < 1e-3);

        let line = chart("line", &[100, 300, 200]);
        assert_eq!(line.mark_at(Size::new(300., 170.), Point::new(25., 80.)), Some(0));
        assert_eq!(line.mark_at(Size::new(300., 170.), Point::new(150., 80.)), Some(1));
        assert_eq!(line.mark_at(Size::new(300., 170.), Point::new(275., 80.)), Some(2));
    }

    #[test]
    fn single_tile_chart_click_drills_directly_into_entries() {
        let mut c = chart("donut", &[500, 500]);
        c.source = None;
        c.cells[0].ids = vec!["tx-1".into()];
        let size = Size::new(400., 170.);
        let message = c.click_message(size, Point::new(200., 148.));
        assert!(
            matches!(message, Some(Message::ReportDrill(tile_id, cell, _)) if tile_id == "0" && cell.ids == vec!["tx-1"])
        );
    }
}

pub struct Forecast {
    pub points: Vec<mizan_core::ForecastPoint>,
    pub accent: Color,
    pub show_scenario: bool,
}

pub const BASELINE: Color = Color::from_rgb(0.42, 0.50, 0.48);

impl Widget<Message, Theme, iced::Renderer> for Forecast {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(125.))
    }

    fn layout(
        &self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fill,
            Length::Fixed(125.),
            Size::new(limits.max().width.min(400.), 125.),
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
        if self.points.len() < 2
            || bounds.width <= 20.
            || bounds.height <= 24.
            || !bounds.width.is_normal()
            || !bounds.height.is_normal()
        {
            return;
        }
        let low = self
            .points
            .iter()
            .map(|p| p.baseline.min(p.scenario))
            .min()
            .unwrap_or(0);
        let high = self
            .points
            .iter()
            .map(|p| p.baseline.max(p.scenario))
            .max()
            .unwrap_or(0);
        let span = (high - low).max(1) as f32;
        let denom = (self.points.len() - 1).max(1) as f32;
        let series = |is_delta: bool| -> Vec<Point> {
            self.points
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let amount = if is_delta { p.scenario } else { p.baseline };
                    let x = bounds.x + 10. + i as f32 * (bounds.width - 20.) / denom;
                    let y = bounds.y + bounds.height
                        - 12.
                        - ((amount - low) as f32 / span) * (bounds.height - 24.);
                    Point::new(x, y)
                })
                .collect()
        };
        for pair in series(false).windows(2) {
            quad_segment(renderer, pair[0], pair[1], 2.0, BASELINE);
        }
        if self.show_scenario {
            for pair in series(true).windows(2) {
                quad_segment(renderer, pair[0], pair[1], 2.5, self.accent);
            }
        }
    }
}
