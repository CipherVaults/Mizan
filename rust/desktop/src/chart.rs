use iced::advanced::text::{self, Paragraph as _};
use iced::widget::canvas::{self, Frame, Geometry, Path, Program, Stroke};
use iced::widget::svg;
use iced::{mouse, Color, Point, Rectangle, Size, Theme};
use mizan_core::{Cell, ReportPoint};
use std::f32::consts::TAU;
use std::fmt::Write;

use crate::Message;

pub struct Chart {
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
}

impl Program<Message> for Chart {
    type State = ();

    fn update(
        &self,
        _: &mut (),
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        let canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event else {
            return (canvas::event::Status::Ignored, None);
        };
        let Some(position) = cursor.position_in(bounds) else {
            return (canvas::event::Status::Ignored, None);
        };
        let message = self.click_index(bounds.size(), position).and_then(|index| {
            let cell = self.cells.get(index)?;
            if let Some((source, _, _)) = &self.source {
                self.point(cell)
                    .map(|point| Message::SelectReportPoint(source.clone(), point))
            } else {
                (!cell.ids.is_empty()).then(|| {
                    Message::ReportDrill(
                        cell.clone(),
                        format!("{} · {}", self.title, self.labels[index]),
                    )
                })
            }
        });
        (canvas::event::Status::Captured, message)
    }

    fn mouse_interaction(
        &self,
        _: &(),
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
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
        _: &(),
        renderer: &iced::Renderer,
        theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        if self.cells.is_empty() {
            return vec![frame.into_geometry()];
        }
        let mid = bounds.height / 2.;
        let size = bounds.width;
        let max = self
            .cells
            .iter()
            .map(|c| c.amount.unsigned_abs())
            .max()
            .unwrap_or(1)
            .max(1) as f32;
        if self.kind == "line" {
            let grid = crate::design::palette(theme);
            for y in [12., mid, bounds.height - 12.] {
                frame.stroke(
                    &Path::line(Point::new(0., y), Point::new(size, y)),
                    Stroke::default().with_color(grid.border),
                );
            }
            let band = size / self.cells.len() as f32;
            let points: Vec<_> = self
                .cells
                .iter()
                .enumerate()
                .map(|(i, cell)| {
                    Point::new(
                        band * (i as f32 + 0.5),
                        mid - cell.amount as f32 / max * (mid - 12.),
                    )
                })
                .collect();
            let line = Path::new(|path| {
                path.move_to(points[0]);
                for point in &points[1..] {
                    path.line_to(*point);
                }
            });
            frame.stroke(
                &line,
                Stroke::default().with_color(PALETTE[0]).with_width(2.5),
            );
            for (index, point) in points.into_iter().enumerate() {
                frame.fill(
                    &Path::circle(point, if self.is_selected(index) { 6.5 } else { 3.5 }),
                    PALETTE[0],
                );
            }
        } else {
            let hover = cursor.position_in(bounds).and_then(|position| {
                self.mark_at(bounds.size(), position)
                    .map(|index| (index, position))
            });
            self.draw_marks(
                &mut frame,
                theme,
                bounds.size(),
                hover.map(|(index, _)| index),
            );
            if let Some((index, position)) = hover {
                self.draw_tooltip(&mut frame, theme, bounds.size(), index, position);
            }
        }
        vec![frame.into_geometry()]
    }
}
impl Chart {
    fn mark_at(&self, size: Size, position: Point) -> Option<usize> {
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

    fn draw_marks(&self, frame: &mut Frame, theme: &Theme, size: Size, hovered: Option<usize>) {
        let mid = size.height / 2.;
        let palette = crate::design::palette(theme);
        let ink = svg_color(palette.ink);
        let mut marks = String::new();
        if self.kind == "donut" {
            let radius = donut_radius(size);
            let center_x = size.width / 2.;
            let circumference = radius * TAU;
            for (index, (start, end)) in self.arc_ranges().into_iter().enumerate() {
                let length = (end - start) * radius;
                if length <= 0. {
                    continue;
                }
                let color = svg_color(self.mark_color(index, hovered, palette.ink));
                let thickness = self.ring_width(index);
                let _ = write!(
                    marks,
                    r#"<circle cx="{center_x}" cy="{mid}" r="{radius}" fill="none" stroke="{color}" stroke-width="{thickness}" stroke-dasharray="{length} {circumference}" stroke-dashoffset="{}"/>"#,
                    -start * radius,
                );
            }
        } else {
            let border = svg_color(palette.border);
            for (y, width) in [(12., 1.), (mid, 1.5), (size.height - 12., 1.)] {
                let _ = write!(
                    marks,
                    r#"<path d="M 0 {y} H {}" stroke="{border}" stroke-width="{width}"/>"#,
                    size.width
                );
            }
            for (index, rect) in self.bar_rectangles(size) {
                if rect.height <= 0. {
                    continue;
                }
                let color = svg_color(self.mark_color(index, hovered, palette.ink));
                let stroke = if self.is_selected(index) {
                    ink.as_str()
                } else {
                    "none"
                };
                let _ = write!(
                    marks,
                    r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{color}" stroke="{stroke}" stroke-width="2"/>"#,
                    rect.x, rect.y, rect.width, rect.height,
                );
            }
        }
        // Render the plot as one image so the Windows software renderer composites every mark.
        draw_svg(frame, Rectangle::with_size(size), &marks);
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
        frame: &mut Frame,
        theme: &Theme,
        size: Size,
        index: usize,
        cursor: Point,
    ) {
        use crate::design::{palette, REGULAR, SEMIBOLD};

        const GAP: f32 = 8.;
        const HEIGHT: f32 = 54.;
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
        let x = if cursor.x + width + 2. * GAP <= size.width {
            cursor.x + GAP
        } else {
            (cursor.x - width - GAP).max(GAP)
        };
        let y = if cursor.y + HEIGHT + 2. * GAP <= size.height {
            cursor.y + GAP
        } else {
            (cursor.y - HEIGHT - GAP).max(GAP)
        };
        let paper = svg_color(palette.paper);
        let border = svg_color(palette.border);
        let swatch = svg_color(self.colors[index]);
        let backdrop = format!(
            r#"<rect x="0.5" y="0.5" width="{}" height="{}" rx="8" fill="{paper}" stroke="{border}"/><circle cx="15" cy="18" r="4" fill="{swatch}"/>"#,
            width - 1.,
            HEIGHT - 1.,
        );
        draw_svg(
            frame,
            Rectangle::new(Point::new(x, y), Size::new(width, HEIGHT)),
            &backdrop,
        );
        frame.fill_text(canvas::Text {
            content: label,
            position: Point::new(x + 26., y + 8.),
            color: palette.ink,
            font: SEMIBOLD,
            size: 15.0.into(),
            shaping: text::Shaping::Advanced,
            ..canvas::Text::default()
        });
        frame.fill_text(canvas::Text {
            content: value.clone(),
            position: Point::new(x + 26., y + 29.),
            color: palette.muted,
            font: REGULAR,
            size: 14.0.into(),
            shaping: text::Shaping::Advanced,
            ..canvas::Text::default()
        });
    }

    fn bar_rectangles(&self, size: Size) -> Vec<(usize, Rectangle)> {
        if self.kind == "stacked bar" {
            return self.segments(size);
        }
        let mid = size.height / 2.;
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
                let height = cell.amount as f32 / max * (mid - 12.);
                (
                    index,
                    Rectangle::new(
                        Point::new(band * (index as f32 + 0.19), mid - height.max(0.)),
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
        let mid = bounds.height / 2.;
        let max = stack_extent(&self.cells).max(1) as f32;
        let mut rectangles = Vec::new();
        for (i, indices) in groups.iter().enumerate() {
            let mut up = mid;
            let mut down = mid;
            for &index in indices {
                let amount = self.cells[index].amount;
                let height = amount.unsigned_abs() as f32 / max * (mid - 12.);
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

fn svg_color(color: Color) -> String {
    let [r, g, b, _] = color.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn draw_svg(frame: &mut Frame, bounds: Rectangle, contents: &str) {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}">{contents}</svg>"#,
        bounds.width, bounds.height,
    );
    frame.draw_svg(
        bounds,
        iced::advanced::svg::Svg::new(svg::Handle::from_memory(svg.into_bytes())),
    );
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

        let (_, message) = chart.update(
            &mut (),
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Rectangle::with_size(size),
            mouse::Cursor::Available(Point::new(150., 60.)),
        );
        assert!(
            matches!(message, Some(Message::SelectReportPoint(source, point))
            if source == "spending" && point.row == "category-1")
        );
    }
}

pub struct Forecast {
    pub points: Vec<mizan_core::ForecastPoint>,
    pub accent: Color,
    pub show_scenario: bool,
}

pub const BASELINE: Color = Color::from_rgb(0.42, 0.50, 0.48);

impl Program<Message> for Forecast {
    type State = ();
    fn draw(
        &self,
        _: &(),
        renderer: &iced::Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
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
        let geometry = |is_delta| {
            Path::new(|path| {
                for (i, p) in self.points.iter().enumerate() {
                    let amount = if is_delta { p.scenario } else { p.baseline };
                    let x = 10.
                        + i as f32 * (bounds.width - 20.) / (self.points.len() - 1).max(1) as f32;
                    let y = bounds.height
                        - 12.
                        - ((amount - low) as f32 / span) * (bounds.height - 24.);
                    if i == 0 {
                        path.move_to(Point::new(x, y));
                    } else {
                        path.line_to(Point::new(x, y));
                    }
                }
            })
        };
        frame.stroke(
            &geometry(false),
            Stroke::default().with_color(BASELINE).with_width(2.),
        );
        if self.show_scenario {
            frame.stroke(
                &geometry(true),
                Stroke::default().with_color(self.accent).with_width(2.5),
            );
        }
        vec![frame.into_geometry()]
    }
}
