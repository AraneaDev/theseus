use super::*;
use std::fmt::{self, Write};
pub(super) fn record(r: Record<'_>, out: &mut dyn Write) -> fmt::Result {
    match r {
        Record::TerminalError(s) | Record::Text(s) => out.write_str(s),
        Record::Skipped(s) => write!(out, "Skipped: {s}"),
        Record::Check(c) => check(c, out),
        Record::Stage(s) => write!(out, "{}: {}", s.name, s.outcome),
        Record::Restart(p) => write!(
            out,
            "Restart: {} running={}",
            p.container_id, p.running_verified
        ),
        Record::ExpectedFailure(p) => write!(
            out,
            "Expected failure: exit={} matched={} marker={:?}",
            p.expected_exit, p.stdout_matched, p.stdout_contains
        ),
        Record::DeclaredRefusal(c, p) => write!(
            out,
            "Declared refusal: actual={} expected={} matched={} marker={:?}",
            Known(c.exit_status),
            p.expected_exit,
            p.stdout_matched,
            p.stdout_contains
        ),
        Record::Interruption(p) => write!(
            out,
            "Interruption {:?}: readiness={} stopped={}",
            p.mechanism, p.readiness_verified, p.stopped_verified
        ),
        Record::Barrier(c) => write!(
            out,
            "Barrier not reached: ordinary completion exit {}",
            Known(c.exit_status)
        ),
        Record::Finding(f) => match &f.path {
            Some(path) => write!(out, "Review {} {path}: {}", f.kind, f.message),
            None => write!(out, "Review {}: {}", f.kind, f.message),
        },
        Record::Teardown(t) => match t {
            TeardownStatus::Pending => out.write_str("Teardown: pending"),
            TeardownStatus::Complete => out.write_str("Teardown: complete"),
            TeardownStatus::Failed { reason } => write!(out, "Teardown: failed, {reason}"),
        },
        Record::IncompleteObservation(s) => write!(out, "{}: {}", s.root, Seen(&s.completeness)),
        Record::Observation(s, true) => {
            let count = s.entries.len();
            write!(
                out,
                "Observation {}: {} ({count} {})",
                s.root,
                Seen(&s.completeness),
                if count == 1 { "entry" } else { "entries" }
            )
        }
        Record::Observation(s, false) => {
            write!(out, "Observation {}: {}", s.root, Seen(&s.completeness))
        }
        Record::Entry(_, e) => {
            headline(r, out)?;
            e.sha256
                .as_ref()
                .map_or(Ok(()), |hash| write!(out, "\nsha256 {hash}"))
        }
        Record::Change(_, d) => {
            headline(r, out)?;
            for (side, entry) in [("before:", &d.before), ("after: ", &d.after)] {
                write!(out, "\n{side} ")?;
                match entry {
                    Some(e) => {
                        facts(e, out)?;
                        if let Some(hash) = &e.sha256 {
                            write!(out, "  sha256 {hash}")?;
                        }
                    }
                    None => out.write_str("none")?,
                }
            }
            Ok(())
        }
        Record::Command(c) => write!(
            out,
            "{} {}: {}\nargv: {:?}\nUID:GID {}:{} account home={} cwd={}\nenv: {:?}\nforwarded env (values hidden): {:?}\nUTC {} | {}ms | exit {} | timeout={} cancelled={}\nstdout: {}\nstderr: {}\nerror: {}\nskipped: {}",
            c.id,
            c.phase,
            c.outcome,
            c.argv,
            c.identity.uid,
            c.identity.gid,
            c.identity.home,
            c.workdir,
            c.environment,
            c.forwarded_environment,
            c.started_at,
            c.duration_ms,
            Known(c.exit_status),
            c.timed_out,
            c.cancelled,
            Known(c.stdout.as_ref().map(Stored)),
            Known(c.stderr.as_ref().map(Stored)),
            Known(c.error.as_ref()),
            Known(c.skip_reason.as_ref())
        ),
        Record::Log(c, s, l) => write!(out, "{} {s}: {}", c.id, Stored(l)),
        Record::Cell(c, m) => {
            let path = m
                .scopes
                .iter()
                .find(|s| s.id == c.scope_id)
                .map_or("<unknown scope>", |s| s.path.as_str());
            write!(
                out,
                "{} vs {} | {} | {} | {}\nScope {}: {} | {:?}",
                c.variant_id,
                m.baseline,
                c.profile,
                c.scenario,
                c.stage,
                c.scope_id,
                path,
                c.comparison.status
            )
        }
        Record::Diagnostic(s) => write!(out, "Unknown / diagnostic: {s}"),
        Record::Source(s) => write!(
            out,
            "{}: {} | run {}\nImage: {}\nImage ID: {}\nRecipe digest: {}",
            s.variant_id,
            s.outcome,
            s.run_id.as_deref().unwrap_or("<pending>"),
            s.image.as_deref().unwrap_or("<pending>"),
            s.image_id.as_deref().unwrap_or("<pending>"),
            s.recipe_digest.as_deref().unwrap_or("<pending>")
        ),
        Record::Plugin(p) => write!(
            out,
            "Plugin {} | scope: {} | {} -> {}\nClient version: {} | client artifact: {}\nProof boundary: declared container observations; manual hook rehearsal, no authentication/model invocation or real client hook dispatch.\nCheckpoint contracts: {:?}",
            p.id,
            p.scope.as_str(),
            p.base_version,
            p.target_version,
            p.client_version,
            p.client_artifact,
            p.checkpoints
        ),
        Record::Artifact(a) => {
            let count = a.files.len();
            let files = if count == 1 { "file" } else { "files" };
            write!(out, "Artifact {}: {} ({count} {files})", a.name, a.sha256)?;
            for file in &a.files {
                write!(
                    out,
                    "\n{}  {} B  sha256 {}",
                    file.path, file.size, file.sha256
                )?;
            }
            Ok(())
        }
        Record::Mcp(p) => write!(
            out,
            "MCP {} | {:?} | scope: {} | alias: {}\nClient version: {} | client artifact: {}\nClient claim: {}\nProof boundary: native registration/health and independent typed stdio discovery are separate observations; no authentication, model invocation or tool execution. Whole-container teardown is authoritative containment.\nCheckpoint contracts: {:?}",
            p.adapter,
            p.delivery,
            p.scope,
            p.client_alias,
            p.client_version,
            p.client_artifact,
            match p.client_claim {
                crate::recipe::McpClientClaim::ConfigurationOnly =>
                    "configuration only; native activation not exposed/tested",
                crate::recipe::McpClientClaim::NativeHealth =>
                    "native health; target alias/source only",
            },
            p.checkpoints
        ),
        Record::SourcePath(root, path) => {
            out.write_str("Source logs/commands: theseus report ")?;
            shell_path(out, root, Some(path))
        }
        Record::Cleanup(root) => {
            out.write_str("Recovery: theseus cleanup ")?;
            shell_path(out, root, None)
        }
        Record::Json(root) => {
            out.write_str("Complete evidence: theseus comparison ")?;
            shell_path(out, root, None)?;
            out.write_str(" --json")
        }
    }
}
/// The one-line form for a list: a file's facts without its hash.
pub(super) fn headline(r: Record<'_>, out: &mut dyn Write) -> fmt::Result {
    match r {
        Record::Entry(path, e) => {
            write!(out, "{path}  ")?;
            facts(e, out)
        }
        Record::Change(label, d) => {
            let kind = match d.kind {
                ChangeKind::Added => "added",
                ChangeKind::Removed => "removed",
                ChangeKind::Modified => "modified",
            };
            write!(out, "{label} {kind}  {}", d.path)?;
            if let Some(e) = d.after.as_ref().or(d.before.as_ref()) {
                out.write_str("  ")?;
                facts(e, out)?;
            }
            Ok(())
        }
        _ => record(r, out),
    }
}
/// Kind, mode, owner, size and link target, as `ls` would order them.
fn facts(e: &FileEntry, out: &mut dyn Write) -> fmt::Result {
    write!(
        out,
        "{}  {:04o}  {}:{}  {} B",
        e.kind, e.mode, e.uid, e.gid, e.size
    )?;
    e.link_target
        .as_ref()
        .map_or(Ok(()), |target| write!(out, "  -> {target}"))
}
/// A value that a record may lack.
struct Known<T>(Option<T>);
impl<T: fmt::Display> fmt::Display for Known<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Some(value) => value.fmt(f),
            None => f.write_str("none"),
        }
    }
}
struct Seen<'a>(&'a ObservationStatus);
impl fmt::Display for Seen<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            ObservationStatus::Complete => f.write_str("complete"),
            ObservationStatus::Missing => f.write_str("missing"),
            ObservationStatus::Incomplete { reason } => write!(f, "incomplete, {reason}"),
        }
    }
}
struct Stored<'a>(&'a LogReference);
impl fmt::Display for Stored<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(log) = self;
        write!(
            f,
            "{} ({} bytes, truncated={})",
            log.path, log.bytes, log.truncated
        )
    }
}
fn check(c: &CheckResult, out: &mut dyn Write) -> fmt::Result {
    write!(out, "{} {}: {}", c.id, c.outcome, c.message)?;
    if let Some(p) = &c.command_expectation {
        write!(
            out,
            "\nReader/runtime expectation: exit={} matched={} marker={:?}",
            p.expected_exit, p.stdout_matched, p.stdout_contains
        )?;
        if let Some(e) = &p.executable {
            write!(out, "; {} -> {} {:?}", e.name, e.resolved_path, e.args)?;
        }
    }
    if c.json_required {
        write!(out, "\nJSON proof:")?;
        if let Some(proof) = &c.json_expectation {
            write!(
                out,
                " exit={}/{} complete={} utf8={} cap={} parse={:?} verified={}\nAssertions: {:?}\nObservations: {:?}",
                Known(proof.observed_exit),
                proof.expected_exit,
                proof.complete,
                proof.utf8,
                proof.max_stdout_bytes,
                proof.parse_status,
                proof.verified_pass(),
                proof.assertions,
                proof.observations
            )?;
            if let Some(diagnostic) = &proof.diagnostic {
                write!(out, "\n{diagnostic}")?;
            }
        } else {
            write!(out, " unavailable")?;
        }
    }
    if c.mcp_required {
        if let Some(p) = &c.mcp {
            write!(
                out,
                "\nMCP protocol: {} | complete={} capture_complete={} verified={}\nShutdown: {:?} | stdout bytes={} notifications={}",
                p.probe.protocol.version(),
                p.protocol_complete,
                p.stdout_complete,
                p.verified_pass(),
                p.shutdown,
                p.stdout_bytes,
                p.notification_count
            )?;
            // Render facts from retained received responses, including mismatches.
            // Expected identity/inventory must never substitute for observations.
            for line in &p.response_lines {
                if let Ok(frame) = crate::strict_json::parse(line) {
                    let result = &frame["result"];
                    let identity = match p.probe.protocol {
                        crate::mcp::McpProtocol::Modern20260728 => {
                            result.pointer("/_meta/io.modelcontextprotocol~1serverInfo")
                        }
                        crate::mcp::McpProtocol::Legacy20251125 => result.get("serverInfo"),
                    };
                    if let Some(identity) = identity {
                        write!(
                            out,
                            "\nObserved server: name={:?} version={:?}",
                            observed_text(&identity["name"], 256),
                            observed_text(&identity["version"], 256)
                        )?;
                    }
                    if let Some(tools) = result["tools"].as_array() {
                        write!(out, "\nObserved tools:")?;
                        for tool in tools {
                            write!(out, " {:?}", observed_text(&tool["name"], 128))?;
                        }
                        if tools.is_empty() {
                            write!(out, " <empty>")?;
                        }
                    }
                }
            }
            if let Some(issue) = &p.issue {
                write!(out, "\nMCP issue {:?}: {}", issue.kind, issue.message)?;
            }
        } else {
            write!(out, "\nMCP proof: unavailable")?;
        }
    }
    if let Some(p) = &c.path {
        write!(out, "\nScope: {p}")?;
    }
    if let Some(b) = &c.backup {
        write!(out, " source {} stored {}", b.source_path, b.stored_path)?;
    }
    if let Some(c) = &c.comparison {
        write!(out, "\nComparison: {} -> {}", c.before_stage, c.after_stage)?;
    }
    Ok(())
}
fn observed_text(value: &serde_json::Value, limit: usize) -> String {
    value
        .as_str()
        .map(|s| Record::Text(s).summary(limit))
        .unwrap_or_else(|| "<non-string>".into())
}
// Stream host-shell quoting before projection; source paths can be large stored fields.
fn shell_path(out: &mut dyn Write, root: &Path, relative: Option<&str>) -> fmt::Result {
    let root = root.to_string_lossy();
    let chars = || {
        root.chars().chain(
            relative
                .into_iter()
                .flat_map(|r| std::iter::once('/').chain(r.chars())),
        )
    };
    let bare = (!root.is_empty() || relative.is_some())
        && chars().all(|c| c.is_ascii_alphanumeric() || "/_-.".contains(c));
    if !bare {
        out.write_char('\'')?;
    }
    for c in chars() {
        if c == '\'' {
            #[cfg(unix)]
            out.write_str("'\"'\"'")?;
            // Windows recovery commands target PowerShell single-quoted arguments.
            #[cfg(windows)]
            out.write_str("''")?;
        } else {
            out.write_char(c)?;
        }
    }
    if !bare {
        out.write_char('\'')?;
    }
    Ok(())
}
