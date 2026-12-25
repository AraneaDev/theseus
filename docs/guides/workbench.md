# The workbench

Start from a [validated recipe](../get-started/first-run.md), or open a saved
run with `theseus report PATH`. Recipe paths in repository examples are relative
to the repository root. The same evidence and outcomes are available through the
[headless CLI](../get-started/first-run.md) and [MCP
server](../agents/mcp-server.md).

Launch with `theseus` or `theseus run --recipe PATH` to inspect commands and
public environment before execution. In preview, `p` cycles available profiles
and `s` cycles the recipe’s declared scenarios and all; `r` starts the
displayed selection. From about 170 columns the preview puts the steps and
checks in the middle, the selection (`Will run`, in brackets) and the
container on the left, and the fixed runtime identity, home, XDG and `PATH`
values (`Environment`) with the observed paths on the right. When the terminal
is narrower, or too low to show a side panel whole, the same facts are one
scrolling column with a `Will run:` line on top. Arrows or `j/k` and Page
Up/Down scroll the preview. Preview never executes automatically. A comparison
suite preview (`theseus compare --suite PATH`) lists its Selection, Stages,
Scopes and Variants (the baseline is marked) and states how many lifecycle
runs and comparison cells the declared suite implies, computed from the
manifest alone.

![Recipe preview: the bracketed profile and scenario selection, the container, the declared steps and checks, the environment and the observed paths](../images/tui-preview.svg)

![Comparison suite preview: Will run line with lifecycle runs and compared cells, then Selection, Stages, Scopes and Variants with the baseline marked](../images/tui-comparison.svg)

The footer shows the current status and shortcuts for the current focus.
Press `?` for the full list, including shortcuts hidden on narrow screens.
Scroll long help with the arrows or `j/k`. Home and End jump to the top and
bottom. Press `?` or Esc to close help. While help is open, shortcuts do not
affect the underlying view. In the editor, the Save Copy name, confirmations
and the `/` filter draft, `?` is ordinary text.

![Key help overlay over a saved report, grouping bindings as Navigate, Evidence, Logs and Run control](../images/tui-help.svg)

The workbench uses the Knossos palette shared with Nekyia and Phrourion.
When `COLORTERM` is `truecolor` or `24bit`, every panel is a filled block
without borders. Mint marks keys and the active tab, lavender marks headings,
and the selected row has a dark green background with a bar at its left edge.
The bar is mint in the focused list and grey in the others.
Other terminals use ANSI colours, keep the terminal background and separate the
panels with a line grid. Set [`NO_COLOR`](https://no-color.org) to any non-empty
value before startup to get that grid without colours. There the `>` marker,
bold text, reverse video and the `▶` in front of a heading identify selections,
matches and focus.

Three layouts follow the width of the terminal:

| Columns | Saved or live report |
| --- | --- |
| 140 or more, from 30 rows | Scenarios and stages, evidence, and a column with the run and its check counts. The column only appears when at least 70 columns remain for evidence |
| 85 or more | Scenarios and stages beside the evidence; run id and check counts in the header |
| Fewer than 85 | Scenarios and stages side by side above the evidence |

Scenario, stage and comparison rows start with a status glyph (✓
passed, ✗ failed, ! review, … incomplete or pending, ▸ running, – skipped).
The line grid repeats the status as a word. Filled panels only do that for a
status that shares its symbol with another one, such as `timed_out`. Evidence tabs show record counts.
On narrow screens Theseus hides inactive counts first, then shows the tabs
that fit around the active one. Use the left and right arrows in evidence
focus to reach the other tabs.
The scenario/stage column widens to fit the longest visible row when the
terminal has room, keeping at least 70 columns for evidence. During a run the
header shows a spinner, the running scenario and stage (from the latest engine
event while the saved report catches up) and the elapsed time. The scenario and
stage executing now show `▸` in the selectors instead of the `…` of their
provisional `incomplete` or `pending` status (from the same source as the
header), and in a comparison run so does the not-yet-compared cell whose
variant, scenario and stage is executing. Finished rows and saved reports keep
their recorded status. After the run the header shows the total
duration. Native evidence views use the same header, selector tabs and footer.

![A live run: the header shows a spinner, the running scenario and stage, and the elapsed time while completed stages fill the selector](../images/tui-live.svg)

## Edit a preview

In a pristine recipe or comparison suite preview, `e` opens a raw TOML editor
before the first run. It opens at the top (`Ln 1 Col 1`) and preserves
comments, Unicode and exact source bytes. At 60 columns or wider it shows a
dim line-number gutter and colours TOML table headers, keys, strings and
comments; colouring is display only.

![Raw TOML editor at Ln 1 Col 1 with a line-number gutter and coloured table headers, keys, strings and comments](../images/tui-editor.svg)

Ordinary `q`, `r`, `p`, `s` and `d` typed in the editor are text. Use arrows,
Home/End, Ctrl-Home/End, Enter, Tab and Backspace/Delete to edit; bracketed
paste inserts once. Ctrl-T validates the draft without saving or running it.
Ctrl-S opens Save Copy; enter a new basename and press Enter to save, or Esc to
return. Esc in the editor closes it while retaining an unsaved draft. The
preview then labels the displayed details as the accepted source and blocks `r`,
`p` and `s`. Press `d` to discard or `q` to quit: Enter confirms, Esc keeps the
draft. Ctrl-C and SIGINT/SIGTERM exit immediately without saving.

The editor accepts at most 1 MiB of UTF-8 source and rejects an oversized
insertion or paste as one operation. This limit applies to editing, not existing
recipe loading. Pathological combining or joined-glyph sequences may be replaced
by spaces of the same display width, with a `Display elided` notice; the raw
draft and saved bytes remain exact. Save Copy validates the whole draft and
creates only a new file adjacent to the accepted source in its canonical
directory, so relative artifact and variant paths keep their meaning. The
basename must be 1–128 ASCII bytes using letters, digits, `.`, `_` or `-` and
end in `.toml`. Existing files and symlinks are never overwritten. A failed save
retains the draft; if a failure occurs after creating a new file, the diagnostic
identifies that attempted adjacent path for inspection. A successful save adopts
the copy as the accepted source. Nothing is autosaved or run: press fresh `r` to
execute the saved source.

## Startup and exit scenes

Interactive startup and ordinary idle exit show Theseus entering and retracing a
labyrinth with Ariadne's thread: six 900ms frames per scene (5.4 seconds each).
These scenes are decorative, with no observed lifecycle progress or success
claim. Space skips startup; `q` quits startup without starting a run. Space or
`q` skips exit. Run/selection input during startup is discarded. Global
`--no-animation` skips both scenes, for example `theseus --no-animation run
--recipe PATH`. TERM=dumb, terminals below 40 columns or 18 rows, and a resize
below that size skip without dwell. Headless, JSON, validate, init, help and
version never animate. Active quit starts cancellation immediately; signals,
errors and cleanup deadlines bypass the exit scene and preserve the actual
outcome and terminal restoration.

## Browse live and saved evidence

During live or saved report viewing:

![Saved report with an after-checks stage selected and focus on the Files tab, showing the added sample-cli file and its SHA-256 digest](../images/tui-evidence.svg)

The Stages panel lists the stages in the order in which they ran. The names are
the ones in the report. Most of them also appear in the recipe:

- A step, such as `install_base`, runs a command from the recipe.
- A checkpoint, such as `base_installed`, runs the checks for that moment.

Theseus adds the others itself. `baseline` and `final` are the snapshots before
the first step and after the last one. A name that starts with `before_` is a
snapshot that later checks compare with. `restart_after_interrupt` restarts the
same container after an interrupted install or upgrade. The
[recipe reference](../reference/recipes.md) lists the order for each scenario.

Every checkpoint has two records:

- `base_installed` holds the first snapshot and the results of its checks.
- `base_installed:after_checks` holds a second snapshot, taken after those
  checks. Compare the two to see whether a check itself changed a file.

- A saved report opens on the first scenario and stage needing attention:
  the first failed one (by stage or check outcome), else the first incomplete
  one, else the first scenario with review findings; a report with none opens
  on the first row. A live run moves the selection the same way when it
  finishes, but only if you have not navigated during the run.
- `Tab` / `Enter` cycles scenario, stage, and evidence focus; `Esc` goes back.
- Arrows or `j/k` select a scenario, stage, or evidence record; Home/End selects
  the first/last record in the focused list.
- Left/right in evidence focus switches Stages, Findings, Files, Commands, Logs.
- `/` edits a case-insensitive evidence filter; Enter or Esc applies the draft.
  Press `/` and Enter to clear it. Matches include full stored record details.
  While a filter is active, matched text is highlighted (reverse video) in the
  visible record summaries and the current detail chunk only.
- `f` / `F` selects the next/previous problem stage, wrapping around: every
  failed stage (by stage or check outcome), or if none failed every incomplete
  one, or if none every scenario with review findings. That is the same precedence a
  saved report opens with. The status line names the target (`Problem 2/3
  (failed): …`) or says there are none.
- `y` copies the selected evidence record to the clipboard: a file entry or
  change copies its path, a command its shell-quoted command line, a log its
  stored file path, and any other record (stage, check, finding, …) its full
  record text. The status line confirms what was copied. Text over 64 KiB is
  refused rather than truncated. The copy uses an OSC 52 escape whose payload
  is base64, so stored bytes never reach the terminal raw; it needs a terminal
  (and multiplexer, e.g. tmux `set-clipboard on`) that accepts OSC 52 clipboard
  writes. `y` is ordinary text in the editor and filter draft.
- `[` / `]` loads the previous/next detail or log chunk. Page Up/Down scrolls
  inside the current chunk; it does not change the selected record.
- Ctrl-Home/Ctrl-End jumps to the first/last stored log chunk. `m` toggles a
  selected log between raw output and its full reference metadata, including its
  path; either mode change resets to the first chunk. Log selection is typed,
  even when stdout/stderr paths resemble one another.
- `c` requests cancellation and retains results for browsing. `q` exits when idle;
  during a run it cancels and waits up to five seconds for worker completion. If cleanup remains unresolved, exit 2
  identifies the report/journal and resources requiring inspection and recovery.
  SIGINT/SIGTERM follows the same exit path in preview, live, completed, and
  offline views.

### Mouse

Mouse input is off by default, because capturing the mouse disables the
terminal's own text selection. The global `--mouse` flag enables it, for
example `theseus --mouse report PATH`. Then a left click on a scenario, stage,
comparison cell or evidence record row selects it and focuses that panel, a
click on an evidence tab or a native evidence selector tab switches to it, and
the wheel moves the selection of
the list under the pointer or scrolls the detail, preview or native evidence
under it. In help, the wheel scrolls the shortcuts and a click closes help. The editor,
confirmations and the filter draft ignore the mouse. Mouse capture is released
on every exit path, together with raw mode and the alternate screen.

Resize preserves selections and uses stacked panels on narrow terminals. Logs
show one selected stream in bounded pageable chunks; stored and capture limits
are visible, and terminal control bytes are replaced. A finished session remains
available for browsing; launch a new session for another run. Raw mode,
alternate screen and (with `--mouse`) mouse capture are restored on exit,
errors, signals and panic. Interactive mode
requires stdin and stdout terminals; without them, use headless or JSON output.

## Paging and display bounds

Browsing uses bounded windows: at most 64 evidence summaries and 64 rows per
selector, one 16 KiB detail chunk, and at most 65,536 cached filter match or
checkpoint positions. Larger result sets remain reachable. Summaries may show an
explicit ellipsis; successive detail chunks expose all retained text, including
Unicode. The compatibility log mirror retains only the current bounded body. Log
APIs read at most 64 KiB at an explicit raw-byte offset; the UI reads 4 KiB plus
at most four UTF-8 guard bytes. The footer shows the actual byte range and
whether more bytes are stored. File identity/size/time checks invalidate changed
cached logs; these checks establish freshness, not authorship.

Pagination exposes stored evidence only. A last stored log chunk can still be
labelled capture truncated; a shortened file is incomplete current storage, and
unpublished appended bytes stay hidden. Capture limits and comparison-budget
omissions are unchanged and cannot be recovered by paging. Preview never
executes automatically. Pristine recipe and comparison previews support explicit
editing and Save Copy as described in [Edit a preview](#edit-a-preview).

## Related documentation

- [Evidence and limits](../reference/evidence.md): storage, capture and schema boundaries.
- [Comparison suites](comparisons.md): cell and evidence selection.
- [Recovery](../operate/recovery.md): cancellation and incomplete cleanup.

[Documentation index](../README.md) · [Project README](../../README.md)

