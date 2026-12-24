//! Suite state and workbench rendering; lifecycle execution stays in the shared worker.
use super::{
    App,
    chrome::{self, Look, Pane},
    safe_text,
    theme::{self, HELP_ONLY, Hint, REQUIRED, hint},
};
use crate::comparison::{
    ComparisonReport, LoadedComparison, SuiteManifest, SuiteRunOptions, ValidatedSuite,
};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Rect},
    style::{Modifier, Style},
    text::Span,
    widgets::{Paragraph, Wrap},
};
use std::path::PathBuf;

pub struct ComparisonView {
    pub manifest: SuiteManifest,
    pub suite: Option<ValidatedSuite>,
    pub options: Option<SuiteRunOptions>,
    pub report: Option<ComparisonReport>,
    pub row: usize,
    pub evidence_focus: bool,
}
impl App {
    /// Preview is read-only until an explicit r reaches the shared workbench.
    pub fn comparison_preview(suite: ValidatedSuite, options: SuiteRunOptions) -> Self {
        let mut app = Self::offline(crate::model::RunReport::new("preview"), PathBuf::new());
        app.report = None;
        app.comparison = Some(ComparisonView {
            manifest: suite.manifest.clone(),
            suite: Some(suite),
            options: Some(options),
            report: None,
            row: 0,
            evidence_focus: false,
        });
        app.status = "Comparison preview — r starts the declared suite".into();
        app
    }
    /// Context and source paths must come from comparison::load_document.
    pub fn comparison_offline(document: LoadedComparison, root: PathBuf) -> Self {
        let mut app = Self::offline(crate::model::RunReport::new("comparison"), PathBuf::new());
        app.report = None;
        app.comparison = Some(ComparisonView {
            manifest: document.manifest,
            suite: None,
            options: None,
            report: None,
            row: 0,
            evidence_focus: false,
        });
        app.set_comparison_report(document.report, root);
        app.status = "Offline comparison".into();
        app
    }
    pub fn set_comparison_report(&mut self, report: ComparisonReport, root: PathBuf) {
        self.view_revision = self.view_revision.wrapping_add(1);
        if let Some(view) = &mut self.comparison {
            view.row = view.row.min(report.cells.len().saturating_sub(1));
            view.report = Some(report);
            self.root = if root.file_name().is_some_and(|n| n == "comparison.json") {
                root.parent()
                    .unwrap_or(std::path::Path::new("."))
                    .to_path_buf()
            } else {
                root
            };
        }
    }
}
pub(super) fn input(app: &mut App, key: KeyEvent) {
    let evidence_focus = app.comparison.as_ref().unwrap().evidence_focus;
    match key.code {
        KeyCode::Char('q') => {
            app.quit_requested = true;
            if app.active {
                app.cancel_requested = true;
            }
        }
        KeyCode::Char('c') if app.active => app.cancel_requested = true,
        KeyCode::Char('r')
            if !app.active
                && !app.work_consumed
                && !app.quit_requested
                && app
                    .comparison
                    .as_ref()
                    .is_some_and(|v| v.suite.is_some() && v.report.is_none()) =>
        {
            app.start_requested = true
        }
        KeyCode::Tab => {
            app.comparison.as_mut().unwrap().evidence_focus = !evidence_focus;
            app.scroll = 0;
        }
        KeyCode::PageDown => app.scroll = app.scroll.saturating_add(10),
        KeyCode::PageUp => app.scroll = app.scroll.saturating_sub(10),
        KeyCode::Home
        | KeyCode::End
        | KeyCode::Down
        | KeyCode::Char('j')
        | KeyCode::Up
        | KeyCode::Char('k') => {
            let down = matches!(key.code, KeyCode::Down | KeyCode::Char('j'));
            if app.comparison.as_ref().unwrap().report.is_none() {
                app.scroll = if down {
                    app.scroll.saturating_add(1)
                } else {
                    app.scroll.saturating_sub(1)
                };
                return;
            }
            let len = if evidence_focus {
                app.evidence_len()
            } else {
                app.comparison
                    .as_ref()
                    .unwrap()
                    .report
                    .as_ref()
                    .map_or(0, |r| r.cells.len())
            };
            let index = if evidence_focus {
                &mut app.evidence_index
            } else {
                &mut app.comparison.as_mut().unwrap().row
            };
            *index = match key.code {
                KeyCode::Home => 0,
                KeyCode::End => len.saturating_sub(1),
                _ if down => index.saturating_add(1).min(len.saturating_sub(1)),
                _ => index.saturating_sub(1),
            };
            if !evidence_focus {
                app.evidence_index = 0;
            }
            app.scroll = 0;
        }
        _ => {}
    }
    app.sync_view();
}
fn bounded(text: &str) -> String {
    super::render::projection(text, 512)
}
fn heading_field(label: &str, value: &str, width: usize, limit: usize) -> String {
    let available = width.saturating_sub(label.len());
    let value = super::render::projection(value, available.min(limit).max(4));
    // A saved stage can contain a newline. Keep each projected field on its
    // reserved row, with the complete original still available in Cell detail.
    format!("{label}{}", value.replace(['\n', '\t'], " "))
}
pub(super) fn render(frame: &mut Frame, app: &App) {
    let view = app.comparison.as_ref().unwrap();
    let m = &view.manifest;
    let status = if super::preview_edit::dirty(app) {
        "UNSAVED draft".to_string()
    } else if app.editing_filter {
        format!("Filter (Enter/Esc apply): {}_", bounded(&app.filter_draft))
    } else {
        bounded(&app.status)
    };
    if view.report.is_some() {
        app.viewport.borrow_mut().update(app, None);
    }
    let look = Look::of(frame);
    let width = frame.area().width;
    let footer = theme::footer(&status, &hints(app, view), width.saturating_sub(1));
    let mut heading = vec![
        Span::styled(
            safe_text(&bounded(&m.name)),
            Style::default().add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            safe_text(&format!("  baseline {}", bounded(&m.baseline))),
            theme::dim(),
        ),
    ];
    // Before a report exists there is no observed outcome to show; a default
    // "passed" in a preview would read as a result.
    if view.report.is_some() {
        heading.push(Span::raw("   "));
        heading.push(theme::status_word(&super::live_outcome_word(app), true));
    }
    let mut right = Vec::new();
    if view.report.is_none() {
        right.push(vec![if app.has_started() {
            Span::styled("live evidence pending or unavailable", theme::dim())
        } else if super::preview_edit::dirty(app) {
            Span::styled(
                "UNSAVED draft — accepted preview; no commands executed",
                theme::warning(),
            )
        } else {
            Span::styled("Preview — no commands executed", theme::dim())
        }]);
    }
    if let Some(elapsed) = app.run_clock() {
        let clock = super::render::clock(elapsed);
        right.push(vec![if app.active {
            Span::styled(
                format!("{} running {clock}", super::render::spinner(elapsed)),
                theme::mint(),
            )
        } else {
            Span::styled(format!("ran {clock}"), theme::dim())
        }]);
    }
    let header = chrome::header("compare", heading, right, width);
    let main = chrome::frame(frame, header, footer, look);
    if let Some(report) = &view.report {
        let narrow = width < 100;
        // Three or four panes on top of each other: rows go to content, not to air.
        let look = chrome::Look {
            tall: look.tall && main.height >= if narrow { 48 } else { 36 },
            ..look
        };
        let (direction, first, second) = if narrow {
            // At minimum terminal height, give the selected Cell detail room
            // even though the cell selector itself cannot fit on screen.
            let selector = if main.height < 18 { 0 } else { 6 };
            (
                Direction::Vertical,
                Constraint::Length(selector),
                Constraint::Min(1),
            )
        } else {
            (
                Direction::Horizontal,
                Constraint::Percentage(40),
                Constraint::Percentage(60),
            )
        };
        let parts = chrome::split(main, direction, &[first, second], look);
        let evidence = Pane::new(parts[1], look).inner;
        let row_start = view
            .row
            .saturating_sub(32)
            .min(report.cells.len().saturating_sub(64));
        let rows = report
            .cells
            .iter()
            .skip(row_start)
            .take(64)
            .map(|c| {
                let word = if running_cell(app, c) {
                    "running".to_string()
                } else {
                    format!("{:?}", c.comparison.status)
                };
                (
                    format!(
                        "{} {}/{}/{} {}",
                        bounded(&c.variant_id),
                        c.profile,
                        c.scenario,
                        bounded(&c.stage),
                        bounded(&c.scope_id),
                    ),
                    word,
                )
            })
            .collect::<Vec<_>>();
        let heading_width = usize::from(evidence.width);
        let compact = parts[1].height < 16;
        let heading = report
            .cells
            .get(view.row)
            .map(|c| {
                let path = m
                    .scopes
                    .iter()
                    .find(|s| s.id == c.scope_id)
                    .map_or("<unknown scope>", |s| s.path.as_str());
                if compact {
                    format!(
                        "V:{} P:{} C:{}\nT:{} S:{} {:?}",
                        super::render::projection(&c.variant_id, 8),
                        c.profile,
                        super::render::projection(&c.scenario.to_string(), 10),
                        super::render::projection(&c.stage, 10).replace(['\n', '\t'], " "),
                        super::render::projection(&c.scope_id, 8),
                        c.comparison.status
                    )
                } else if heading_width < 68 {
                    let identity = format!("Profile: {} | Scenario: {}", c.profile, c.scenario);
                    let identity = if identity.len() <= heading_width {
                        identity
                    } else {
                        format!("Profile: {}\nScenario: {}", c.profile, c.scenario)
                    };
                    format!(
                        "{}\n{}\n{}\n{}\n{}\n{:?}",
                        heading_field("Variant: ", &c.variant_id, heading_width, 32),
                        identity,
                        heading_field("Stage: ", &c.stage, heading_width, 32),
                        heading_field("Scope: ", &c.scope_id, heading_width, 24),
                        heading_field("Path: ", path, heading_width, 48),
                        c.comparison.status
                    )
                } else {
                    let project = super::render::projection;
                    format!(
                        "Variant: {} | {}/{} | Stage: {}\nScope {}: {} | {:?}",
                        project(&c.variant_id, 32),
                        c.profile,
                        c.scenario,
                        project(&c.stage, 32),
                        project(&c.scope_id, 24),
                        project(path, 48),
                        c.comparison.status
                    )
                }
            })
            .unwrap_or_default();
        let body = Paragraph::new(heading).wrap(Wrap { trim: false });
        let lines = u16::try_from(body.line_count(evidence.width.max(1))).unwrap_or(u16::MAX);
        let cell_height = lines
            .saturating_add(look.edges() + look.heading())
            .min(parts[1].height);
        let rest = parts[1].height.saturating_sub(cell_height);
        let records = super::render::record_count(app, evidence.width);
        let records_height = super::render::top_height(
            Rect {
                height: rest,
                ..parts[1]
            },
            records,
            look,
        );
        let stack = chrome::split(
            parts[1],
            Direction::Vertical,
            &[
                Constraint::Length(cell_height),
                Constraint::Length(records_height),
                Constraint::Min(1),
            ],
            look,
        );
        let panes = [parts[0], stack[0], stack[1], stack[2]].map(|r| Pane::new(r, look));
        chrome::draw(frame, &panes, look);
        let focused = !view.evidence_focus;
        for (pane, title, note, focused) in [
            (
                panes[0],
                "Comparison rows",
                report.cells.len().to_string(),
                focused,
            ),
            (
                panes[1],
                "Selected cell",
                if compact {
                    "full in Cell detail".to_string()
                } else {
                    String::new()
                },
                false,
            ),
            (panes[2], "Records", records.to_string(), !focused),
        ] {
            let (head, _) = pane.parts(look);
            frame.render_widget(chrome::heading(title, &note, focused, look), head);
        }
        let drawn = theme::rows(
            frame,
            panes[0],
            panes[0].parts(look).1,
            theme::status_rows(&rows, look),
            view.row.saturating_sub(row_start),
            focused,
            look,
        );
        app.hits.borrow_mut().cells = Some(super::mouse::ListHit::drawn(row_start, drawn));
        frame.render_widget(body, panes[1].parts(look).1);
        super::render::record_panes(frame, app, panes[2], panes[3], !focused, look);
    } else if app.has_started() {
        let body = Paragraph::new(app.pending_text());
        super::render::document(frame, app, main, "Live evidence", body, look);
    } else {
        let title = if super::preview_edit::dirty(app) {
            "ACCEPTED suite preview (draft UNSAVED)"
        } else {
            "Explicit suite preview"
        };
        let body = Paragraph::new(suite_preview(app, view).lines());
        super::render::document(frame, app, main, title, body, look);
    }
}
/// While a suite runs, a not-yet-compared cell whose variant, scenario and
/// stage the latest source event names is executing now.
fn running_cell(app: &App, cell: &crate::comparison::ComparisonCell) -> bool {
    app.active
        && cell.comparison.status == crate::comparison::ComparisonStatus::Unknown
        && app.live_variant.as_deref() == Some(cell.variant_id.as_str())
        && app.live_stage.as_ref().is_some_and(|(id, stage)| {
            *id == format!("{}-{}", cell.profile, cell.scenario)
                && stage.as_deref() == Some(cell.stage.as_str())
        })
}
fn plural(count: usize, word: &str) -> String {
    format!("{count} {word}{}", if count == 1 { "" } else { "s" })
}
/// Comparison cells the declared suite derives: every non-baseline variant ×
/// profile × scenario × stage × scope declared for that profile. Arithmetic on
/// the manifest only; nothing is loaded or run.
pub(super) fn planned_cells(m: &SuiteManifest) -> usize {
    let candidates = m.variants.iter().filter(|v| v.id != m.baseline).count();
    let scoped_profiles = m
        .profiles
        .iter()
        .map(|p| m.scopes.iter().filter(|s| s.profile == *p).count())
        .sum::<usize>();
    candidates * scoped_profiles * m.scenarios.len() * m.stages.len()
}
/// Labelled suite sections in the recipe preview's style; never executes.
fn suite_preview(app: &App, view: &ComparisonView) -> super::preview_doc::Doc {
    use super::preview_doc::{Doc, Tone};
    let m = &view.manifest;
    let mut doc = Doc::new();
    if let Some(error) = &app.terminal_error {
        doc.plain(&bounded(error)).plain("\n\n");
    }
    let join = |items: Vec<String>| {
        if items.is_empty() {
            "none".to_string()
        } else {
            items.join(", ")
        }
    };
    let runs = m.variants.len() * m.profiles.len() * m.scenarios.len();
    doc.push(Tone::Label, "Will run:  ")
        .push(
            Tone::Name,
            &format!(
                "{} × {} × {} = {}",
                plural(m.variants.len(), "variant"),
                plural(m.profiles.len(), "profile"),
                plural(m.scenarios.len(), "scenario"),
                plural(runs, "lifecycle run"),
            ),
        )
        .dim(&format!(
            " · {} compared against {}\n",
            plural(planned_cells(m), "cell"),
            bounded(&m.baseline)
        ))
        .plain("\n")
        .heading("Selection")
        .label(
            "  Profiles:  ",
            &join(m.profiles.iter().map(|p| p.to_string()).collect()),
        )
        .plain("\n")
        .label(
            "  Scenarios: ",
            &join(m.scenarios.iter().map(|p| p.to_string()).collect()),
        )
        .plain("\n")
        .label(
            "  Pull:      ",
            &view.options.as_ref().is_some_and(|o| o.pull).to_string(),
        )
        .plain("\n\n")
        .heading("Stages");
    for stage in &m.stages {
        doc.plain(&format!(
            "  {}\n",
            bounded(stage).replace(['\n', '\t'], " ")
        ));
    }
    // Pad names to the longest (bounded) id so paths line up.
    let pad = |ids: &mut dyn Iterator<Item = &String>| {
        ids.map(|id| bounded(id).chars().count())
            .max()
            .unwrap_or(0)
            .min(32)
    };
    let scope_pad = pad(&mut m.scopes.iter().map(|s| &s.id));
    doc.plain("\n").heading("Scopes");
    for scope in &m.scopes {
        doc.push(
            Tone::Name,
            &format!(
                "  {:<scope_pad$}",
                bounded(&scope.id).replace(['\n', '\t'], " ")
            ),
        )
        .dim(&format!("  {:<6} ", scope.profile.to_string()))
        .plain(&bounded(&scope.path))
        .plain("\n");
    }
    let variant_pad = pad(&mut m.variants.iter().map(|v| &v.id));
    doc.plain("\n").heading("Variants");
    for variant in &m.variants {
        doc.push(
            Tone::Name,
            &format!(
                "  {:<variant_pad$}",
                bounded(&variant.id).replace(['\n', '\t'], " ")
            ),
        )
        .dim("  ")
        .plain(&bounded(&variant.recipe.display().to_string()));
        if variant.id == m.baseline {
            doc.plain("  ").push(Tone::Selected, " baseline ");
        }
        doc.plain("\n");
    }
    doc
}
/// Only keys that act in the current comparison mode and focus.
pub(super) fn hints(app: &App, view: &ComparisonView) -> Vec<Hint> {
    use theme::Group::*;
    if super::preview_edit::dirty(app) {
        return super::render::draft_hints();
    }
    if app.editing_filter {
        return vec![];
    }
    let mut hints = Vec::new();
    if view.report.is_some() {
        hints.push(hint(Navigate, "Tab", "cells/evidence", REQUIRED));
        hints.push(hint(Navigate, "↑↓", "select", 2));
        hints.push(hint(Navigate, "j/k", "select", HELP_ONLY));
        hints.push(hint(Navigate, "Home/End", "first/last", 5));
        let chunks = view.evidence_focus && app.viewport.borrow().has_chunks();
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
        hints.push(hint(Evidence, "/", "filter", 3));
        hints.push(hint(Evidence, "y", "copy record (OSC 52)", HELP_ONLY));
    } else if !app.has_started() {
        if view.suite.is_some() && !app.work_consumed {
            hints.push(hint(Run, "r", "run", REQUIRED));
        }
        hints.push(hint(Navigate, "↑↓", "scroll", 3));
        hints.push(hint(Navigate, "j/k", "scroll a line", HELP_ONLY));
        hints.push(hint(Navigate, "PgUp/Dn", "scroll a page", HELP_ONLY));
        if super::preview_edit::eligible(app) {
            super::render::editor_hints(&mut hints);
        }
    }
    super::render::common_hints(&mut hints, app);
    hints
}
