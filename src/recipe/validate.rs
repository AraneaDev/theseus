use super::*;
use crate::model::{Checkpoint, ProfileName, ScenarioKind, StepName};
use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct ValidatedRecipe {
    pub recipe: Recipe,
    pub path: PathBuf,
    pub project_root: PathBuf,
    pub base_artifact: Option<PathBuf>,
    pub target_artifact: PathBuf,
    /// SHA-256 of the recipe's original bytes, without host environment values.
    pub digest: String,
}
impl ValidatedRecipe {
    /// Declared scenario order, with the unchanged v1 clean/upgrade defaults.
    pub fn declared_scenarios(&self) -> Vec<ScenarioKind> {
        self.recipe
            .scenarios
            .clone()
            .unwrap_or_else(|| vec![ScenarioKind::Clean, ScenarioKind::Upgrade])
    }

    pub(crate) fn validate_membership(
        &self,
        profiles: &[ProfileName],
        scenarios: &[ScenarioKind],
    ) -> Result<()> {
        ensure!(
            !profiles.is_empty() && !scenarios.is_empty(),
            "select at least one profile and scenario"
        );
        let declared = self.declared_scenarios();
        for scenario in scenarios {
            ensure!(
                declared.contains(scenario),
                "scenario {scenario} is not declared by this recipe"
            );
        }
        for name in profiles {
            ensure!(
                self.recipe.profiles.contains_key(name),
                "profile {name} is not defined"
            );
        }
        Ok(())
    }

    pub fn validate_selection(
        &self,
        profiles: &[ProfileName],
        scenarios: &[ScenarioKind],
    ) -> Result<()> {
        self.validate_membership(profiles, scenarios)?;
        let declared = self.declared_scenarios();
        for name in profiles {
            let profile = &self.recipe.profiles[name];
            for scenario in scenarios {
                super::validate_mcp_contract(profile, *scenario)?;
                let required = self.required_steps(name, profile, scenario, &declared)?;
                for step in required {
                    ensure!(
                        profile.steps.contains_key(step),
                        "{name}/{scenario} requires step {step}"
                    );
                }
                if crate::model::checkpoint_applies(*scenario, Checkpoint::TargetInstalled)
                    && *scenario != ScenarioKind::Upgrade
                {
                    ensure!(
                        !profile
                            .checks
                            .iter()
                            .any(|c| c.checkpoint == Checkpoint::TargetInstalled
                                && matches!(c.expectation, Expectation::Preserved { .. })),
                        "preserved at target_installed requires the upgrade scenario"
                    );
                }
            }
        }
        Ok(())
    }

    /// Validate one selected scenario's profile contract and return its required steps.
    fn required_steps(
        &self,
        name: &ProfileName,
        profile: &Profile,
        scenario: &ScenarioKind,
        declared: &[ScenarioKind],
    ) -> Result<&'static [StepName]> {
        Ok(match scenario {
            ScenarioKind::PluginLifecycle => {
                ensure!(
                    *name == ProfileName::User,
                    "plugin_lifecycle requires user profile"
                );
                super::validate_plugin_contract(profile)?;
                &super::plugin::STEPS[..]
            }
            ScenarioKind::InterruptedRollback => {
                ensure!(
                    self.base_artifact.is_some(),
                    "interrupted_rollback requires artifacts.base"
                );
                super::interrupted_rollback::validate_profile(
                    profile,
                    &self.recipe.observe,
                    declared,
                )?;
                &[
                    StepName::InstallBase,
                    StepName::Configure,
                    StepName::Exercise,
                    StepName::InterruptUpgrade,
                    StepName::Rollback,
                    StepName::ExerciseRolledBack,
                    StepName::Uninstall,
                ][..]
            }
            ScenarioKind::Rollback => {
                ensure!(
                    self.base_artifact.is_some(),
                    "rollback requires artifacts.base"
                );
                super::rollback::validate_profile(profile, &self.recipe.observe, declared)?;
                &[
                    StepName::InstallBase,
                    StepName::Configure,
                    StepName::Exercise,
                    StepName::AttemptUpgrade,
                    StepName::Rollback,
                    StepName::ExerciseRolledBack,
                    StepName::Uninstall,
                ][..]
            }
            ScenarioKind::Downgrade => {
                ensure!(
                    self.base_artifact.is_some(),
                    "downgrade requires artifacts.base"
                );
                super::downgrade::validate_profile(profile)?;
                if matches!(
                    profile.downgrade,
                    Some(DowngradeContract::Compatible { .. })
                ) {
                    ensure!(
                        profile.steps.contains_key(&StepName::ExerciseDowngraded),
                        "{name}/downgrade requires step exercise_downgraded"
                    );
                }
                &[
                    StepName::InstallTarget,
                    StepName::Configure,
                    StepName::Exercise,
                    StepName::Downgrade,
                    StepName::Uninstall,
                ][..]
            }
            ScenarioKind::Clean => &[
                StepName::InstallTarget,
                StepName::Configure,
                StepName::Exercise,
                StepName::Uninstall,
            ][..],
            ScenarioKind::Reinstall => {
                ensure!(
                    profile
                        .checks
                        .iter()
                        .any(|check| check.checkpoint == Checkpoint::Reinstalled
                            && matches!(check.expectation, Expectation::Unchanged { .. })),
                    "{name}/reinstall requires at least one unchanged contract"
                );
                &[
                    StepName::InstallTarget,
                    StepName::Configure,
                    StepName::Exercise,
                    StepName::Reinstall,
                    StepName::Uninstall,
                ][..]
            }
            ScenarioKind::InterruptedInstall | ScenarioKind::InterruptedUpgrade => {
                self.interrupted_required_steps(name, profile, scenario)?
            }
            ScenarioKind::Upgrade => {
                ensure!(
                    self.base_artifact.is_some(),
                    "upgrade requires artifacts.base"
                );
                &[
                    StepName::InstallBase,
                    StepName::Configure,
                    StepName::Upgrade,
                    StepName::Exercise,
                    StepName::Uninstall,
                ][..]
            }
        })
    }

    fn interrupted_required_steps(
        &self,
        name: &ProfileName,
        profile: &Profile,
        scenario: &ScenarioKind,
    ) -> Result<&'static [StepName]> {
        ensure!(
            profile
                .checks
                .iter()
                .any(|check| check.checkpoint == Checkpoint::Interrupted
                    && check.expectation.path().is_some()),
            "{name}/{scenario} requires an interrupted filesystem contract"
        );
        ensure!(profile.checks.iter().any(|check| check.checkpoint == Checkpoint::Recovered && matches!(&check.expectation, Expectation::Executable { stdout_contains: Some(value), .. } if !value.trim().is_empty())), "{name}/{scenario} requires a recovered Executable contract with nonempty stdout_contains");
        Ok(if *scenario == ScenarioKind::InterruptedUpgrade {
            ensure!(
                self.base_artifact.is_some(),
                "interrupted_upgrade requires artifacts.base"
            );
            ensure!(
                profile
                    .checks
                    .iter()
                    .any(|check| check.checkpoint == Checkpoint::Recovered
                        && match &check.expectation {
                            Expectation::Unchanged { .. } | Expectation::Preserved { .. } => true,
                            Expectation::Command {
                                stdout_contains: Some(value),
                                ..
                            } => !value.trim().is_empty(),
                            _ => false,
                        }),
                "{name}/{scenario} requires a recovered data contract"
            );
            &[
                StepName::InstallBase,
                StepName::InterruptUpgrade,
                StepName::RecoverUpgrade,
                StepName::Configure,
                StepName::Exercise,
                StepName::Uninstall,
            ][..]
        } else {
            ensure!(
                !profile.checks.iter().any(|check| matches!(
                    check.checkpoint,
                    Checkpoint::Interrupted | Checkpoint::Recovered
                ) && matches!(
                    check.expectation,
                    Expectation::Preserved { .. }
                )),
                "preserved at interrupted/recovered requires interrupted_upgrade configuration"
            );
            &[
                StepName::InterruptInstall,
                StepName::RecoverInstall,
                StepName::Configure,
                StepName::Exercise,
                StepName::Uninstall,
            ][..]
        })
    }
}
pub fn load(path: &Path) -> Result<ValidatedRecipe> {
    let path = path.canonicalize().context("resolve recipe path")?;
    let bytes = fs::read(&path).context("read recipe")?;
    parse_bytes(&path, &bytes)
}

/// Validate exact recipe bytes against a source path in a canonical parent directory.
/// The source file itself need not exist, so adjacent drafts keep their original root.
pub fn parse_bytes(path: &Path, bytes: &[u8]) -> Result<ValidatedRecipe> {
    ensure!(path.is_absolute(), "recipe source path must be absolute");
    let project_root = path
        .parent()
        .context("recipe must have a parent directory")?
        .to_path_buf();
    ensure!(
        project_root
            .canonicalize()
            .context("resolve recipe source directory")?
            == project_root,
        "recipe source directory must be canonical"
    );
    let mut recipe: Recipe =
        toml::from_str(std::str::from_utf8(bytes)?).context("parse theseus.toml")?;
    let (plugin_declared, interrupted_rollback_declared, rollback_declared, downgrade_declared) =
        validate_schema_scenarios(&recipe)?;
    validate_recipe_basics(&mut recipe)?;
    validate_guest_docker(&recipe, plugin_declared)?;
    let rules = RecipeRules {
        private_daemon: recipe.docker.is_some(),
        schema_version: recipe.schema_version,
        network: recipe.network,
        scenarios: recipe.scenarios.as_ref(),
        observe: &recipe.observe,
        plugin_declared,
        interrupted_rollback_declared,
        rollback_declared,
        downgrade_declared,
    };
    for (name, profile) in &mut recipe.profiles {
        validate_profile_features(&rules, name, profile)?;
        validate_profile_steps(&rules, profile)?;
        let mut ids = BTreeSet::new();
        for check in &mut profile.checks {
            validate_check_checkpoint(&rules, name, &mut ids, check)?;
            validate_check_expectation(&rules, check)?;
        }
    }
    for profile in recipe.profiles.values() {
        if rollback_declared {
            super::rollback::validate_profile(
                profile,
                &recipe.observe,
                recipe.scenarios.as_deref().unwrap_or_default(),
            )?;
        }
        if interrupted_rollback_declared {
            super::interrupted_rollback::validate_profile(
                profile,
                &recipe.observe,
                recipe.scenarios.as_deref().unwrap_or_default(),
            )?;
        }
        if profile.downgrade.is_some() {
            super::downgrade::validate_profile(profile)?;
        }
    }
    let target_artifact = resolve_artifact(&project_root, &recipe.artifacts.target)?;
    let base_artifact = recipe
        .artifacts
        .base
        .as_ref()
        .map(|p| resolve_artifact(&project_root, p))
        .transpose()?;
    Ok(ValidatedRecipe {
        recipe,
        path: path.to_path_buf(),
        project_root,
        base_artifact,
        target_artifact,
        digest: format!("{:x}", Sha256::digest(bytes)),
    })
}

/// Recipe-wide facts the per-profile validation reads while the profiles are borrowed mutably.
struct RecipeRules<'a> {
    private_daemon: bool,
    schema_version: u32,
    network: Network,
    scenarios: Option<&'a Vec<ScenarioKind>>,
    observe: &'a [String],
    plugin_declared: bool,
    interrupted_rollback_declared: bool,
    rollback_declared: bool,
    downgrade_declared: bool,
}

/// Returns (plugin, interrupted_rollback, rollback, downgrade) declared flags.
fn validate_schema_scenarios(recipe: &Recipe) -> Result<(bool, bool, bool, bool)> {
    match recipe.schema_version {
        1 => ensure!(
            recipe.scenarios.is_none(),
            "scenarios requires recipe schema version 2"
        ),
        2..=super::MAX_SCHEMA_VERSION => {
            let scenarios = recipe.scenarios.as_ref().with_context(|| {
                format!(
                    "recipe schema version {} requires an explicit scenarios list",
                    recipe.schema_version
                )
            })?;
            ensure!(!scenarios.is_empty(), "declare at least one scenario");
            let mut seen = BTreeSet::new();
            for scenario in scenarios {
                ensure!(seen.insert(scenario), "duplicate scenario {scenario}");
            }
        }
        version => bail!("unsupported recipe schema version {version}"),
    }
    let plugin_declared = recipe
        .scenarios
        .as_ref()
        .is_some_and(|s| s.contains(&ScenarioKind::PluginLifecycle));
    ensure!(
        !plugin_declared || recipe.schema_version >= 7,
        "plugin_lifecycle requires recipe schema version 7"
    );
    ensure!(
        !plugin_declared || recipe.network == Network::None,
        "plugin_lifecycle requires network none"
    );
    validate_requirements(recipe, plugin_declared)?;
    let interrupted_rollback_declared = recipe
        .scenarios
        .as_ref()
        .is_some_and(|s| s.contains(&ScenarioKind::InterruptedRollback));
    ensure!(
        !interrupted_rollback_declared || recipe.schema_version >= 6,
        "interrupted_rollback requires recipe schema version 6"
    );
    let rollback_declared = recipe
        .scenarios
        .as_ref()
        .is_some_and(|s| s.contains(&ScenarioKind::Rollback));
    ensure!(
        !rollback_declared || recipe.schema_version >= 5,
        "rollback requires recipe schema version 5"
    );
    let downgrade_declared = recipe
        .scenarios
        .as_ref()
        .is_some_and(|scenarios| scenarios.contains(&ScenarioKind::Downgrade));
    ensure!(
        !downgrade_declared || recipe.schema_version >= 4,
        "downgrade requires recipe schema version 4"
    );
    if recipe.schema_version < 3 {
        ensure!(
            !recipe
                .scenarios
                .as_ref()
                .is_some_and(|scenarios| scenarios.iter().any(|kind| matches!(
                    kind,
                    ScenarioKind::InterruptedInstall | ScenarioKind::InterruptedUpgrade
                ))),
            "interruption requires recipe schema version 3"
        );
    }
    Ok((
        plugin_declared,
        interrupted_rollback_declared,
        rollback_declared,
        downgrade_declared,
    ))
}

/// Schema 9 guest prerequisites. Plugin and MCP lifecycles bind an exact stage
/// sequence, so they declare none; an MCP contract is schema 8 only.
fn validate_requirements(recipe: &Recipe, plugin_declared: bool) -> Result<()> {
    if recipe.requires.is_empty() {
        return Ok(());
    }
    ensure!(
        recipe.schema_version >= 9,
        "requires needs recipe schema version 9"
    );
    ensure!(
        !plugin_declared,
        "requires is not available with plugin_lifecycle"
    );
    ensure!(
        recipe.requires.len() <= super::MAX_REQUIREMENTS,
        "at most {} requirements can be declared",
        super::MAX_REQUIREMENTS
    );
    let mut ids = BTreeSet::new();
    for requirement in &recipe.requires {
        let id = &requirement.id;
        ensure!(
            (1..=64).contains(&id.len())
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')),
            "requirement ID must be 1 to 64 characters of A-Z, a-z, 0-9, '.', '_' or '-': {id}"
        );
        ensure!(ids.insert(id), "duplicate requirement ID {id}");
        validate_command(
            recipe.docker.is_some(),
            &requirement.script,
            requirement.timeout_seconds,
            &requirement.env,
            &[],
        )
        .with_context(|| format!("requirement {id}"))?;
    }
    Ok(())
}

/// An image reference handed to the Docker CLI as one argument.
fn validate_image_reference(reference: &str, what: &str) -> Result<()> {
    ensure!(
        (1..=255).contains(&reference.len())
            && !reference.starts_with('-')
            && reference
                .bytes()
                .all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'\'' | b'\\')),
        "{what} must be an image reference of 1 to 255 printable characters that does not start with '-': {reference}"
    );
    Ok(())
}

/// Schema 10 guest Docker daemon. The sidecar changes no stage sequence, but
/// plugin and MCP lifecycles are not rehearsed with one, so they declare none.
fn validate_guest_docker(recipe: &Recipe, plugin_declared: bool) -> Result<()> {
    let Some(docker) = &recipe.docker else {
        return Ok(());
    };
    ensure!(
        recipe.schema_version >= 10,
        "docker needs recipe schema version 10"
    );
    ensure!(
        !plugin_declared,
        "docker is not available with plugin_lifecycle"
    );
    validate_image_reference(&docker.image, "docker.image")?;
    ensure!(
        docker.load.len() <= super::MAX_LOADED_IMAGES,
        "at most {} images can be loaded",
        super::MAX_LOADED_IMAGES
    );
    let mut loaded = BTreeSet::new();
    for image in &docker.load {
        validate_image_reference(image, "docker.load")?;
        ensure!(loaded.insert(image), "duplicate docker.load image {image}");
    }
    validate_shared_paths(&docker.share)
}

/// Only a single guest destination may reach Docker's --volume argument.
/// A colon would turn it into a source/destination mount specification.
pub(crate) fn validate_shared_paths(paths: &[String]) -> Result<()> {
    ensure!(
        (1..=MAX_SHARED_PATHS).contains(&paths.len()),
        "docker.share lists 1 to {MAX_SHARED_PATHS} guest paths"
    );
    for (index, path) in paths.iter().enumerate() {
        ensure!(path != "/", "sharing the entire filesystem is forbidden");
        ensure!(
            SHARED_GUEST_ROOTS.iter().any(|root| contained(path, root))
                && !path.contains([':', '\\'])
                && !path.chars().any(char::is_control)
                && normalize_container_path(path)? == *path,
            "unsupported docker.share path {path:?}. Use a canonical guest path in /home/theseus or /workspace"
        );
        for other in &paths[..index] {
            ensure!(
                !contained(path, other) && !contained(other, path),
                "overlapping docker.share paths: {other} and {path}"
            );
        }
    }
    Ok(())
}

fn validate_recipe_basics(recipe: &mut Recipe) -> Result<()> {
    ensure!(
        !recipe.name.trim().is_empty() && !recipe.image.trim().is_empty(),
        "name and image cannot be empty"
    );
    ensure!(
        !recipe.profiles.is_empty(),
        "at least one profile is required"
    );
    ensure!(
        !recipe.observe.is_empty(),
        "at least one observed root is required"
    );
    ensure!(
        recipe.limits.max_entries > 0 && recipe.limits.max_content_bytes > 0,
        "observation limits must be positive"
    );
    for root in &mut recipe.observe {
        *root = normalize_container_path(root)?;
        ensure!(root != "/", "observing the entire filesystem is forbidden");
        ensure!(
            !["/proc", "/sys", "/dev"].iter().any(|p| contained(root, p)),
            "unsupported observed root {root}"
        );
    }
    for (index, root) in recipe.observe.iter().enumerate() {
        for other in &recipe.observe[..index] {
            ensure!(
                !contained(root, other) && !contained(other, root),
                "overlapping observed roots: {other} and {root}"
            );
        }
    }
    Ok(())
}

fn validate_profile_features(
    rules: &RecipeRules<'_>,
    name: &ProfileName,
    profile: &Profile,
) -> Result<()> {
    if profile.mcp.is_some() {
        ensure!(
            rules.schema_version == 8
                && rules.network == Network::None
                && *name == ProfileName::User,
            "MCP contract requires schema 8, network none and user profile"
        );
        let scenarios = rules.scenarios.unwrap();
        ensure!(
            scenarios.len() == 1,
            "MCP contract requires exactly one scenario"
        );
        super::validate_mcp_contract(profile, scenarios[0])?;
    }
    let plugin_features = profile.plugin.is_some()
        || profile
            .steps
            .keys()
            .any(|s| matches!(s, StepName::DisablePlugin | StepName::EnablePlugin))
        || profile.checks.iter().any(|c| {
            matches!(
                c.checkpoint,
                Checkpoint::PluginDisabled | Checkpoint::PluginEnabled
            )
        });
    ensure!(
        !plugin_features || rules.plugin_declared,
        "plugin features require declared plugin_lifecycle scenario"
    );
    if rules.plugin_declared {
        ensure!(
            *name == ProfileName::User,
            "plugin_lifecycle requires user profile"
        );
        super::validate_plugin_contract(profile)?;
    }
    super::rollback::validate_features(
        profile,
        rules.schema_version,
        rules.rollback_declared,
        rules.interrupted_rollback_declared,
    )?;
    ensure!(
        profile.interrupted_rollback.is_none() || rules.schema_version >= 6,
        "interrupted_rollback requires recipe schema version 6"
    );
    ensure!(
        profile.interrupted_rollback.is_none() || rules.interrupted_rollback_declared,
        "interrupted_rollback policy requires declared interrupted_rollback scenario"
    );
    let downgrade_features = profile.downgrade.is_some()
        || profile
            .steps
            .keys()
            .any(|step| matches!(step, StepName::Downgrade | StepName::ExerciseDowngraded))
        || profile.checks.iter().any(|check| {
            matches!(
                check.checkpoint,
                Checkpoint::Downgraded | Checkpoint::DowngradeRejected
            )
        });
    ensure!(
        !downgrade_features || rules.schema_version >= 4,
        "downgrade requires recipe schema version 4"
    );
    ensure!(
        !downgrade_features || rules.downgrade_declared,
        "downgrade features require declared downgrade scenario"
    );
    Ok(())
}

fn validate_profile_steps(rules: &RecipeRules<'_>, profile: &Profile) -> Result<()> {
    if rules.schema_version == 1 {
        ensure!(
            !profile.steps.contains_key(&StepName::Reinstall),
            "reinstall requires recipe schema version 2"
        );
    }
    for (step, command) in &profile.steps {
        if matches!(
            step,
            StepName::InterruptInstall
                | StepName::RecoverInstall
                | StepName::InterruptUpgrade
                | StepName::RecoverUpgrade
        ) {
            ensure!(
                rules.schema_version >= 3,
                "interruption steps require recipe schema version 3"
            );
        }
        if matches!(
            step,
            StepName::InterruptInstall | StepName::InterruptUpgrade
        ) {
            ensure!(
                !command.env.contains_key("THESEUS_INTERRUPT_BARRIER")
                    && !command
                        .pass_env
                        .iter()
                        .any(|name| name == "THESEUS_INTERRUPT_BARRIER"),
                "THESEUS_INTERRUPT_BARRIER is reserved for interruption"
            );
        }
    }
    for command in profile.steps.values() {
        validate_command(
            rules.private_daemon,
            &command.script,
            command.timeout_seconds,
            &command.env,
            &command.pass_env,
        )?;
    }
    Ok(())
}

fn validate_check_checkpoint(
    rules: &RecipeRules<'_>,
    name: &ProfileName,
    ids: &mut BTreeSet<String>,
    check: &Check,
) -> Result<()> {
    ensure!(
        !check.id.trim().is_empty() && ids.insert(check.id.clone()),
        "duplicate/empty check ID in {name}: {}",
        check.id
    );
    if rules.schema_version == 1 {
        ensure!(
            check.checkpoint != Checkpoint::Reinstalled
                && !matches!(check.expectation, Expectation::Unchanged { .. }),
            "reinstalled/unchanged requires recipe schema version 2"
        );
    }
    if matches!(
        check.checkpoint,
        Checkpoint::Interrupted | Checkpoint::Recovered
    ) {
        ensure!(
            rules.schema_version >= 3,
            "interruption checkpoints require recipe schema version 3"
        );
        ensure!(
            rules.scenarios.is_some_and(|scenarios| scenarios
                .iter()
                .any(|scenario| { crate::model::checkpoint_applies(*scenario, check.checkpoint) })),
            "interruption checkpoint requires a declared interrupted scenario"
        );
    }
    if check.checkpoint == Checkpoint::Reinstalled {
        ensure!(
            rules
                .scenarios
                .is_some_and(|scenarios| scenarios.contains(&ScenarioKind::Reinstall)),
            "reinstalled requires a recipe that must declare reinstall"
        );
    }
    if matches!(check.expectation, Expectation::Unchanged { .. }) {
        ensure!(
            matches!(
                check.checkpoint,
                Checkpoint::Reinstalled
                    | Checkpoint::Interrupted
                    | Checkpoint::Recovered
                    | Checkpoint::Downgraded
                    | Checkpoint::DowngradeRejected
                    | Checkpoint::RolledBack
            ),
            "unchanged requires checkpoint reinstalled, interrupted, recovered, downgraded or downgrade_rejected"
        );
    }
    Ok(())
}

fn validate_check_expectation(rules: &RecipeRules<'_>, check: &mut Check) -> Result<()> {
    match &mut check.expectation {
        Expectation::McpStdio { probe } => {
            ensure!(
                rules.schema_version >= 8,
                "mcp_stdio requires recipe schema version 8"
            );
            probe.validate()?;
            if rules.private_daemon {
                validate_daemon_env(&probe.env, &[])?;
            }
        }
        Expectation::JsonCommand {
            script,
            timeout_seconds,
            env,
            pass_env,
            expected_exit,
            max_stdout_bytes,
            assertions,
        } => {
            ensure!(
                rules.schema_version >= 7,
                "json_command requires recipe schema version 7"
            );
            validate_command(
                rules.private_daemon,
                script,
                *timeout_seconds,
                env,
                pass_env,
            )?;
            validate_exit(*expected_exit)?;
            super::validate_json_assertions(assertions, *max_stdout_bytes)?;
        }
        Expectation::Command {
            script,
            timeout_seconds,
            env,
            pass_env,
            expected_exit,
            ..
        } => {
            validate_command(
                rules.private_daemon,
                script,
                *timeout_seconds,
                env,
                pass_env,
            )?;
            validate_exit(*expected_exit)?;
        }
        Expectation::Executable {
            name,
            resolved_path,
            args,
            timeout_seconds,
            env,
            pass_env,
            expected_exit,
            ..
        } => {
            ensure!(
                !name.is_empty()
                    && !name.contains('/')
                    && !name.contains('\0')
                    && !name.chars().any(char::is_whitespace),
                "executable name must be a single command name"
            );
            *resolved_path = normalize_container_path(resolved_path)?;
            ensure!(
                !args.iter().any(|arg| arg.contains('\0')),
                "executable argument contains NUL"
            );
            validate_command(
                rules.private_daemon,
                "executable",
                *timeout_seconds,
                env,
                pass_env,
            )?;
            validate_exit(*expected_exit)?;
        }
        Expectation::Absent { path }
        | Expectation::Present { path, .. }
        | Expectation::Preserved { path }
        | Expectation::Unchanged { path }
        | Expectation::Changed { path } => {
            *path = normalize_container_path(path)?;
            ensure!(
                rules.observe.iter().any(|root| contained(path, root)),
                "check {} is outside observed roots",
                check.id
            );
        }
    }
    if matches!(check.expectation, Expectation::Preserved { .. }) {
        ensure!(
            matches!(
                check.checkpoint,
                Checkpoint::TargetInstalled
                    | Checkpoint::Uninstalled
                    | Checkpoint::Reinstalled
                    | Checkpoint::Interrupted
                    | Checkpoint::Recovered
                    | Checkpoint::Downgraded
                    | Checkpoint::DowngradeRejected
            ),
            "preserved requires a checkpoint after configuration"
        );
    }
    Ok(())
}
fn validate_exit(status: i32) -> Result<()> {
    ensure!(
        (0..=255).contains(&status),
        "expected_exit must be between 0 and 255"
    );
    Ok(())
}
/// Docker contexts override DOCKER_HOST. Never redirect a private guest via
/// a command's public environment or a value forwarded from the controller.
pub(crate) fn validate_daemon_env(
    env: &std::collections::BTreeMap<String, String>,
    pass: &[String],
) -> Result<()> {
    ensure!(
        !env.contains_key("DOCKER_CONTEXT")
            && env
                .get("DOCKER_HOST")
                .is_none_or(|host| host == GUEST_DOCKER_HOST)
            && !pass
                .iter()
                .any(|key| matches!(key.as_str(), "DOCKER_HOST" | "DOCKER_CONTEXT")),
        "DOCKER_HOST and DOCKER_CONTEXT cannot override the private Docker daemon"
    );
    Ok(())
}

fn validate_command(
    private_daemon: bool,
    script: &str,
    timeout: u64,
    env: &std::collections::BTreeMap<String, String>,
    pass: &[String],
) -> Result<()> {
    ensure!(
        !script.trim().is_empty() && !script.contains('\0'),
        "script cannot be empty or contain NUL"
    );
    ensure!(
        (1..=MAX_TIMEOUT_SECONDS).contains(&timeout),
        "timeout must be between 1 and {MAX_TIMEOUT_SECONDS} seconds"
    );
    if private_daemon {
        validate_daemon_env(env, pass)?;
    }
    let mut seen = BTreeSet::new();
    for name in env.keys().chain(pass) {
        ensure!(valid_env_name(name), "invalid environment name {name}");
        ensure!(
            seen.insert(name),
            "duplicate/conflicting environment name {name}"
        );
    }
    ensure!(
        !env.values().any(|v| v.contains('\0')),
        "environment value contains NUL"
    );
    Ok(())
}
pub(crate) fn valid_env_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
/// Normalize absolute container paths component-wise; traversal is always rejected.
pub fn normalize_container_path(path: &str) -> Result<String> {
    ensure!(
        path.starts_with('/') && !path.contains('\0'),
        "container path must be absolute and NUL-free: {path:?}"
    );
    let mut components = Vec::new();
    for component in path.split('/') {
        match component {
            "" | "." => {}
            ".." => bail!("path traversal is forbidden: {path}"),
            value => components.push(value),
        }
    }
    Ok(format!("/{}", components.join("/")))
}
pub(crate) fn contained(path: &str, root: &str) -> bool {
    path == root
        || path
            .strip_prefix(root)
            .is_some_and(|suffix| suffix.starts_with('/'))
}
fn resolve_artifact(project: &Path, relative: &Path) -> Result<PathBuf> {
    ensure!(
        !relative.as_os_str().is_empty()
            && !relative.is_absolute()
            && !relative
                .components()
                .any(|c| matches!(c, Component::ParentDir)),
        "artifact must be a project-relative path without traversal"
    );
    let path = project
        .join(relative)
        .canonicalize()
        .with_context(|| format!("resolve artifact {}", relative.display()))?;
    ensure!(
        path.starts_with(project),
        "artifact escapes the project root"
    );
    validate_tree(&path, project, &mut BTreeSet::new())?;
    Ok(path)
}
fn validate_tree(path: &Path, project: &Path, ancestors: &mut BTreeSet<PathBuf>) -> Result<()> {
    let resolved = path
        .canonicalize()
        .with_context(|| format!("resolve artifact entry {}", path.display()))?;
    ensure!(
        resolved.starts_with(project),
        "artifact symlink escapes the project: {}",
        path.display()
    );
    let metadata = fs::metadata(&resolved)?;
    ensure!(
        metadata.is_file() || metadata.is_dir(),
        "artifact contains unsupported special file: {}",
        path.display()
    );
    if metadata.is_dir() {
        ensure!(
            ancestors.insert(resolved.clone()),
            "artifact contains a directory symlink cycle"
        );
        for entry in fs::read_dir(&resolved)? {
            validate_tree(&entry?.path(), project, ancestors)?;
        }
        ancestors.remove(&resolved);
    }
    Ok(())
}
