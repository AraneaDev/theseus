//! Workbench geometry and frame drawing: filled panels where the terminal
//! shows the full palette, one shared line grid everywhere else.
use super::theme;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use std::collections::BTreeMap;

/// Below this many rows, padding and gaps go to content instead.
const TALL: u16 = 30;
/// Below this width the workbench stacks its panes.
pub(super) const NARROW: u16 = 85;
/// From this width there can be side panels, where they leave `READABLE`.
pub(super) const WIDE: u16 = 140;
/// The least width side panels leave to the evidence, or to the commands of a
/// preview.
pub(super) const READABLE: u16 = 70;

/// How one frame is dressed. Copied around instead of re-read, so every pane
/// of a frame agrees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Look {
    pub filled: bool,
    pub tall: bool,
    /// Columns between a pane's edge (or line) and its text.
    pub pad: u16,
}
impl Look {
    pub fn new(frame: Rect, filled: bool) -> Self {
        let roomy = frame.width >= NARROW;
        Self {
            filled,
            tall: frame.height >= TALL,
            pad: match (filled, roomy) {
                (true, true) => 3,
                (true, false) => 1,
                (false, roomy) => roomy.into(),
            },
        }
    }
    pub fn of(frame: &Frame) -> Self {
        Self::new(frame.area(), theme::filled())
    }
    /// Rows a pane spends on its edges.
    pub fn edges(self) -> u16 {
        if !self.filled || self.tall { 2 } else { 0 }
    }
    /// Rows a heading takes, with the empty row below it when there is room.
    pub fn heading(self) -> u16 {
        if self.tall { 2 } else { 1 }
    }
}

/// One pane: everything it covers, and where its text goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Pane {
    pub outer: Rect,
    pub inner: Rect,
}
impl Pane {
    pub fn new(outer: Rect, look: Look) -> Self {
        let line = u16::from(!look.filled);
        let x = (look.pad + line).min(outer.width / 2);
        let y = (look.edges() / 2).min(outer.height / 2);
        // Too low for a row between its lines: the lines stay clean.
        let height = if line == 1 && outer.height < 3 {
            0
        } else {
            outer.height - 2 * y
        };
        Self {
            outer,
            inner: Rect::new(outer.x + x, outer.y + y, outer.width - 2 * x, height),
        }
    }
    /// The heading's row and the rows left below it.
    pub fn parts(self, look: Look) -> (Rect, Rect) {
        let [head, body] =
            Layout::vertical([Constraint::Length(look.heading()), Constraint::Min(0)])
                .areas(self.inner);
        (
            Rect {
                height: head.height.min(1),
                ..head
            },
            body,
        )
    }
}

/// Neighbouring panes: apart by a gap when filled, sharing one line otherwise.
pub(super) fn split(
    area: Rect,
    direction: Direction,
    constraints: &[Constraint],
    look: Look,
) -> Vec<Rect> {
    let shared = u16::try_from(constraints.len().saturating_sub(1)).unwrap_or(0);
    let layout = Layout::new(direction, constraints);
    if look.filled {
        let gap: u16 = match direction {
            Direction::Horizontal => 2,
            Direction::Vertical => look.tall.into(),
        };
        return layout.spacing(gap).split(area).to_vec();
    }
    // Lay out with a column (or row) to spare per shared line, then slide each
    // pane back over its neighbour's edge. Exact, unlike an overlapping solve.
    let mut room = area;
    match direction {
        Direction::Horizontal => room.width = room.width.saturating_add(shared),
        Direction::Vertical => room.height = room.height.saturating_add(shared),
    }
    layout
        .split(room)
        .iter()
        .zip(0..)
        .map(|(pane, i)| {
            let mut pane = *pane;
            match direction {
                Direction::Horizontal => pane.x = pane.x.saturating_sub(i),
                Direction::Vertical => pane.y = pane.y.saturating_sub(i),
            }
            pane.intersection(area)
        })
        .collect()
}

const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const UP: u8 = 4;
const DOWN: u8 = 8;
fn joint(arms: u8) -> &'static str {
    const L: u8 = LEFT;
    const R: u8 = RIGHT;
    const U: u8 = UP;
    const D: u8 = DOWN;
    match arms {
        a if a == L | R => "─",
        a if a == U | D => "│",
        a if a == R | D => "┌",
        a if a == L | D => "┐",
        a if a == R | U => "└",
        a if a == L | U => "┘",
        a if a == R | U | D => "├",
        a if a == L | U | D => "┤",
        a if a == L | R | D => "┬",
        a if a == L | R | U => "┴",
        a if a == L | R | U | D => "┼",
        _ => " ",
    }
}
/// Fill the panes, or draw their outlines as one grid. Every cell collects the
/// arms of all the edges that pass through it, so lines always meet.
pub(super) fn draw(frame: &mut Frame, panes: &[Pane], look: Look) {
    let buffer = frame.buffer_mut();
    if look.filled {
        for pane in panes {
            buffer.set_style(pane.outer, theme::panel_fill());
        }
        return;
    }
    let mut cells = BTreeMap::<(u16, u16), u8>::new();
    for Rect {
        x,
        y,
        width,
        height,
    } in panes.iter().map(|p| p.outer)
    {
        if width < 2 || height < 2 {
            continue;
        }
        let (right, bottom) = (x + width - 1, y + height - 1);
        for row in [y, bottom] {
            for column in x..=right {
                let arms =
                    if column > x { LEFT } else { 0 } | if column < right { RIGHT } else { 0 };
                *cells.entry((column, row)).or_default() |= arms;
            }
        }
        for column in [x, right] {
            for row in y..=bottom {
                let arms = if row > y { UP } else { 0 } | if row < bottom { DOWN } else { 0 };
                *cells.entry((column, row)).or_default() |= arms;
            }
        }
    }
    for (at, arms) in cells {
        if let Some(cell) = buffer.cell_mut(at) {
            cell.set_symbol(joint(arms)).set_style(theme::dim());
        }
    }
}

/// A pane heading in capitals with a quiet note. Without fills the focused
/// pane also gets a marker; with them its selection bar shows focus.
pub(super) fn heading(title: &str, note: &str, focused: bool, look: Look) -> Line<'static> {
    let mut spans = Vec::new();
    if focused && !look.filled {
        spans.push(Span::styled("▶ ", theme::accent()));
    }
    spans.push(Span::styled(
        super::safe_text(title).to_uppercase(),
        theme::secondary().add_modifier(Modifier::BOLD),
    ));
    if !note.is_empty() {
        spans.push(Span::styled(
            format!("  {}", super::safe_text(note)),
            theme::dim(),
        ));
    }
    Line::from(spans)
}

/// The note for text that goes on below its pane.
pub(super) fn more_below(lines: usize, rows: u16, scroll: u16) -> &'static str {
    if lines > usize::from(rows) + usize::from(scroll) {
        "↓ more below"
    } else {
        ""
    }
}
fn width(spans: &[Span<'_>]) -> usize {
    spans.iter().map(Span::width).sum()
}
/// Name, screen and status at the left, then the `right` groups flush right.
/// A group that does not fit moves to a next row whole.
pub(super) fn header(
    screen: &str,
    status: Vec<Span<'static>>,
    right: Vec<Vec<Span<'static>>>,
    columns: u16,
) -> Vec<Line<'static>> {
    const GAP: usize = 3;
    let columns = usize::from(columns);
    let mut rows = vec![(
        vec![
            Span::raw(" "),
            Span::styled("試", theme::accent()),
            Span::styled(" theseus", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled("   ▸ ", theme::mint()),
            Span::styled(screen.to_owned(), theme::dim()),
        ],
        Vec::new(),
    )];
    let groups = std::iter::once((status, false)).chain(right.into_iter().map(|g| (g, true)));
    for (group, flush) in groups.filter(|(group, _)| !group.is_empty()) {
        let (left, end) = rows.last().unwrap();
        // One column stays free at the right edge, like at the left.
        if width(left) + width(end) + GAP + width(&group) + 1 > columns {
            rows.push((vec![Span::raw(" ")], Vec::new()));
        }
        let (left, end) = rows.last_mut().unwrap();
        let side = if flush { end } else { left };
        if width(side) > 1 {
            side.push(Span::raw(" ".repeat(GAP)));
        }
        side.extend(group);
    }
    rows.into_iter()
        .map(|(mut left, end)| {
            if !end.is_empty() {
                let gap = columns.saturating_sub(width(&left) + width(&end) + 1);
                left.push(Span::raw(" ".repeat(gap)));
                left.extend(end);
                left.push(Span::raw(" "));
            }
            Line::from(left)
        })
        .collect()
}

/// Draw the header rows and the key bar; what is left is for the panes.
pub(super) fn frame(
    frame: &mut Frame,
    header: Vec<Line<'static>>,
    footer: Paragraph<'static>,
    look: Look,
) -> Rect {
    let area = frame.area();
    let side = |by| area.inner(Margin::new(by, 0));
    let keys = Rect {
        width: area.width.saturating_sub(1),
        x: area.x + u16::from(area.width > 0),
        ..area
    };
    let air = u16::from(look.tall);
    let below = u16::from(look.tall && look.filled);
    let [head, _, main, _, foot, _] = Layout::vertical([
        Constraint::Length(header.len() as u16),
        Constraint::Length(air),
        Constraint::Min(1),
        Constraint::Length(below),
        Constraint::Length(theme::footer_height(&footer, keys.width)),
        Constraint::Length(below),
    ])
    .areas(area);
    frame.render_widget(Paragraph::new(header), head);
    frame.render_widget(footer, foot.intersection(keys));
    if look.filled && area.width >= NARROW {
        main.intersection(side(2))
    } else {
        main
    }
}
/// Run sunken rows on to the right edge of their pane.
pub(super) fn extend_sunken(frame: &mut Frame, area: Rect) {
    let buffer = frame.buffer_mut();
    for y in area.top()..area.bottom() {
        if (area.left()..area.right()).any(|x| buffer[(x, y)].bg == theme::SUNKEN) {
            for x in area.left()..area.right() {
                buffer[(x, y)].set_bg(theme::SUNKEN);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{
        Terminal,
        backend::TestBackend,
        buffer::Buffer,
        layout::Direction::{Horizontal, Vertical},
        style::Color,
    };

    fn draw(width: u16, height: u16, f: impl Fn(&mut Frame)) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| f(frame)).unwrap();
        terminal.backend().buffer().clone()
    }
    /// The arms (left, right, up, down) of a grid character.
    fn arms(symbol: &str) -> [bool; 4] {
        match symbol {
            "─" => [true, true, false, false],
            "│" => [false, false, true, true],
            "┌" => [false, true, false, true],
            "┐" => [true, false, false, true],
            "└" => [false, true, true, false],
            "┘" => [true, false, true, false],
            "├" => [false, true, true, true],
            "┤" => [true, false, true, true],
            "┬" => [true, true, false, true],
            "┴" => [true, true, true, false],
            "┼" => [true; 4],
            _ => [false; 4],
        }
    }
    /// Three columns, two of them split at rows of their own, beside a single
    /// tall pane: every kind of joint, aligned or not.
    fn sample(area: Rect, look: Look) -> Vec<Pane> {
        let columns = split(
            area,
            Horizontal,
            &[
                Constraint::Percentage(25),
                Constraint::Min(1),
                Constraint::Percentage(25),
            ],
            look,
        );
        let mut panes = Vec::new();
        for (column, top) in [(0, 5), (1, 7)] {
            for pane in split(
                columns[column],
                Vertical,
                &[Constraint::Length(top), Constraint::Min(1)],
                look,
            ) {
                panes.push(Pane::new(pane, look));
            }
        }
        panes.push(Pane::new(columns[2], look));
        panes
    }

    #[test]
    fn line_grid_joints_meet_at_every_size() {
        for width in (30..=224).step_by(7) {
            for height in 12..=58 {
                let look = Look::new(Rect::new(0, 0, width, height), false);
                let area = Rect::new(0, 1, width, height - 2);
                let buffer = draw(width, height, |f| {
                    let panes = sample(area, look);
                    super::draw(f, &panes, look);
                });
                let at = |x: i32, y: i32| {
                    if x < 0 || y < 0 || x >= width.into() || y >= height.into() {
                        [false; 4]
                    } else {
                        arms(buffer[(x as u16, y as u16)].symbol())
                    }
                };
                for y in 0..i32::from(height) {
                    for x in 0..i32::from(width) {
                        let [left, right, up, down] = at(x, y);
                        assert!(!left || at(x - 1, y)[1], "left {x},{y} {width}x{height}");
                        assert!(!right || at(x + 1, y)[0], "right {x},{y} {width}x{height}");
                        assert!(!up || at(x, y - 1)[3], "up {x},{y} {width}x{height}");
                        assert!(!down || at(x, y + 1)[2], "down {x},{y} {width}x{height}");
                    }
                }
                // The outline is closed.
                assert_eq!(buffer[(0, 1)].symbol(), "┌");
                assert_eq!(buffer[(width - 1, 1)].symbol(), "┐");
                assert_eq!(buffer[(0, height - 2)].symbol(), "└");
                assert_eq!(buffer[(width - 1, height - 2)].symbol(), "┘");
            }
        }
    }
    #[test]
    fn filled_grid_draws_panels_with_gaps_and_no_lines() {
        let look = Look::new(Rect::new(0, 0, 160, 40), true);
        let panes = sample(Rect::new(0, 0, 160, 40), look);
        let buffer = draw(160, 40, |f| super::draw(f, &panes, look));
        assert!(buffer.content().iter().all(|c| c.symbol() == " "));
        for y in 0..40 {
            for x in 0..160 {
                let inside = panes.iter().any(|p| p.outer.contains((x, y).into()));
                let expected = if inside {
                    Color::Rgb(25, 29, 38)
                } else {
                    Color::Reset
                };
                assert_eq!(buffer[(x, y)].bg, expected, "{x},{y}");
            }
        }
        assert_eq!(panes[2].outer.x - panes[0].outer.right(), 2, "column gap");
        assert_eq!(panes[1].outer.y - panes[0].outer.bottom(), 1, "row gap");
    }
    #[test]
    fn short_terminals_drop_padding_and_gaps() {
        let height = |rows| {
            let area = Rect::new(0, 0, 100, rows);
            let look = Look::new(area, true);
            let pane = Pane::new(area, look);
            pane.outer.height - pane.inner.height
        };
        assert_eq!((height(29), height(30)), (0, 2));
        let area = Rect::new(0, 0, 100, 29);
        let look = Look::new(area, true);
        let parts = split(
            area,
            Vertical,
            &[Constraint::Length(5), Constraint::Min(1)],
            look,
        );
        assert_eq!(parts[1].y, parts[0].bottom());
    }
    #[test]
    fn tiny_areas_never_panic_or_leave_the_area() {
        for width in 0..8 {
            for height in 0..8 {
                for filled in [false, true] {
                    let area = Rect::new(0, 0, width, height);
                    let look = Look::new(area, filled);
                    for pane in sample(area, look) {
                        assert_eq!(pane.outer.intersection(area), pane.outer);
                        assert_eq!(pane.inner.intersection(pane.outer), pane.inner);
                    }
                }
            }
        }
    }
    fn text(lines: &[Line<'_>]) -> Vec<String> {
        lines.iter().map(ToString::to_string).collect()
    }
    #[test]
    fn header_keeps_status_first_and_wraps_what_does_not_fit() {
        let status = || vec![Span::raw("✓ passed")];
        let right = || vec![vec![Span::raw("34 passed")], vec![Span::raw("run 1234")]];
        let wide = text(&header("report", status(), right(), 80));
        assert_eq!(wide.len(), 1);
        assert!(wide[0].starts_with(" 試 theseus   ▸ report   ✓ passed"));
        assert!(wide[0].ends_with("34 passed   run 1234 "), "{wide:?}");
        assert_eq!(Line::raw(wide[0].clone()).width(), 80);
        let narrow = text(&header("report", status(), right(), 40));
        assert!(narrow[0].contains("theseus") && narrow[0].contains("✓ passed"));
        assert!(narrow[1].contains("34 passed") && narrow[1].contains("run 1234"));
        // A status wider than the first row moves down whole.
        let long = vec![Span::raw("user/upgrade · target_installed:after_checks")];
        let moved = text(&header("live run", long, vec![], 50));
        assert_eq!(
            moved[1].trim(),
            "user/upgrade · target_installed:after_checks"
        );
    }
    #[test]
    fn heading_marks_focus_only_where_colour_cannot() {
        let look = |filled| Look::new(Rect::new(0, 0, 160, 40), filled);
        let heading = |focused, filled| heading("Stages", "17", focused, look(filled)).to_string();
        assert_eq!(heading(true, false), "▶ STAGES  17");
        assert_eq!(heading(false, false), "STAGES  17");
        assert_eq!(heading(true, true), "STAGES  17");
    }
}
