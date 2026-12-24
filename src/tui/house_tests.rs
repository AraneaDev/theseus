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
            "profile    system",
            "scenario   clean",
            "stage      exercise",
        ] {
            assert!(run.contains(fact), "{fact}\n{run}");
        }
        assert!(rows(&app, 140, 30).join("\n").contains("CHECKS"));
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
        let screen = rows(&app, 140, 40);
        let text = screen.join("\n");
        assert_eq!(count(&screen, "1798115664958422074-3786123"), 1, "{text}");
        // Too long for one line: the end is on the next.
        let side = screen
            .iter()
            .map(|row| row.chars().skip(103).collect::<String>())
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
