//! The house style: what every size and both looks must keep on screen.
use super::*;

const FULL: (u16, u16) = (224, 58);

/// Draw with panel fills, as a truecolor terminal does.
fn filled<T>(f: impl FnOnce() -> T) -> T {
    theme::FILLED.set(true);
    let value = f();
    theme::FILLED.set(false);
    value
}
fn looks(mut f: impl FnMut(bool)) {
    f(false);
    filled(|| f(true));
}
fn saved() -> App {
    let mut report = attention_report();
    let stage = &mut report.scenarios[2].stages[2];
    stage.errors = vec!["first-error".into(), "second-error".into()];
    App::open_saved(report, PathBuf::from("/saved"))
}
fn recipe_preview() -> App {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/standalone/theseus.toml");
    let recipe = crate::recipe::load(&path).unwrap();
    App::preview(recipe.clone(), engine::RunOptions::all(&recipe))
}
fn count(screen: &[String], needle: &str) -> usize {
    screen.iter().map(|row| row.matches(needle).count()).sum()
}

#[test]
fn wide_report_has_a_column_for_the_run_and_its_checks() {
    looks(|_| {
        let app = saved();
        let wide = rows(&app, FULL.0, FULL.1);
        for heading in [
            "SCENARIOS  3",
            "STAGES  3",
            "DETAIL  record",
            "RUN",
            "CHECKS",
        ] {
            assert!(count(&wide, heading) > 0, "{heading}\n{}", wide.join("\n"));
        }
        assert!(wide[0].starts_with(" 試"), "{}", wide[0]);
        assert!(wide[0].contains("theseus   ▸ report"), "{}", wide[0]);
        assert!(wide[0].trim_end().ends_with("stage 3 of 3"), "{}", wide[0]);
        let run = wide.join("\n");
        for fact in [
            "profile     system",
            "scenario    clean",
            "stage       exercise",
        ] {
            assert!(run.contains(fact), "{fact}\n{run}");
        }
        assert!(rows(&app, 150, 30).join("\n").contains("CHECKS"));
        // One column less and the header carries the counts and run id.
        let medium = rows(&app, 139, 30);
        assert_eq!(count(&medium, "CHECKS"), 0);
        assert!(
            medium[..3].join("").contains("incomplete")
                && medium[..3].join("").contains("run attention"),
            "{}",
            medium.join("\n")
        );
    });
}

#[test]
fn run_panel_shows_long_values_whole() {
    let mut report = attention_report();
    report.run_id = "1798115664958422074-3786123".into();
    report.scenarios[2].stages[2].name = format!("{}_end", "long_stage_".repeat(5));
    let app = App::open_saved(report, PathBuf::from("/saved"));
    looks(|_| {
        let screen = rows(&app, FULL.0, 40);
        let text = screen.join("\n");
        assert_eq!(count(&screen, "1798115664958422074-3786123"), 1, "{text}");
        // Too long for one line: the end is on the next.
        let side = screen
            .iter()
            .map(|row| row.chars().skip(187).collect::<String>())
            .collect::<Vec<_>>();
        assert_eq!(count(&side, "_end"), 1, "{text}");
    });
}

#[test]
fn small_terminal_keeps_selection_and_detail() {
    looks(|_| {
        let mut app = saved();
        app.evidence_index = 2;
        app.sync_view();
        for (width, height) in [(80, 24), (80, 30), (100, 24)] {
            let screen = rows(&app, width, height);
            let text = screen.join("\n");
            assert!(text.contains("exercise"), "stage\n{text}");
            assert!(
                count(&screen, "second-error") >= 2,
                "record and detail\n{text}"
            );
            assert!(text.contains("DETAIL  record 3 of"), "{text}");
        }
    });
}

#[test]
fn long_names_stay_in_their_pane() {
    let mut report = attention_report();
    let long = "試験".repeat(100);
    report.scenarios[2].stages[0].name = long;
    let app = App::open_saved(report, PathBuf::from("/saved"));
    looks(|filled| {
        for (width, height) in [FULL, (140, 40), (120, 30), (80, 24)] {
            let long = rows(&app, width, height);
            let area = app.hits.borrow().stages.unwrap().area;
            let scroll = app.hits.borrow().scroll.unwrap();
            assert!(
                area.right() <= scroll.x || area.bottom() <= scroll.y,
                "{width}x{height} {filled}: stages over detail"
            );
            let detail = long[scroll.y as usize..scroll.bottom() as usize]
                .iter()
                .map(|row| {
                    let cells = row.chars().skip(scroll.x.into());
                    cells.take(scroll.width.into()).collect()
                })
                .collect::<Vec<String>>();
            assert_eq!(
                count(&detail, "試"),
                0,
                "{width}x{height}\n{}",
                long.join("\n")
            );
        }
    });
}

#[test]
fn resize_keeps_selection_and_mouse_targets() {
    use crossterm::event::{MouseButton, MouseEventKind};
    looks(|_| {
        let mut app = saved();
        for (width, height) in [FULL, (120, 40), (80, 30), FULL] {
            app.scenario_index = 2;
            app.stage_index = 2;
            rows(&app, width, height);
            assert_eq!((app.scenario_index, app.stage_index), (2, 2));
            let hit = app.hits.borrow().stages.unwrap();
            assert!(hit.first <= 2 && hit.area.height > 0);
            let row = hit.area.y + u16::try_from(2 - hit.first).unwrap();
            ux::pointer(
                &mut app,
                MouseEventKind::Down(MouseButton::Left),
                hit.area.x,
                row,
            );
            assert_eq!((app.stage_index, app.focus), (2, Focus::Stage));
        }
    });
}

#[test]
fn empty_report_draws_at_every_size() {
    looks(|_| {
        let app = App::offline(RunReport::new("empty"), PathBuf::from("/saved"));
        for (width, height) in [FULL, (139, 30), (80, 24), (40, 12), (12, 4), (1, 1)] {
            rows(&app, width, height);
        }
        assert!(
            rows(&app, FULL.0, FULL.1)
                .join("\n")
                .contains("SCENARIOS  0")
        );
    });
}

#[test]
fn preview_has_panels_when_wide_and_one_column_otherwise() {
    looks(|_| {
        let app = recipe_preview();
        let wide = rows(&app, FULL.0, FULL.1).join("\n");
        for heading in ["WILL RUN", "CONTAINER", "STEPS", "ENVIRONMENT", "OBSERVE"] {
            assert!(wide.contains(heading), "{heading}\n{wide}");
        }
        assert!(wide.contains("▸ preview") && wide.contains("no commands executed"));
        let narrow = rows(&app, 100, 30).join("\n");
        assert!(
            !narrow.contains("CONTAINER") && narrow.contains("Will run:"),
            "{narrow}"
        );
    });
}

#[test]
fn wide_preview_loses_nothing_from_the_single_column() {
    let app = recipe_preview();
    let mut wide = String::new();
    for scroll in (0..400).step_by(40) {
        let mut app = recipe_preview();
        app.scroll = scroll;
        wide.push_str(&rows(&app, 300, 58).join("\n"));
    }
    for word in app.preview_text().split_whitespace() {
        let word = word.trim_matches(|c| "[],:()".contains(c));
        // Labels are renamed in the panels; values must all be there.
        if word.starts_with('/') || word.contains('.') || word.contains('=') {
            assert!(wide.contains(word), "missing {word}");
        }
    }
}

#[test]
fn filled_look_draws_no_lines_and_marks_the_focused_selection() {
    filled(|| {
        let mut app = saved();
        app.focus = Focus::Stage;
        let screen = rows(&app, FULL.0, FULL.1).join("\n");
        assert!(!screen.contains(['│', '─', '┌', '┼', '┃']), "{screen}");
        assert!(screen.contains("▌  ✗ exercise"), "{screen}");
        assert!(!screen.contains("exercise failed"), "the glyph says it");
        let mut terminal = Terminal::new(TestBackend::new(FULL.0, FULL.1)).unwrap();
        terminal.draw(|frame| render(frame, &app)).unwrap();
        let buffer = terminal.backend().buffer();
        let bar = |hit: mouse::ListHit, index: usize| {
            let y = hit.area.y + (index - hit.first) as u16;
            (
                buffer[(hit.area.x, y)].fg,
                buffer[(hit.area.right() - 1, y)].bg,
            )
        };
        let hits = app.hits.borrow();
        let focused = bar(hits.stages.unwrap(), 2);
        let other = bar(hits.scenarios.unwrap(), 2);
        assert_ne!(focused.0, other.0, "the bar shows which pane has focus");
        // The selection fill runs to the pane's edge.
        assert_eq!(focused.1, ratatui::style::Color::Rgb(22, 53, 45));
        assert_eq!(other.1, focused.1);
    });
}

fn native_report() -> App {
    let report = crate::native::integration::view::tests::report();
    App::integration_offline(report, "/saved".into())
}
fn editing(mut app: App, keys: &[KeyCode]) -> App {
    for key in keys {
        press(&mut app, *key);
    }
    app
}

#[test]
fn all_screens_share_chrome() {
    use KeyCode::Char;
    let (plan, results) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let screens: [(&str, App); 8] = [
        ("report", saved()),
        ("preview", recipe_preview()),
        ("live run", {
            let mut app = App::offline(live_report(), PathBuf::from("/live"));
            app.active = true;
            app
        }),
        ("native", native_report()),
        (
            "native",
            App::native_preview("Native catalog preview".into()),
        ),
        ("editor", editing(recipe_preview(), &[Char('e')])),
        (
            "compare",
            crate::tui::comparison_tests::preview_app(plan.path()),
        ),
        (
            "compare",
            crate::tui::comparison_tests::report_app(results.path()),
        ),
    ];
    for (name, app) in &screens {
        looks(|filled| {
            for (width, height) in [FULL, (80, 24)] {
                let screen = rows(app, width, height);
                assert!(
                    screen[0].starts_with(" 試")
                        && screen[0].contains(&format!("theseus   ▸ {name}")),
                    "{name}\n{}",
                    screen.join("\n")
                );
                if filled {
                    let text = screen.join("\n");
                    assert!(!text.contains(['─', '│', '┌', '└', '┃']), "{name}\n{text}");
                }
            }
        });
    }
}

#[test]
fn help_is_a_raised_panel_with_fills_and_framed_with_lines() {
    looks(|filled| {
        let mut app = saved();
        app.help = true;
        let screen = rows(&app, FULL.0, FULL.1).join("\n");
        assert!(screen.contains("Help — ? or Esc closes"), "{screen}");
        assert_eq!(screen.contains('┏'), !filled, "{screen}");
    });
}

fn at_scroll_end(mut app: App) -> App {
    app.help = true;
    app.help_scroll.set(u16::MAX);
    app
}

#[test]
fn scrolled_help_reaches_its_last_line() {
    looks(|_| {
        for (width, height) in [(80, 12), (120, 20), (224, 16)] {
            let screen = rows(&at_scroll_end(saved()), width, height).join("\n");
            assert!(screen.contains("↑↓ scroll"), "{screen}");
            assert!(screen.contains("exit immediately"), "{screen}");
        }
    });
}

#[test]
fn stacked_comparison_always_shows_the_selected_record() {
    let results = tempfile::tempdir().unwrap();
    let app = crate::tui::comparison_tests::report_app(results.path());
    looks(|_| {
        for width in [80, 99, 100, 139] {
            for height in 24..=60 {
                let screen = rows(&app, width, height);
                let at = screen.iter().position(|r| r.contains("DETAIL  record"));
                let at = at.unwrap_or_else(|| panic!("{width}x{height}"));
                let label = screen.iter().position(|r| r.contains("text bytes"));
                assert!(
                    label.is_some_and(|label| label > at + 1),
                    "{width}x{height}\n{}",
                    screen.join("\n")
                );
            }
        }
    });
}

/// Width of the pane that holds this heading, from its text to the next pane.
fn detail_width(app: &App, width: u16, height: u16) -> u16 {
    rows(app, width, height);
    let hits = app.hits.borrow();
    hits.scroll.unwrap().width
}

#[test]
fn side_column_leaves_the_evidence_readable() {
    looks(|_| {
        for name in ["short", "base_installed:after_checks", &"long_".repeat(12)] {
            let mut report = attention_report();
            report.scenarios[2].stages[2].name = name.into();
            let app = App::open_saved(report, PathBuf::from("/saved"));
            for width in 120..=224 {
                let detail = detail_width(&app, width, 40);
                assert!(detail >= 60, "{name} at {width}: {detail}");
                let screen = rows(&app, width, 40);
                assert!(
                    count(&screen, "CHECKS") == 0 || detail >= 64,
                    "{name} at {width}: {detail}"
                );
            }
            assert_eq!(count(&rows(&app, FULL.0, 40), "CHECKS"), 1, "{name}");
        }
    });
}

#[test]
fn run_id_and_counts_stay_on_short_wide_terminals() {
    let mut report = attention_report();
    report.run_id = "1798115664958422074-3786123".into();
    let app = App::open_saved(report, PathBuf::from("/saved"));
    looks(|_| {
        for height in 14..=58 {
            let screen = rows(&app, 150, height).join("\n");
            assert!(screen.contains("1798115664958422074-3786123"), "{screen}");
            assert!(screen.contains("skipped"), "{height}\n{screen}");
        }
    });
}

#[test]
fn preview_panels_leave_the_commands_readable() {
    looks(|_| {
        let app = recipe_preview();
        for width in 140..=224 {
            let panels = rows(&app, width, 58).join("\n").contains("CONTAINER");
            let steps = app.hits.borrow().scroll.unwrap().width;
            assert!(!panels || steps >= 70, "{width}: {steps}");
        }
    });
}

#[test]
fn headings_do_not_name_a_key_in_capitals() {
    let plan = tempfile::tempdir().unwrap();
    let app = crate::tui::comparison_tests::preview_app(plan.path());
    let screen = rows(&app, FULL.0, FULL.1).join("\n");
    assert!(!screen.contains("R TO START"), "{screen}");
    assert!(screen.contains("r run"), "{screen}");
}

#[test]
fn filled_focus_shows_on_an_empty_list() {
    filled(|| {
        let mut app = App::offline(attention_report(), PathBuf::from("/saved"));
        app.focus = Focus::Evidence;
        app.tab = Tab::Logs;
        app.sync_view();
        for (width, height) in [FULL, (80, 24)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal.draw(|frame| render(frame, &app)).unwrap();
            let hit = app.hits.borrow().records.unwrap();
            let cell = &terminal.backend().buffer()[(hit.area.x, hit.area.y)];
            assert_eq!(cell.symbol(), "▌", "{width}x{height}");
            assert_eq!(Some(cell.fg), theme::mint().fg);
        }
    });
}

#[test]
fn filled_rows_name_a_status_that_shares_its_symbol() {
    filled(|| {
        let look = chrome::Look::new(ratatui::layout::Rect::new(0, 0, 200, 50), true);
        let text = |word: &str| {
            let row = theme::status_rows(&[("name".into(), word.into())], look).remove(0);
            row.1.to_string()
        };
        for word in [
            "timed_out",
            "error",
            "pending",
            "Unknown",
            "cancelled",
            "interrupted",
        ] {
            assert_eq!(text(word), format!("name {word}"));
        }
        for word in [
            "passed",
            "failed",
            "review",
            "incomplete",
            "running",
            "skipped",
        ] {
            assert_eq!(text(word), "name");
        }
    });
}

#[test]
fn live_header_does_not_present_the_selection_as_progress() {
    let mut app = App::offline(live_report(), PathBuf::from("/live"));
    app.active = true;
    looks(|_| {
        let top = rows(&app, FULL.0, FULL.1).remove(0);
        assert!(top.trim_end().ends_with("selected stage 1"), "{top}");
    });
}

#[test]
fn text_never_lands_on_the_line_grid() {
    let app = saved();
    for width in [62, 80, 100, 150] {
        for height in 8..=24 {
            for row in rows(&app, width, height) {
                let edge = row.starts_with(['└', '├', '┌']);
                assert!(
                    !edge || !row.contains(|c: char| c.is_alphanumeric()),
                    "{width}x{height} {row}"
                );
            }
        }
    }
}

#[test]
fn save_copy_shows_the_filename_on_very_small_terminals() {
    looks(|_| {
        let mut app = editing(recipe_preview(), &[KeyCode::Char('e')]);
        crate::tui::input(
            &mut app,
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
        );
        for height in 4..=14 {
            let screen = rows(&app, 60, height).join("\n");
            assert!(screen.contains("Filename:"), "{height}\n{screen}");
        }
    });
}

fn file(size: u64) -> crate::snapshot::FileEntry {
    crate::snapshot::FileEntry {
        kind: crate::model::FileKind::File,
        mode: 0o755,
        uid: 10001,
        gid: 10001,
        size,
        sha256: Some("0e5a44e0d002d83b782d57c776adb4d9995b9007f4fbbdf35bf588d5c466a1b2".into()),
        link_target: None,
    }
}
fn files() -> App {
    use crate::snapshot::{ChangeKind, FileChange, ObservationStatus, Snapshot};
    let mut report = attention_report();
    let mut command = ux::command_report().scenarios[0].stages[0].commands[0].clone();
    command.exit_status = Some(0);
    let stage = &mut report.scenarios[2].stages[2];
    stage.commands.push(command);
    stage.baseline_diff = vec![
        FileChange {
            path: "/home/theseus/.local/bin/sample-cli".into(),
            kind: ChangeKind::Added,
            before: None,
            after: Some(file(1058)),
        },
        FileChange {
            path: format!("/home/theseus/{}", "deep/".repeat(60)),
            kind: ChangeKind::Removed,
            before: Some(file(7)),
            after: None,
        },
    ];
    stage.snapshots = vec![
        Snapshot {
            root: "/workspace".into(),
            completeness: ObservationStatus::Complete,
            entries: [("/workspace/tool".to_owned(), file(12))].into(),
        },
        Snapshot::incomplete("/usr/local/bin", "Docker timed out"),
    ];
    let mut app = App::open_saved(report, PathBuf::from("/saved"));
    app.focus = Focus::Evidence;
    app.tab = Tab::Files;
    app.evidence_index = 0;
    app.sync_view();
    app
}
const NO_DEBUG: [&str; 5] = ["FileEntry", "Some(", "None", "{ ", "Incomplete"];

#[test]
fn files_read_as_file_facts_with_the_hash_in_the_detail() {
    looks(|_| {
        let app = files();
        let screen = rows(&app, FULL.0, FULL.1);
        let text = screen.join("\n");
        let change = "added  /home/theseus/.local/bin/sample-cli  file  0755  10001:10001  1058 B";
        assert_eq!(count(&screen, change), 2, "record and detail\n{text}");
        for wanted in [
            "/workspace/tool  file  0755  10001:10001  12 B",
            "Observation /workspace: complete",
            "Observation /usr/local/bin: incomplete, Docker timed out",
            "before: none",
        ] {
            assert_eq!(count(&screen, wanted), 1, "{wanted}\n{text}");
        }
        let hash = "0e5a44e0d002d83b782d57c776adb4d9995b9007f4fbbdf35bf588d5c466a1b2";
        assert_eq!(count(&screen, hash), 1, "{text}");
        for debug in NO_DEBUG {
            assert!(!text.contains(debug), "{debug}\n{text}");
        }
    });
}

#[test]
fn observations_and_commands_show_no_rust_debug_output() {
    let mut app = files();
    for tab in Tab::ALL {
        app.tab = tab;
        for index in 0..12 {
            app.evidence_index = index;
            app.sync_view();
            let text = rows(&app, FULL.0, FULL.1).join("\n");
            for debug in NO_DEBUG {
                assert!(!text.contains(debug), "{debug} in {tab:?}\n{text}");
            }
        }
    }
    app.tab = Tab::Stages;
    app.sync_view();
    let text = rows(&app, FULL.0, FULL.1).join("\n");
    assert!(
        text.contains("Observation /workspace: complete (1 entry)"),
        "{text}"
    );
}

#[test]
fn rows_that_do_not_fit_end_in_an_ellipsis() {
    looks(|_| {
        let app = files();
        for (width, height) in [FULL, (120, 40), (80, 30)] {
            rows(&app, width, height);
            let hit = app.hits.borrow().records.unwrap();
            let screen = rows(&app, width, height);
            let cut = screen[hit.area.y as usize + 1 - hit.first]
                .chars()
                .skip(hit.area.x.into())
                .take(hit.area.width.into())
                .collect::<String>();
            assert!(
                cut.trim_end_matches([' ', '│']).ends_with('…'),
                "{width}x{height} {cut}"
            );
        }
    });
}

#[test]
fn run_values_share_a_column_beside_their_labels() {
    let mut report = attention_report();
    report.run_id = "1798115664958422074-3786123".into();
    report.scenarios[2].stages[2].name = "target_installed:after_checks".into();
    let app = App::open_saved(report, PathBuf::from("/saved"));
    looks(|_| {
        let text = rows(&app, FULL.0, FULL.1).join("\n");
        for fact in [
            "scenario    clean",
            "id          1798115664958422074-3786123",
            "stage       target_installed:after_checks",
            "passed      ",
            "incomplete  0",
        ] {
            assert!(text.contains(fact), "{fact}\n{text}");
        }
    });
}

#[test]
fn preview_path_stays_in_the_value_column() {
    looks(|_| {
        let screen = rows(&recipe_preview(), FULL.0, FULL.1);
        let column = |needle: &str| {
            let row = screen.iter().find(|r| r.contains(needle)).unwrap();
            row.split(needle).next().unwrap().chars().count()
        };
        let label = column("XDG_DATA_HOME ");
        assert_eq!(column("PATH               /home"), label);
        assert_eq!(column("/usr/local/bin:/usr/bin:/bin "), label + 19);
    });
}

#[test]
fn panes_that_hold_more_say_so() {
    looks(|_| {
        let mut app = recipe_preview();
        for (width, height) in [FULL, (100, 30)] {
            app.scroll = 0;
            let top = rows(&app, width, height).join("\n");
            assert!(top.contains("more below"), "{top}");
            app.scroll = 400;
            let end = rows(&app, width, height).join("\n");
            assert!(!end.contains("more below"), "{end}");
        }
    });
}

#[test]
fn help_has_air_around_its_title_and_one_left_edge() {
    filled(|| {
        let mut app = saved();
        app.help = true;
        let screen = rows(&app, FULL.0, FULL.1);
        let find = |needle: &str| {
            let y = screen.iter().position(|r| r.contains(needle)).unwrap();
            let x = screen[y].split(needle).next().unwrap().chars().count();
            (x, y)
        };
        let title = find("Help — ? or Esc closes");
        let section = find("Navigate");
        assert_eq!(title.0, section.0);
        assert_eq!(section.1, title.1 + 2, "an empty row below the title");
        let mut terminal = Terminal::new(TestBackend::new(FULL.0, FULL.1)).unwrap();
        terminal.draw(|frame| render(frame, &app)).unwrap();
        let raised = |x: usize, y: usize| {
            terminal.backend().buffer()[(x as u16, y as u16)].bg
                == terminal.backend().buffer()[(title.0 as u16, title.1 as u16)].bg
        };
        assert!(raised(title.0, title.1 - 1) && !raised(title.0, title.1 - 2));
        assert!(raised(title.0 - 3, title.1) && !raised(title.0 - 4, title.1));
    });
}
