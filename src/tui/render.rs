use super::{
    App, Focus, Tab,
    chrome::{self, Look, Pane},
    mouse::ListHit,
    safe_text,
    theme::{self, Group, HELP, HELP_ONLY, Hint, REQUIRED, hint},
};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Paragraph, Wrap},
};
pub fn render(frame: &mut Frame, app: &App) {
    *app.hits.borrow_mut() = Default::default();
    mode(frame, app);
    if app.help {
        theme::help(frame, &help_hints(app), &app.help_scroll);
    }
}
/// Every binding of the current mode: the footer's hints plus help-only ones.
fn help_hints(app: &App) -> Vec<Hint> {
    if let Some(view) = &app.native {
        super::native::hints(app, view)
    } else if let Some(view) = &app.comparison {
        super::comparison::hints(app, view)
    } else {
        hints(app)
    }
}
/// Bindings shared by every mode that can open help.
pub(super) fn common_hints(hints: &mut Vec<Hint>, app: &App) {
    if app.active {
        hints.push(hint(Group::Run, "c", "cancel", REQUIRED));
    }
    hints.push(HELP);
    hints.push(hint(Group::Run, "q", "quit", REQUIRED));
    hints.push(hint(Group::Run, "Ctrl-C", "exit immediately", HELP_ONLY));
}
/// Dirty-draft preview keys, shared by recipe and suite previews.
pub(super) fn draft_hints() -> Vec<Hint> {
    vec![
        hint(Group::Editing, "e", "edit", REQUIRED),
        hint(Group::Editing, "d", "discard", REQUIRED),
        hint(Group::Run, "q", "discard/quit", REQUIRED),
        hint(
            Group::Run,
            "r/p/s",
            "disabled until Save Copy or discard",
            1,
        ),
        HELP,
    ]
}
/// Editor keys, listed in help only: `?` is literal text inside the editor.
pub(super) fn editor_hints(hints: &mut Vec<Hint>) {
    hints.push(hint(Group::Editing, "e", "edit raw TOML", 2));
    for (key, label) in [
        ("Ctrl-T", "validate draft (in editor)"),
        ("Ctrl-S", "Save Copy (in editor)"),
        ("Esc", "close editor, keep draft"),
    ] {
        hints.push(hint(Group::Editing, key, label, HELP_ONLY));
    }
}
fn mode(frame: &mut Frame, app: &App) {
    if super::native::render(frame, app) {
        return;
    }
    if super::preview_edit::render(frame, app) {
        return;
    }
    if app.comparison.is_some() {
        super::comparison::render(frame, app);
        return;
    }
    let look = Look::of(frame);
    let columns = frame.area().width;
    let side = app
        .report
        .as_ref()
        .and_then(|_| side_column(app, columns, look));
    let (screen, status, right) = header(app, columns, side.is_some());
    let header = chrome::header(screen, status, right, columns);
    let footer = theme::footer(&footer_status(app), &hints(app), columns.saturating_sub(1));
    let main = chrome::frame(frame, header, footer, look);
    if app.report.is_some() {
        report(frame, app, main, side, look);
    } else if app.has_started() {
        document(
            frame,
            app,
            main,
            "Live evidence",
            Paragraph::new(app.pending_text()),
            look,
        );
    } else if columns < chrome::WIDE || !preview_panels(frame, app, main, look) {
        let title = if super::preview_edit::dirty(app) {
            "ACCEPTED recipe preview (draft UNSAVED)"
        } else {
            "Recipe / command and environment preview"
        };
        document(
            frame,
            app,
            main,
            title,
            Paragraph::new(app.preview_lines()),
            look,
        );
    }
}
/// One scrolling pane over the whole screen.
pub(super) fn document(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    title: &str,
    body: Paragraph<'static>,
    look: Look,
) {
    let pane = Pane::new(area, look);
    chrome::draw(frame, &[pane], look);
    let (head, rest) = pane.parts(look);
    let body = body.wrap(Wrap { trim: false });
    let more = chrome::more_below(body.line_count(rest.width.max(1)), rest.height, app.scroll);
    frame.render_widget(chrome::heading(title, more, true, look), head);
    frame.render_widget(body.scroll((app.scroll, 0)), rest);
    chrome::extend_sunken(frame, rest);
    app.hits.borrow_mut().scroll = Some(area);
}
/// Widths of the column with the run and its checks. In the wide one a run id
/// and the longest stage names of the engine fit beside their labels.
const SIDE: u16 = 38;
const WIDE_SIDE: u16 = 48;
/// Whether the run and its checks get that column: only when it fits whole and
/// leaves the evidence readable. Otherwise the header carries both.
fn side_column(app: &App, width: u16, look: Look) -> Option<u16> {
    let gaps = if look.filled { 4 } else { 0 };
    let selector = selector_width(&selector_rows(app), width, look);
    [WIDE_SIDE, SIDE].into_iter().find(|side| {
        let rest = side + gaps + selector;
        look.tall && width >= chrome::WIDE && width.saturating_sub(rest) >= chrome::READABLE
    })
}
/// The preview in panels. Draws nothing and returns false when a side panel
/// would cut off part of the recipe or squeeze the commands; the single column
/// can always scroll.
fn preview_panels(frame: &mut Frame, app: &App, area: Rect, look: Look) -> bool {
    let Some(panels) = super::preview_doc::panels(app) else {
        return false;
    };
    let columns = chrome::split(
        area,
        Direction::Horizontal,
        &[
            Constraint::Length(40),
            Constraint::Min(1),
            Constraint::Length(super::preview_doc::ENVIRONMENT + 6),
        ],
        look,
    );
    let text =
        |doc: &super::preview_doc::Doc| Paragraph::new(doc.lines()).wrap(Wrap { trim: false });
    let needs = |doc: &super::preview_doc::Doc, column: Rect| {
        // The last line only ends the one before it.
        text(doc).line_count(Pane::new(column, look).inner.width.max(1)) as u16
    };
    let chrome_rows = look.edges() + look.heading();
    let top = needs(&panels.selection, columns[0]).max(needs(&panels.environment, columns[2]))
        + chrome_rows;
    let below =
        needs(&panels.container, columns[0]).max(needs(&panels.observe, columns[2])) + chrome_rows;
    if columns[1].width < chrome::READABLE || top + below + 1 > area.height {
        return false;
    }
    let rows = |column| {
        chrome::split(
            column,
            Direction::Vertical,
            &[Constraint::Length(top), Constraint::Min(1)],
            look,
        )
    };
    let (left, right) = (rows(columns[0]), rows(columns[2]));
    let title = if super::preview_edit::dirty(app) {
        "Accepted steps"
    } else {
        "Steps"
    };
    let parts = [
        ("Will run", left[0], &panels.selection),
        ("Container", left[1], &panels.container),
        (title, columns[1], &panels.steps),
        ("Environment", right[0], &panels.environment),
        ("Observe", right[1], &panels.observe),
    ]
    .map(|(title, outer, doc)| (title, Pane::new(outer, look), doc));
    chrome::draw(frame, &parts.map(|(_, pane, _)| pane), look);
    for (i, (title, pane, doc)) in parts.into_iter().enumerate() {
        let steps = i == 2;
        let (head, body) = pane.parts(look);
        let scroll = if steps { app.scroll } else { 0 };
        let text = text(doc);
        let more = chrome::more_below(text.line_count(body.width.max(1)), body.height, scroll);
        frame.render_widget(chrome::heading(title, more, steps, look), head);
        frame.render_widget(text.scroll((scroll, 0)), body);
        chrome::extend_sunken(frame, body);
    }
    app.hits.borrow_mut().scroll = Some(columns[1]);
    true
}
/// Height of the top row of panes: what its fullest list needs, at most half.
pub(super) fn top_height(area: Rect, longest: usize, look: Look) -> u16 {
    let chrome_rows = look.edges() + look.heading();
    let needed = u16::try_from(longest).unwrap_or(u16::MAX);
    needed
        .saturating_add(chrome_rows)
        .min(area.height / 2)
        .max(chrome_rows + 1)
}
fn report(frame: &mut Frame, app: &App, area: Rect, side: Option<u16>, look: Look) {
    let rows = selector_rows(app);
    let split = |area, direction, constraints: &[Constraint]| {
        chrome::split(area, direction, constraints, look)
    };
    if area.width < chrome::NARROW {
        // Stacked: both selectors in a strip, then the evidence.
        let strip = look.edges() + 1 + 2;
        let areas = split(
            area,
            Direction::Vertical,
            &[Constraint::Length(strip), Constraint::Min(1)],
        );
        let strip = split(
            areas[0],
            Direction::Horizontal,
            &[
                Constraint::Length(scenario_width(&rows, area.width, look)),
                Constraint::Min(1),
            ],
        );
        let detail_width = Pane::new(areas[1], look).inner.width;
        let records = record_count(app, detail_width);
        let evidence = split(
            areas[1],
            Direction::Vertical,
            &[
                Constraint::Length(top_height(areas[1], records, look)),
                Constraint::Min(1),
            ],
        );
        let panes = [strip[0], strip[1], evidence[0], evidence[1]].map(|r| Pane::new(r, look));
        chrome::draw(frame, &panes, look);
        // No row to spare for air under the headings in the strip.
        let tight = Look {
            tall: false,
            ..look
        };
        selectors(frame, app, [panes[0], panes[1]], rows, tight);
        evidence_panes(frame, app, panes[2], panes[3], look);
        return;
    }
    let mut constraints = vec![
        Constraint::Length(selector_width(&rows, area.width, look)),
        Constraint::Min(1),
    ];
    constraints.extend(side.map(Constraint::Length));
    let columns = split(area, Direction::Horizontal, &constraints);
    let records = record_count(app, Pane::new(columns[1], look).inner.width);
    let run = columns.get(2).map_or_else(Vec::new, |column| {
        run_panel(app, Pane::new(*column, look).inner.width)
    });
    let longest = rows.scenarios.len().max(records).max(run.len());
    let top = top_height(area, longest, look);
    let panes = columns
        .iter()
        .flat_map(|column| {
            split(
                *column,
                Direction::Vertical,
                &[Constraint::Length(top), Constraint::Min(1)],
            )
        })
        .map(|r| Pane::new(r, look))
        .collect::<Vec<_>>();
    chrome::draw(frame, &panes, look);
    selectors(frame, app, [panes[0], panes[1]], rows, look);
    evidence_panes(frame, app, panes[2], panes[3], look);
    if side.is_some() {
        let total = app.report.as_ref().map_or(0, |r| {
            counts(r).iter().map(|(_, count)| count).sum::<usize>()
        });
        for (pane, title, note, lines) in [
            (panes[4], "Run", String::new(), run),
            (panes[5], "Checks", total.to_string(), checks_panel(app)),
        ] {
            let (head, body) = pane.parts(look);
            frame.render_widget(chrome::heading(title, &note, false, look), head);
            frame.render_widget(Paragraph::new(lines), body);
        }
    }
}
fn fact(label: &str, value: Span<'static>) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:<FACT_LABEL$}"), theme::dim()),
        value,
    ])
}
const FACT_LABEL: usize = 12;
/// A fact whose value goes indented below its label, over as many lines as it
/// needs, when it does not fit beside it.
fn long_fact(label: &str, value: &str, width: u16) -> Vec<Line<'static>> {
    let value = projection(value, 256).replace(['\n', '\t'], " ");
    let width = usize::from(width).max(1);
    if FACT_LABEL + Span::raw(value.as_str()).width() <= width {
        return vec![fact(label, Span::raw(value))];
    }
    const INDENT: &str = "  ";
    let mut lines = vec![fact(label, Span::raw(""))];
    let mut row = String::from(INDENT);
    for c in value.chars() {
        row.push(c);
        if Span::raw(row.as_str()).width() > width {
            row.pop();
            lines.push(Line::raw(std::mem::replace(&mut row, INDENT.into())));
            row.push(c);
        }
    }
    lines.push(Line::raw(row));
    lines
}
/// What the evidence on screen belongs to.
pub(super) fn run_panel(app: &App, width: u16) -> Vec<Line<'static>> {
    let Some(report) = &app.report else {
        return vec![];
    };
    let long = |label, value: &str| long_fact(label, value, width);
    let word = super::live_outcome_word(app);
    let (_, color) = theme::status(&word);
    let mut lines = vec![fact(
        "result",
        Span::styled(super::safe_text(&word), theme::tone(color)),
    )];
    if let Some(scenario) = app.scenario() {
        lines.extend(long("profile", &scenario.profile.to_string()));
        lines.extend(long("scenario", &scenario.scenario.to_string()));
    }
    if let Some(elapsed) = app.run_clock() {
        lines.push(fact("time", Span::raw(clock(elapsed))));
    }
    lines.extend(long("id", &report.run_id));
    // Last: its name has no fixed length, and the selector shows it as well.
    if let Some(stage) = app.scenario().and_then(|s| s.stages.get(app.stage_index)) {
        lines.extend(long("stage", &stage.name));
    }
    lines
}
fn counts(report: &crate::model::RunReport) -> [(&'static str, usize); 5] {
    let c = report.counts();
    [
        ("passed", c.passed_checks),
        ("failed", c.failed_checks),
        ("review", c.review_findings),
        ("incomplete", c.incomplete_checks),
        ("skipped", c.skipped_checks),
    ]
}
fn count_style(word: &str, count: usize) -> Style {
    if count == 0 {
        theme::dim()
    } else {
        theme::tone(theme::status(word).1)
    }
}
pub(super) fn checks_panel(app: &App) -> Vec<Line<'static>> {
    let Some(report) = &app.report else {
        return vec![];
    };
    let mut lines = counts(report)
        .into_iter()
        .map(|(word, count)| {
            fact(
                word,
                Span::styled(count.to_string(), count_style(word, count)),
            )
        })
        .collect::<Vec<_>>();
    let (key, does) = if app.active {
        ("c", " cancels this run")
    } else {
        ("f", " jumps to the next problem")
    };
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled(key, theme::accent()),
        Span::styled(does, theme::dim()),
    ]));
    lines
}
type Header = (&'static str, Vec<Span<'static>>, Vec<Vec<Span<'static>>>);
/// Screen name, outcome or activity, and the counts and run id unless they
/// have a side column.
fn header(app: &App, width: u16, side: bool) -> Header {
    let Some(report) = &app.report else {
        return if app.has_started() {
            let mut status = run_activity(app);
            if status.is_empty() {
                status.push(theme::status_word(&super::live_outcome_word(app), true));
            }
            ("live run", status, vec![])
        } else if super::preview_edit::dirty(app) {
            let notice = "UNSAVED draft — accepted preview below; no commands executed";
            let style = theme::warning().add_modifier(Modifier::BOLD);
            ("preview", vec![Span::styled(notice, style)], vec![])
        } else {
            let name = app.recipe.as_ref().map_or(String::new(), |r| {
                projection(&r.recipe.name, 128).replace(['\n', '\t'], " ")
            });
            let notice = Span::styled("Preview — no commands executed", theme::dim());
            ("preview", vec![Span::raw(name)], vec![vec![notice]])
        };
    };
    // While a run is active the report is partial; its activity says so
    // instead of its provisional "incomplete" outcome.
    let activity = run_activity(app);
    let status = if app.active && !activity.is_empty() {
        activity
    } else {
        let mut status = vec![theme::status_word(&super::live_outcome_word(app), true)];
        if !activity.is_empty() {
            status.push(Span::raw("   "));
            status.extend(activity);
        }
        status
    };
    let right = if side {
        let stages = app.scenario().map_or(0, |s| s.stages.len());
        if stages == 0 {
            vec![]
        } else {
            // During a run neither number is progress: the list still grows.
            let (label, total) = if app.active {
                ("selected stage ", String::new())
            } else {
                ("stage ", format!(" of {stages}"))
            };
            vec![vec![
                Span::styled(label, theme::dim()),
                Span::styled(
                    (app.stage_index + 1).to_string(),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled(total, theme::dim()),
            ]]
        }
    } else {
        let mut spans = Vec::new();
        for (word, count) in counts(report) {
            if !spans.is_empty() {
                spans.push(Span::raw("  "));
            }
            // The outcome already carries the glyph; counts use colour only.
            spans.push(Span::styled(
                format!("{word} {count}"),
                count_style(word, count),
            ));
        }
        let budget = (width as usize).saturating_sub(16) / 2;
        let id = projection(&report.run_id, 256).replace(['\n', '\t'], " ");
        let id = if id.chars().count() > budget {
            let tail = id
                .chars()
                .rev()
                .take(budget.saturating_sub(1))
                .collect::<Vec<_>>();
            format!("…{}", tail.into_iter().rev().collect::<String>())
        } else {
            id
        };
        let mut right = vec![spans];
        if budget >= 6 {
            right.push(vec![Span::styled(
                format!("run {}", safe_text(&id)),
                theme::secondary(),
            )]);
        }
        right
    };
    let screen = if app.active { "live run" } else { "report" };
    (screen, status, right)
}
pub(super) fn clock(elapsed: std::time::Duration) -> String {
    let secs = elapsed.as_secs();
    if secs >= 3600 {
        format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
    } else {
        format!("{}:{:02}", secs / 60, secs % 60)
    }
}
/// A spinner frame that advances with the run clock (the loop redraws ~20/s).
pub(super) fn spinner(elapsed: std::time::Duration) -> &'static str {
    const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    FRAMES[(elapsed.as_millis() / 100 % FRAMES.len() as u128) as usize]
}
/// The stage the persisted report shows as running, wherever the selection is;
/// otherwise what the latest engine event named (the report can lag behind).
fn running_stage(app: &App) -> Option<(String, Option<String>)> {
    let one_line = |text: &str| projection(text, 64).replace(['\n', '\t'], " ");
    app.report
        .as_ref()
        .and_then(|report| {
            report.scenarios.iter().find_map(|s| {
                s.stages
                    .iter()
                    .find(|stage| stage.outcome == crate::model::StageOutcome::Running)
                    .map(|stage| {
                        (
                            format!("{}/{}", s.profile, s.scenario),
                            Some(one_line(&stage.name)),
                        )
                    })
            })
        })
        .or_else(|| {
            app.live_stage.as_ref().map(|(id, stage)| {
                // Name a known scenario the same way the selector does.
                let scenario = app
                    .report
                    .as_ref()
                    .and_then(|r| r.scenarios.iter().find(|s| s.id == *id))
                    .map_or_else(|| one_line(id), |s| format!("{}/{}", s.profile, s.scenario));
                (scenario, stage.as_deref().map(one_line))
            })
        })
}
/// Header suffix: what is running now and for how long, or the final duration.
fn run_activity(app: &App) -> Vec<Span<'static>> {
    let Some(elapsed) = app.run_clock() else {
        return vec![];
    };
    let mut spans = vec![];
    if app.active {
        let accent = theme::mint();
        spans.push(Span::styled(format!("{} ", spinner(elapsed)), accent));
        match running_stage(app) {
            Some((scenario, Some(stage))) => {
                spans.push(Span::styled(format!("{} · ", safe_text(&scenario)), accent));
                spans.push(Span::styled(
                    safe_text(&stage),
                    accent.add_modifier(Modifier::BOLD),
                ));
            }
            Some((scenario, None)) => {
                spans.push(Span::styled(format!("{} · ", safe_text(&scenario)), accent));
                spans.push(Span::styled("between stages", accent));
            }
            None => spans.push(Span::styled("running", accent)),
        }
        spans.push(Span::styled(format!("  {}", clock(elapsed)), theme::dim()));
    } else {
        spans.push(Span::styled(
            format!("ran {}", clock(elapsed)),
            theme::dim(),
        ));
    }
    spans
}
fn footer_status(app: &App) -> String {
    if super::preview_edit::dirty(app) {
        "UNSAVED draft".into()
    } else if app.editing_filter {
        format!(
            "Filter (Enter/Esc apply): {}_",
            projection(&app.filter_draft, 512)
        )
    } else {
        projection(&app.status, 512)
    }
}
/// Only keys that act in the current mode and focus.
/// Help-only entries (`HELP_ONLY`) complete the `?` overlay from the same list.
pub(super) fn hints(app: &App) -> Vec<Hint> {
    use Group::*;
    if super::preview_edit::dirty(app) {
        return draft_hints();
    }
    if app.editing_filter {
        return vec![];
    }
    let mut hints = Vec::new();
    if app.report.is_some() {
        // Chunk and log hints describe the current selection, not the last frame.
        app.viewport.borrow_mut().update(app, None);
    }
    if app.report.is_none() {
        if !app.has_started() {
            if app.recipe.is_some() && !app.work_consumed {
                hints.push(hint(Run, "r", "run", REQUIRED));
                hints.push(hint(Run, "p", "profiles", REQUIRED));
                hints.push(hint(Run, "s", "scenarios", REQUIRED));
            }
            hints.push(hint(Navigate, "↑↓/PgUp/Dn", "scroll", 3));
            hints.push(hint(Navigate, "j/k", "scroll a line", HELP_ONLY));
            if super::preview_edit::eligible(app) {
                editor_hints(&mut hints);
            }
        } else {
            hints.push(hint(Navigate, "PgUp/Dn", "scroll", 3));
        }
    } else {
        hints.push(hint(Navigate, "Tab/Enter", "focus", REQUIRED));
        if app.focus != Focus::Scenario {
            hints.push(hint(Navigate, "Esc", "back", 5));
        }
        if app.focus == Focus::Evidence {
            hints.push(hint(Evidence, "←→", "tabs", 1));
        } else {
            hints.push(hint(Evidence, "←→", "tabs (evidence focus)", HELP_ONLY));
        }
        hints.push(hint(Navigate, "↑↓", "select", 2));
        hints.push(hint(Navigate, "j/k", "select", HELP_ONLY));
        hints.push(hint(Navigate, "Home/End", "first/last row", HELP_ONLY));
        hints.push(hint(Evidence, "/", "filter", 3));
        hints.push(hint(Navigate, "f/F", "next/prev problem", 7));
        hints.push(hint(Evidence, "y", "copy record (OSC 52)", HELP_ONLY));
        let view = app.viewport.borrow();
        let chunks = view.has_chunks();
        hints.push(hint(
            Evidence,
            "[ ]",
            if chunks {
                "chunks"
            } else {
                "previous/next chunk"
            },
            if chunks { 2 } else { HELP_ONLY },
        ));
        hints.push(hint(Evidence, "PgUp/Dn", "scroll", 4));
        let log = app.tab == Tab::Logs && view.selected_log;
        hints.push(hint(
            Logs,
            "m",
            if log {
                "metadata"
            } else {
                "raw/metadata (selected log)"
            },
            if log { 3 } else { HELP_ONLY },
        ));
        hints.push(hint(
            Logs,
            "^Home/End",
            if log { "log" } else { "first/last log chunk" },
            if log { 6 } else { HELP_ONLY },
        ));
    }
    common_hints(&mut hints, app);
    hints
}
/// Bounded (<= 64 each) scenario and stage rows with their status words, plus
/// the window starts.
pub(super) struct SelectorRows {
    scenario_start: usize,
    stage_start: usize,
    scenarios: Vec<(String, String)>,
    stages: Vec<(String, String)>,
}
fn longest(rows: &[(String, String)], look: Look) -> usize {
    rows.iter()
        .map(|(name, word)| {
            let word = if theme::names_status(word, look) {
                word.len() + 1
            } else {
                0
            };
            Span::raw(safe_text(name)).width() + word
        })
        .max()
        .unwrap_or(0)
}
/// Left column wide enough for its longest visible row, kept between 22% and
/// 45% of the width.
fn selector_width(rows: &SelectorRows, width: u16, look: Look) -> u16 {
    let longest = longest(&rows.scenarios, look).max(longest(&rows.stages, look));
    // Glyph, then padding on both sides, or the marker and both lines.
    let around = if look.filled { 2 } else { 6 } + 2 * usize::from(look.pad);
    let needed = u16::try_from(longest + around).unwrap_or(u16::MAX);
    // Widen past the former fixed 30 columns only while the evidence side keeps
    // at least 70, so one-line evidence records never wrap sooner than before.
    let high = (width * 45 / 100).min(width.saturating_sub(70)).max(30);
    let low = (width * 22 / 100).min(high);
    needed.clamp(low, high)
}
/// Side by side in the stacked strip: scenarios get what their longest row
/// needs, within 25%..35%, and stages the rest.
fn scenario_width(rows: &SelectorRows, width: u16, look: Look) -> u16 {
    let needed = u16::try_from(longest(&rows.scenarios, look) + 6).unwrap_or(u16::MAX);
    let (low, high) = (width / 4, width * 35 / 100);
    needed.clamp(low, high.max(low))
}
fn selector_rows(app: &App) -> SelectorRows {
    let scenario_start = app.scenario_index.saturating_sub(32).min(
        app.report
            .as_ref()
            .map_or(0, |r| r.scenarios.len())
            .saturating_sub(64),
    );
    let stage_start = app.stage_index.saturating_sub(32).min(
        app.scenario()
            .map_or(0, |s| s.stages.len())
            .saturating_sub(64),
    );
    // While live, the executing scenario and stage read "running" instead of
    // their provisional "incomplete"/"pending"; finished rows never change.
    let live = super::app::live_position(app);
    let scenarios = app
        .report
        .as_ref()
        .map(|r| {
            r.scenarios
                .iter()
                .enumerate()
                .skip(scenario_start)
                .take(64)
                .map(|(i, s)| {
                    let word = if live.is_some_and(|(at, _)| at == i) {
                        "running".to_string()
                    } else {
                        s.outcome.to_string()
                    };
                    (format!("{}/{}", s.profile, s.scenario), word)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let stages = app
        .scenario()
        .map(|s| {
            s.stages
                .iter()
                .enumerate()
                .skip(stage_start)
                .take(64)
                .map(|(i, s)| {
                    let word = if live == Some((app.scenario_index, Some(i))) {
                        "running".to_string()
                    } else {
                        s.outcome.to_string()
                    };
                    (projection(&s.name, 256), word)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    SelectorRows {
        scenario_start,
        stage_start,
        scenarios,
        stages,
    }
}
fn selectors(frame: &mut Frame, app: &App, panes: [Pane; 2], rows: SelectorRows, look: Look) {
    let report = app.report.as_ref();
    let lists = [
        (
            "Scenarios",
            report.map_or(0, |r| r.scenarios.len()),
            Focus::Scenario,
            &rows.scenarios,
            rows.scenario_start,
            app.scenario_index,
        ),
        (
            "Stages",
            app.scenario().map_or(0, |s| s.stages.len()),
            Focus::Stage,
            &rows.stages,
            rows.stage_start,
            app.stage_index,
        ),
    ];
    let [scenarios, stages] = std::array::from_fn(|i| {
        let (title, count, focus, rows, start, selected) = lists[i];
        let focused = app.focus == focus;
        let (head, body) = panes[i].parts(look);
        frame.render_widget(
            chrome::heading(title, &count.to_string(), focused, look),
            head,
        );
        let drawn = theme::rows(
            frame,
            panes[i],
            body,
            theme::status_rows(rows, look),
            selected.saturating_sub(start),
            focused,
            look,
        );
        ListHit::drawn(start, drawn)
    });
    let mut hits = app.hits.borrow_mut();
    hits.scenarios = Some(scenarios);
    hits.stages = Some(stages);
}
/// The evidence tabs head the record list; the selected record is below.
fn evidence_panes(frame: &mut Frame, app: &App, records: Pane, detail: Pane, look: Look) {
    let focused = app.focus == Focus::Evidence;
    let (head, _) = records.parts(look);
    let head = tab_row(frame, head, focused, look);
    let counts = app.viewport.borrow_mut().tab_counts(app);
    let filtered = !app.filter.is_empty();
    let active = app.evidence_len();
    let titles = Tab::ALL.iter().zip(counts).map(|(tab, count)| {
        let name = match tab {
            Tab::Stages => "Stages",
            Tab::Findings => "Findings",
            Tab::Files => "Files",
            Tab::Commands => "Commands",
            Tab::Logs => "Logs",
        };
        // Under a filter only the active tab's matching count is known.
        let count = if *tab == app.tab {
            Some(active)
        } else if filtered {
            None
        } else {
            Some(count)
        };
        let mut spans = vec![Span::raw(name)];
        if let Some(count) = count {
            spans.push(Span::styled(format!(" {count}"), theme::secondary()));
        }
        Line::from(spans)
    });
    let mut titles = titles.collect::<Vec<_>>();
    // Preserve the filtered count on the active tab before hiding neighbours.
    if titles.iter().map(|t| t.width() + 3).sum::<usize>() > head.width as usize + 1 {
        for (i, title) in titles.iter_mut().enumerate() {
            if i != app.tab.index() {
                title.spans.truncate(1);
            }
        }
    }
    app.hits.borrow_mut().tabs = theme::tabs(frame, head, titles, app.tab.index())
        .into_iter()
        .map(|(rect, i)| (rect, Tab::ALL[i]))
        .collect();
    record_panes(frame, app, records, detail, focused, look);
}
/// Where tab titles go in a heading row. Titles bring a column of padding of
/// their own, so they start one column early to line up with the text below.
pub(super) fn tab_row(frame: &mut Frame, head: Rect, focused: bool, look: Look) -> Rect {
    if look.filled {
        let by = look.pad.min(1).min(head.x);
        return Rect {
            x: head.x - by,
            width: head.width + by,
            ..head
        };
    }
    if !focused || head.width < 4 {
        return head;
    }
    frame.render_widget(Span::styled("▶", theme::accent()), head);
    Rect {
        x: head.x + 1,
        width: head.width - 1,
        ..head
    }
}
/// All strings in outer chrome are bounded before interpolation/sanitization.
pub(super) fn projection(text: &str, bytes: usize) -> String {
    super::evidence::Record::Text(text).summary(bytes)
}
/// Rows the record list has loaded for a detail pane of this text width.
pub(super) fn record_count(app: &App, width: u16) -> usize {
    let mut view = app.viewport.borrow_mut();
    view.update(app, Some(width));
    view.rows.len()
}
/// The record list below a heading the caller draws, and the selected record.
pub(super) fn record_panes(
    frame: &mut Frame,
    app: &App,
    records: Pane,
    detail: Pane,
    focused: bool,
    look: Look,
) {
    let mut view = app.viewport.borrow_mut();
    let count = view.len(app);
    let selected = app.evidence_index.min(count.saturating_sub(1));
    // Flattening is restricted to <=64 already bounded projections. The selected
    // detail retains every newline and is separately chunked without elision.
    // Highlighting scans only these bounded rows and the one visible chunk.
    let needle = theme::needle(&app.filter);
    let rows = view
        .rows
        .iter()
        .map(|row| {
            (
                None,
                theme::highlighted(row.text.replace('\n', " | "), &needle),
            )
        })
        .collect::<Vec<_>>();
    let (_, body) = records.parts(look);
    let drawn = theme::rows(
        frame,
        records,
        body,
        rows,
        selected.saturating_sub(view.start),
        focused,
        look,
    );
    {
        let mut hits = app.hits.borrow_mut();
        hits.records = Some(ListHit::drawn(view.start, drawn));
        hits.scroll = Some(detail.outer);
    }
    let note = format!(
        "record {} of {count}",
        if count == 0 { 0 } else { selected + 1 }
    );
    let (head, rest) = detail.parts(look);
    // Same line split as `Text::from(&str)`, so wrapping and scroll bounds match.
    let body = if needle.is_empty() {
        Text::from(view.body.as_str())
    } else {
        Text::from(
            view.body
                .lines()
                .map(|line| theme::highlighted(line.to_owned(), &needle))
                .collect::<Vec<_>>(),
        )
    };
    let body = Paragraph::new(body).wrap(Wrap { trim: false });
    let label =
        Paragraph::new(Span::styled(view.label.clone(), theme::dim())).wrap(Wrap { trim: false });
    let label_height = label.line_count(rest.width.max(1)).clamp(1, 2) as u16;
    let [text, _, foot] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(look.tall.into()),
        Constraint::Length(label_height),
    ])
    .areas(rest);
    let lines = body.line_count(text.width.max(1));
    let maximum = lines
        .saturating_sub(text.height as usize)
        .min(u16::MAX as usize) as u16;
    let scroll = view.scroll.min(maximum);
    let more = chrome::more_below(lines, text.height, scroll);
    let gap = if more.is_empty() { "" } else { "  " };
    let note = format!("{note}{gap}{more}");
    frame.render_widget(chrome::heading("Detail", &note, false, look), head);
    frame.render_widget(body.scroll((scroll, 0)), text);
    frame.render_widget(label, foot);
}
