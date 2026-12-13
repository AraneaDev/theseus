//! Schema 10 private Docker daemon: validation, companion ownership with only
//! the container boundary simulated, and one real run that needs Docker.
use anyhow::Result;
use std::collections::BTreeMap;
use theseus::{
    engine::{self, CancellationToken, RunOptions},
    model::*,
    recipe::*,
    report::ReportStore,
    runner::{
        CommandRequest, Environment, ExecutedCommand, PreparedEnvironment, ROLE_LABEL,
        SCENARIO_LABEL,
    },
    snapshot::Snapshot,
};

/// Records the order in which the engine asks for owned resources.
#[derive(Default)]
struct Boundary {
    daemon_missing: bool,
    daemon_creation_fails: bool,
    guest_creation_fails: bool,
    daemon_removal_fails: bool,
    events: Vec<String>,
}
impl Boundary {
    fn resource(kind: &str, run: &str, scenario: &str) -> OwnedResource {
        let mut labels = BTreeMap::from([(SCENARIO_LABEL.to_string(), scenario.to_string())]);
        if kind == "daemon" {
            labels.insert(ROLE_LABEL.into(), "docker-daemon".into());
        }
        OwnedResource {
            container_id: format!("{kind}-{run}-{scenario}"),
            labels,
            removed: false,
        }
    }
}
impl Environment for Boundary {
    fn prepare(
        &mut self,
        _: &ValidatedRecipe,
        _: bool,
        _: &CancellationToken,
    ) -> Result<PreparedEnvironment> {
        Ok(PreparedEnvironment {
            image_id: "sha256:fixture".into(),
            artifacts: vec![],
        })
    }
    fn create_companion(
        &mut self,
        run: &str,
        scenario: &str,
        recipe: &ValidatedRecipe,
    ) -> Result<Option<OwnedResource>> {
        if recipe.recipe.docker.is_none() {
            return Ok(None);
        }
        self.events.push(format!("create daemon {scenario}"));
        if self.daemon_creation_fails {
            anyhow::bail!("private Docker daemon creation refused");
        }
        Ok((!self.daemon_missing).then(|| Self::resource("daemon", run, scenario)))
    }
    fn create(&mut self, run: &str, scenario: &str, _: &ValidatedRecipe) -> Result<OwnedResource> {
        if self.guest_creation_fails {
            anyhow::bail!("guest creation refused");
        }
        self.events.push(format!("create guest {scenario}"));
        Ok(Self::resource("guest", run, scenario))
    }
    fn setup(
        &mut self,
        _: &OwnedResource,
        _: &ValidatedRecipe,
        _: &CancellationToken,
    ) -> Result<()> {
        Ok(())
    }
    fn execute(
        &mut self,
        _: &OwnedResource,
        request: CommandRequest,
        _: &ReportStore,
        _: &CancellationToken,
    ) -> Result<ExecutedCommand> {
        let mut record = CommandRecord::new(&request.id, &request.phase);
        record.identity = request.identity;
        record.argv = request.argv;
        record.exit_status = Some(0);
        record.outcome = CommandOutcome::Succeeded;
        Ok(ExecutedCommand {
            record,
            stdout: "2.0".into(),
            stdout_utf8: true,
            stdout_complete: true,
        })
    }
    fn observe(
        &mut self,
        _: &OwnedResource,
        roots: &[String],
        _: Limits,
        _: &CancellationToken,
    ) -> Result<Vec<Snapshot>> {
        Ok(roots.iter().map(Snapshot::missing).collect())
    }
    fn stop(&mut self, _: &OwnedResource) -> Result<()> {
        Ok(())
    }
    fn remove(&mut self, resource: &OwnedResource) -> Result<()> {
        let kind = resource.container_id.split('-').next().unwrap();
        if kind == "daemon" && self.daemon_removal_fails {
            anyhow::bail!("daemon removal refused");
        }
        self.events
            .push(format!("remove {kind} {}", resource.labels[SCENARIO_LABEL]));
        Ok(())
    }
}

const DOCKER: &str = "[docker]\nimage='docker:28-dind'\nload=['ubuntu:24.04']\n";

fn source(head: &str, docker: &str) -> String {
    let mut text = format!(
        "{head}\nname='fixture'\nimage='ubuntu:24.04'\nobserve=['/home/theseus']\n{docker}[artifacts]\nbase='input'\ntarget='input'\n"
    );
    for step in [
        "install_base",
        "install_target",
        "configure",
        "upgrade",
        "exercise",
        "uninstall",
    ] {
        text += &format!("[profiles.user.steps.{step}]\nscript='true'\n");
    }
    text
}
fn parse(head: &str, docker: &str) -> Result<(tempfile::TempDir, ValidatedRecipe)> {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    std::fs::create_dir(root.join("input")).unwrap();
    let path = root.join("theseus.toml");
    std::fs::write(&path, source(head, docker)).unwrap();
    load(&path).map(|recipe| (temp, recipe))
}
const SCHEMA_10: &str = "schema_version=10\nscenarios=['clean','upgrade']";

fn run(docker: &str, boundary: Boundary) -> (Boundary, engine::RunResult, RunJournal) {
    run_as(SCHEMA_10, docker, true, boundary)
}
fn run_as(
    head: &str,
    docker: &str,
    allow_privileged_daemon: bool,
    mut boundary: Boundary,
) -> (Boundary, engine::RunResult, RunJournal) {
    let (temp, recipe) = parse(head, docker).unwrap();
    let options = RunOptions {
        output_root: temp.path().join("runs"),
        allow_privileged_daemon,
        ..RunOptions::all(&recipe)
    };
    let result = engine::run_with(
        &recipe,
        options,
        CancellationToken::default(),
        &mut boundary,
        |_| {},
    )
    .unwrap();
    let journal = theseus::report::load_journal(result.report_path.parent().unwrap()).unwrap();
    (boundary, result, journal)
}

#[test]
fn the_daemon_is_journaled_before_its_guest_and_removed_after_it() {
    let (boundary, result, journal) = run(DOCKER, Boundary::default());
    assert_eq!(result.report.outcome, RunOutcome::Passed);
    assert_eq!(
        boundary.events,
        [
            "create daemon user-clean",
            "create guest user-clean",
            "remove guest user-clean",
            "remove daemon user-clean",
            "create daemon user-upgrade",
            "create guest user-upgrade",
            "remove guest user-upgrade",
            "remove daemon user-upgrade",
        ]
    );
    // Two owned resources per matrix entry, the daemon first, all removed.
    assert_eq!(journal.resources.len(), 4);
    assert!(journal.resources[0].labels.contains_key(ROLE_LABEL));
    assert!(!journal.resources[1].labels.contains_key(ROLE_LABEL));
    assert!(journal.resources.iter().all(|resource| resource.removed));
    assert!(journal.cleanup_errors.is_empty());
    for scenario in &result.report.scenarios {
        assert!(matches!(scenario.teardown, TeardownStatus::Complete));
        // The report's container is the guest, never the daemon.
        assert!(
            scenario
                .container_id
                .as_ref()
                .unwrap()
                .starts_with("guest-")
        );
    }
}

#[test]
fn engine_refuses_docker_recipe_without_opt_in() {
    let (temp, recipe) = parse(SCHEMA_10, DOCKER).unwrap();
    let options = RunOptions {
        output_root: temp.path().join("runs"),
        ..RunOptions::all(&recipe)
    };
    let mut boundary = Boundary::default();
    let error = engine::run_with(
        &recipe,
        options,
        CancellationToken::default(),
        &mut boundary,
        |_| {},
    )
    .err()
    .expect("refused");
    assert!(
        format!("{error:#}").contains(engine::PRIVILEGED_DAEMON_REFUSAL),
        "{error:#}"
    );
    // Refused before the run directory or any container exists.
    assert!(boundary.events.is_empty(), "{:?}", boundary.events);
    assert!(!temp.path().join("runs").exists());
}

#[test]
fn the_default_options_do_not_opt_in() {
    let (_, recipe) = parse(SCHEMA_10, DOCKER).unwrap();
    assert!(!RunOptions::all(&recipe).allow_privileged_daemon);
}

#[test]
fn recipe_without_docker_needs_no_opt_in() {
    let (boundary, result, _) = run_as(
        "schema_version=9\nscenarios=['clean']",
        "",
        false,
        Boundary::default(),
    );
    assert_eq!(result.report.outcome, RunOutcome::Passed);
    assert!(result.report.errors.is_empty());
    assert_eq!(
        boundary.events,
        ["create guest user-clean", "remove guest user-clean"]
    );
}

#[test]
fn a_recipe_without_a_daemon_owns_only_its_guest() {
    let (boundary, result, journal) = run("", Boundary::default());
    assert_eq!(result.report.outcome, RunOutcome::Passed);
    assert!(
        boundary
            .events
            .iter()
            .all(|event| !event.contains("daemon"))
    );
    assert_eq!(journal.resources.len(), 2);
}

#[test]
fn a_daemon_whose_guest_was_never_created_is_still_removed() {
    let (boundary, result, journal) = run(
        DOCKER,
        Boundary {
            guest_creation_fails: true,
            ..Boundary::default()
        },
    );
    assert_ne!(result.report.outcome, RunOutcome::Passed);
    assert_eq!(
        boundary.events,
        [
            "create daemon user-clean",
            "remove daemon user-clean",
            "create daemon user-upgrade",
            "remove daemon user-upgrade",
        ]
    );
    assert_eq!(journal.resources.len(), 2);
    assert!(journal.resources.iter().all(|resource| resource.removed));
}

#[test]
fn a_daemon_that_cannot_be_removed_fails_teardown_and_stays_journaled() {
    let (_, result, journal) = run(
        DOCKER,
        Boundary {
            daemon_removal_fails: true,
            ..Boundary::default()
        },
    );
    for scenario in &result.report.scenarios {
        assert!(
            matches!(&scenario.teardown, TeardownStatus::Failed { reason } if reason.contains("daemon removal refused")),
            "{:?}",
            scenario.teardown
        );
    }
    let daemons: Vec<_> = journal
        .resources
        .iter()
        .filter(|resource| resource.labels.contains_key(ROLE_LABEL))
        .collect();
    assert_eq!(daemons.len(), 2);
    // Left for `theseus cleanup`, which removes every journaled resource.
    assert!(daemons.iter().all(|resource| !resource.removed));
    assert_eq!(journal.cleanup_errors.len(), 2);
}

#[test]
fn the_docker_block_parses_with_defaults_and_validates() {
    let (_temp, recipe) = parse(SCHEMA_10, DOCKER).unwrap();
    let docker = recipe.recipe.docker.as_ref().unwrap();
    assert_eq!(docker.image, "docker:28-dind");
    assert_eq!(docker.load, ["ubuntu:24.04"]);
    assert_eq!(docker.share, ["/home/theseus", "/workspace"]);
    assert_eq!(GUEST_DOCKER_HOST, "tcp://127.0.0.1:2375");
    let error = |head: &str, docker: &str| format!("{:#}", parse(head, docker).unwrap_err());
    for older in ["schema_version=1", "schema_version=9\nscenarios=['clean']"] {
        assert!(
            error(older, DOCKER).contains("docker needs recipe schema version 10"),
            "{older}"
        );
    }
    assert!(error(SCHEMA_10, "[docker]\nload=[]\n").contains("missing field `image`"));
    for image in ["", "--privileged", "has space"] {
        assert!(
            error(SCHEMA_10, &format!("[docker]\nimage='{image}'\n"))
                .contains("docker.image must be an image reference"),
            "{image:?}"
        );
    }
    assert!(
        error(SCHEMA_10, "[docker]\nimage='d'\nload=['a','a']\n")
            .contains("duplicate docker.load image a")
    );
    assert!(
        error(SCHEMA_10, "[docker]\nimage='d'\nload=['-x']\n")
            .contains("docker.load must be an image reference")
    );
    let many: Vec<String> = (0..=MAX_LOADED_IMAGES).map(|i| format!("'i{i}'")).collect();
    assert!(
        error(
            SCHEMA_10,
            &format!("[docker]\nimage='d'\nload=[{}]\n", many.join(","))
        )
        .contains("at most 16 images")
    );
    for (share, message) in [
        ("[]", "docker.share lists 1 to 8 guest paths"),
        ("['/']", "sharing the entire filesystem is forbidden"),
        ("['/proc/x']", "unsupported docker.share path"),
        ("['/inputs']", "unsupported docker.share path"),
        (
            "['/workspace/a','/workspace/a/b']",
            "overlapping docker.share paths",
        ),
        ("['relative']", ""),
    ] {
        let text = error(SCHEMA_10, &format!("[docker]\nimage='d'\nshare={share}\n"));
        assert!(text.contains(message), "{share}: {text}");
    }
    assert!(
        error(SCHEMA_10, "[docker]\nimage='d'\nprivileged=false\n")
            .contains("unknown field `privileged`")
    );
    assert!(
        error("schema_version=11\nscenarios=['clean']", "")
            .contains("unsupported recipe schema version 11")
    );
}

/// The example recipe against a real daemon: a tool in the guest starts
/// containers on its private daemon, an inner container writes through a bind
/// mount of a guest path, and nothing is left on the host.
#[test]
#[ignore = "requires Docker with privileged containers, and docker:28-cli, docker:28-dind and ubuntu:24.04 locally; CI runs it in the docker sidecar job"]
fn real_private_daemon_runs_containers_for_the_guest_and_leaves_nothing() {
    use std::process::Command;
    let recipe = load(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/docker-sidecar/theseus.toml"),
    )
    .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let options = RunOptions {
        output_root: temp.path().join("runs"),
        allow_privileged_daemon: true,
        ..RunOptions::all(&recipe)
    };
    let result = engine::run(&recipe, options, CancellationToken::default(), |_| {}).unwrap();
    assert_eq!(
        result.report.outcome,
        RunOutcome::Passed,
        "{:#?}",
        result.report
    );
    assert_eq!(result.report.counts().review_findings, 0);
    let scenario = &result.report.scenarios[0];
    assert!(scenario.unmet_requirements().is_empty());
    let exercise = scenario
        .stages
        .iter()
        .find(|stage| stage.step == Some(StepName::Exercise))
        .unwrap();
    assert_eq!(
        exercise.commands[0].environment["DOCKER_HOST"],
        GUEST_DOCKER_HOST
    );
    let journal = theseus::report::load_journal(result.report_path.parent().unwrap()).unwrap();
    assert_eq!(journal.resources.len(), 2);
    assert!(journal.resources.iter().all(|resource| resource.removed));
    let left = Command::new("docker")
        .args([
            "ps",
            "--all",
            "--quiet",
            "--filter",
            &format!("label=io.theseus.run={}", result.report.run_id),
        ])
        .output()
        .unwrap();
    assert!(left.status.success());
    assert_eq!(String::from_utf8_lossy(&left.stdout).trim(), "");
}

#[test]
fn the_preview_warns_that_the_daemon_is_root_equivalent() {
    let (_temp, recipe) = parse(SCHEMA_10, DOCKER).unwrap();
    let options = RunOptions::all(&recipe);
    let text = theseus::tui::App::preview(recipe, options).preview_text();
    assert!(
        text.contains("root-equivalent access to this host"),
        "{text}"
    );
    assert!(text.contains("--allow-privileged-daemon"), "{text}");
}

fn theseus(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_theseus"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

// Break caught: the CLI creating a run directory, journal and report for a
// recipe it is about to refuse.
#[test]
fn run_without_opt_in_is_refused_before_anything_is_created() {
    let (temp, _) = parse(SCHEMA_10, DOCKER).unwrap();
    let out = theseus(
        temp.path(),
        &["run", "--headless", "--recipe", "theseus.toml"],
    );
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains(engine::PRIVILEGED_DAEMON_REFUSAL),
        "{stderr}"
    );
    assert!(!temp.path().join(".theseus-runs").exists());
}

// Break caught: a mixed suite running its plain variant, containers and all,
// before refusing the one with [docker].
#[test]
fn compare_without_opt_in_refuses_a_docker_variant_before_any_variant_runs() {
    let (temp, _) = parse(SCHEMA_10, DOCKER).unwrap();
    std::fs::write(
        temp.path().join("plain.toml"),
        source("schema_version=9\nscenarios=['clean']", ""),
    )
    .unwrap();
    std::fs::write(
        temp.path().join("comparison.toml"),
        "schema_version=1\nname='mixed'\nbaseline='plain'\nprofiles=['user']\nscenarios=['clean']\nstages=['configured']\n[[variants]]\nid='plain'\nrecipe='plain.toml'\n[[variants]]\nid='daemon'\nrecipe='theseus.toml'\n[[scopes]]\nid='home'\nprofile='user'\npath='/home/theseus'\n",
    )
    .unwrap();
    let out = theseus(
        temp.path(),
        &["compare", "--headless", "--suite", "comparison.toml"],
    );
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains(engine::PRIVILEGED_DAEMON_REFUSAL),
        "{stderr}"
    );
    assert!(stderr.contains("daemon"), "{stderr}");
    assert!(!temp.path().join(".theseus-comparisons").exists());
}

fn compare_with_sidecar(
    boundary: &mut Boundary,
) -> (tempfile::TempDir, theseus::comparison::ComparisonResult) {
    use theseus::comparison::{self, SuiteRunOptions};
    let (temp, _) = parse(SCHEMA_10, DOCKER).unwrap();
    let root = temp.path();
    std::fs::write(root.join("plain.toml"), source(SCHEMA_10, "")).unwrap();
    let path = root.join("suite.toml");
    std::fs::write(
        &path,
        r#"
schema_version=1
name='sidecars'
baseline='private'
profiles=['user']
scenarios=['clean','upgrade']
stages=['configured']
[[variants]]
id='private'
recipe='theseus.toml'
[[variants]]
id='plain'
recipe='plain.toml'
[[scopes]]
id='home'
profile='user'
path='/home/theseus'
"#,
    )
    .unwrap();
    let result = comparison::run_with(
        &comparison::load(&path).unwrap(),
        SuiteRunOptions {
            output_root: root.join("results"),
            pull: false,
            allow_privileged_daemon: true,
        },
        CancellationToken::default(),
        boundary,
        |_| {},
    )
    .unwrap();
    (temp, result)
}

#[test]
fn comparison_owns_a_fresh_daemon_per_selected_scenario_only() {
    let mut boundary = Boundary::default();
    let (_temp, result) = compare_with_sidecar(&mut boundary);
    assert_eq!(
        boundary.events,
        [
            "create daemon user-clean",
            "create guest user-clean",
            "remove guest user-clean",
            "remove daemon user-clean",
            "create daemon user-upgrade",
            "create guest user-upgrade",
            "remove guest user-upgrade",
            "remove daemon user-upgrade",
            "create guest user-clean",
            "remove guest user-clean",
            "create guest user-upgrade",
            "remove guest user-upgrade",
        ]
    );
    assert_eq!(result.report.outcome, RunOutcome::Passed);
    assert_eq!(result.report.sources.len(), 2);
    for (source, count) in result.report.sources.iter().zip([4, 2]) {
        let path = result
            .report_path
            .parent()
            .unwrap()
            .join(source.report_path.as_ref().unwrap());
        let journal = theseus::report::load_journal(path.parent().unwrap()).unwrap();
        assert_eq!(journal.resources.len(), count);
        assert!(journal.resources.iter().all(|r| r.removed));
    }
}

#[test]
fn comparison_cannot_run_a_guest_when_the_requested_daemon_is_unavailable() {
    for missing in [true, false] {
        let mut boundary = Boundary {
            daemon_missing: missing,
            daemon_creation_fails: !missing,
            ..Default::default()
        };
        let (_temp, result) = compare_with_sidecar(&mut boundary);
        assert_eq!(result.report.outcome, RunOutcome::Incomplete);
        assert!(
            result.report.sources[0]
                .error
                .as_ref()
                .unwrap()
                .contains("private Docker daemon")
        );
        assert!(
            boundary
                .events
                .iter()
                .all(|event| event.starts_with("create daemon"))
        );
    }
}

#[test]
fn comparison_removes_the_daemon_even_if_guest_creation_fails() {
    let mut boundary = Boundary {
        guest_creation_fails: true,
        ..Default::default()
    };
    let (_temp, result) = compare_with_sidecar(&mut boundary);
    assert_eq!(result.report.outcome, RunOutcome::Incomplete);
    assert_eq!(
        boundary.events,
        [
            "create daemon user-clean",
            "remove daemon user-clean",
            "create daemon user-upgrade",
            "remove daemon user-upgrade",
        ]
    );
}

#[test]
fn private_daemon_selection_cannot_be_redirected_by_recipe_environment() {
    let (temp, _) = parse(SCHEMA_10, DOCKER).unwrap();
    let path = temp.path().join("theseus.toml");
    let original = source(SCHEMA_10, DOCKER);
    for setting in [
        "env={DOCKER_HOST='other'}",
        "env={DOCKER_CONTEXT='other'}",
        "pass_env=['DOCKER_HOST']",
        "pass_env=['DOCKER_CONTEXT']",
    ] {
        for step in [
            "install_base",
            "upgrade",
            "configure",
            "exercise",
            "uninstall",
        ] {
            let header = format!("[profiles.user.steps.{step}]");
            std::fs::write(
                &path,
                original.replace(&header, &format!("{header}\n{setting}")),
            )
            .unwrap();
            let error = load(&path).unwrap_err();
            assert!(format!("{error:#}").contains("private Docker daemon"));
        }
    }
    for table in [
        "[[requires]]\nid='probe'",
        "[[profiles.user.checks]]\nid='check'\ncheckpoint='configured'\nkind='command'\nexpected_exit=0",
    ] {
        let text = format!("{original}\n{table}\nscript='true'\nenv={{DOCKER_HOST='other'}}\n");
        std::fs::write(&path, &text).unwrap();
        assert!(format!("{:#}", load(&path).unwrap_err()).contains("private Docker daemon"));
        std::fs::write(&path, text.replace(DOCKER, "")).unwrap();
        load(&path).unwrap();
    }
}

#[test]
fn shared_volumes_are_only_canonical_paths_in_the_disposable_guest_trees() {
    // All values are inert recipe text. No paths are opened or mounted.
    for path in [
        "/workspace",
        "/workspace/project/data",
        "/home/theseus",
        "/home/theseus/.local/share",
    ] {
        let config = format!("{DOCKER}share=['{path}']\n");
        let (_temp, recipe) = parse(SCHEMA_10, &config).unwrap();
        assert_eq!(recipe.recipe.docker.unwrap().share, [path]);
    }
    for path in [
        "/unrelated",
        "/workspace-neighbor",
        "/home/theseus-other",
        "/workspace/../other",
        "/workspace/./data",
        "/workspace//data",
        "//workspace",
        "/workspace/source:/workspace/target",
        "/workspace/source:/workspace/target:ro",
        "/home/theseus/data:option",
        "/workspace/data\\other",
        "/workspace/data\tother",
        "C:/workspace",
    ] {
        let config = format!("{DOCKER}share=['{path}']\n");
        assert!(parse(SCHEMA_10, &config).is_err(), "{path:?}");
    }
}
