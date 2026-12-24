"""Offline gate tests. No credentials, writes to GitHub or workflow dispatches."""
import hashlib
import json
import re
import tomllib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import release_gate as gate
import release_ready
import validate


ROOT = Path(__file__).resolve().parents[1]


class ReleaseSource(unittest.TestCase):
    def test_workspace_release_versions_agree(self):
        version = json.loads((ROOT / ".release-please-manifest.json").read_bytes())["."]
        root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
        lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
        for member in [".", *root["workspace"]["members"]]:
            with self.subTest(member=member):
                path = ROOT / member / "Cargo.toml"
                package = tomllib.loads(path.read_text(encoding="utf-8"))["package"]
                self.assertEqual(package["version"], version)
                versions = [p["version"] for p in lock["package"]
                            if p["name"] == package["name"] and "source" not in p]
                self.assertEqual(versions, [version])
        notes = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        self.assertEqual(re.findall(r"^## \[([^\]]+)\]", notes, re.MULTILINE)[:1], [version])

    def test_vendored_crossterm_matches_recorded_overlay(self):
        root = ROOT / "vendor/crossterm"
        manifest = json.loads((root / "THESEUS-PROVENANCE.json").read_bytes())
        upstream = manifest["upstream_files"]
        self.assertLessEqual(manifest["modified_files"].keys(), upstream.keys())
        self.assertTrue(manifest["added_files"].keys().isdisjoint(upstream))
        expected = upstream | manifest["modified_files"] | manifest["added_files"]
        paths = {}
        for path in root.rglob("*"):
            self.assertFalse(path.is_symlink(), path)
            key = path.relative_to(root).as_posix()
            if path.is_file() and key not in {"THESEUS-PATCH.md", "THESEUS-PROVENANCE.json"}:
                paths[key] = path
        self.assertEqual(set(paths), set(expected))
        for name, path in paths.items():
            with self.subTest(name=name):
                self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), expected[name])


class ReleasePreparation(unittest.TestCase):
    def test_waits_until_the_manifest_version_is_published(self):
        for latest, ready in [("v2.0.0", False), ("v2.0.1", True), ("v2.0.2", False)]:
            with self.subTest(latest=latest), patch.object(
                    release_ready, "output", return_value=latest) as api:
                self.assertEqual(release_ready.can_prepare("owner/repo", "2.0.1"), ready)
                api.assert_called_once_with("gh", "api", "repos/owner/repo/releases/latest",
                                            "--jq", ".tag_name")

    def test_missing_or_unreadable_release_never_authorizes_a_pr(self):
        with patch.object(release_ready, "output", return_value=""):
            self.assertFalse(release_ready.can_prepare("owner/repo", "2.0.1"))
        with patch.object(release_ready, "output", side_effect=OSError("offline")):
            self.assertRaises(OSError, release_ready.can_prepare, "owner/repo", "2.0.1")


class ReleaseGate(unittest.TestCase):
    def setUp(self):
        self.ok = dict(status="completed", conclusion="success")
        self.jobs = [
            dict(name=name, head_sha="abc", run_id=7, run_attempt=2,
                 steps=[dict(name=step, **self.ok) for step in steps], **self.ok)
            for name, steps in gate.REQUIRED.items()
        ]
        self.pr = dict(number=37, merged_at="today", merge_commit_sha="abc",
                       base=dict(ref="main"), labels=[dict(name="autorelease: pending")],
                       head=dict(repo=dict(full_name="owner/repo"),
                                 ref="release-please--branches--main--components--theseus"))

    def check(self):
        return gate.qualify(self.jobs, [self.pr], "owner/repo", "abc", 7, 2)

    def test_publication_outputs_only_for_the_checked_main_push(self):
        with tempfile.TemporaryDirectory() as root:
            out = Path(root) / "outputs"
            env = dict(GITHUB_EVENT_NAME="push", GITHUB_REF="refs/heads/main", GITHUB_SHA="abc",
                       GITHUB_REPOSITORY="owner/repo", GITHUB_RUN_ID="7", GITHUB_RUN_ATTEMPT="2",
                       GITHUB_OUTPUT=str(out))
            replies = ["abc", '{".":"1.0.0"}',
                       json.dumps(dict(total_count=len(self.jobs), jobs=self.jobs)),
                       json.dumps([self.pr])]
            for change in (dict(GITHUB_EVENT_NAME="pull_request"), dict(GITHUB_SHA="old"),
                           dict(GITHUB_REF="refs/heads/another"), dict(GITHUB_RUN_ATTEMPT="3")):
                with patch.dict(gate.os.environ, env | change), patch.object(gate, "output", side_effect=replies), \
                        patch.object(Path, "read_text", side_effect=['{".":"1.0.1"}', '[package]\nversion="1.0.1"']):
                    self.assertRaises(ValueError, gate.main)
                    self.assertFalse(out.exists())
            with patch.dict(gate.os.environ, env), patch.object(gate, "output", side_effect=replies), \
                    patch.object(Path, "read_text", side_effect=['{".":"1.0.1"}', '[package]\nversion="1.0.1"']):
                gate.main()
            self.assertEqual(out.read_text(), "sha=abc\ntag=v1.0.1\npr=37\n")

    def test_exact_release(self):
        self.assertEqual(set(gate.REQUIRED), {
            "host-package (ubuntu-24.04)", "host-package (macos-15)",
            "host-package (windows-2025)", "docker sidecar",
            "docker (all eight required suites)",
        })
        self.assertEqual(self.check(), 37)

    def test_sidecar_requires_named_execution(self):
        cases = validate.CASE_INVENTORY["sidecar"]
        name = "real_private_daemon_runs_containers_for_the_guest_and_leaves_nothing"
        self.assertIn(name, cases)
        summary = "test result: ok. 1 passed; 0 failed; 0 ignored;"
        passed = f"test {name} ... ok\n{summary}"
        self.assertTrue(validate.test_execution(passed, cases)["test_execution_verified"])
        for log in ("test result: ok. 0 passed; 0 failed; 0 ignored;",
                    f"test unrelated ... ok\n{summary}",
                    f"test {name} ... ignored\n{summary}", passed + "\n" + passed):
            with self.subTest(log=log):
                self.assertFalse(validate.test_execution(log, cases)["test_execution_verified"])

    def test_each_job_and_required_step_must_run_successfully(self):
        for job in self.jobs:
            for record in [job, *job["steps"]]:
                for conclusion in ("skipped", "failure", "cancelled", None):
                    with self.subTest(name=record["name"], conclusion=conclusion), \
                            patch.dict(record, conclusion=conclusion):
                        self.assertRaises(ValueError, self.check)
                with patch.dict(record, name="unrelated"):
                    self.assertRaises(ValueError, self.check)

    def test_stale_ambiguous_and_partial_results(self):
        for change in (dict(head_sha="old"), dict(run_id=6), dict(run_attempt=1),
                       dict(status="in_progress"), dict(steps=[])):
            with patch.dict(self.jobs[0], change):
                self.assertRaises(ValueError, self.check)
        self.jobs.append(self.jobs[0])
        self.assertRaises(ValueError, self.check)

    def test_publication_accepts_downloads_from_an_earlier_attempt_of_the_run(self):
        workflow = (Path(__file__).resolve().parents[1] / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        upload = workflow.split("- name: Upload tested download\n", 1)[1].split("- name:", 1)[0]
        self.assertIn("name: download-${{ matrix.host }}\n", upload)
        # A rerun host job replaces its own download, so each host has one.
        self.assertIn("overwrite: true\n", upload)
        publish = workflow.split("\n  publish:\n", 1)[1]
        self.assertIn("pattern: download-*\n", publish)

    def test_unrelated_or_unmerged_release(self):
        for change in (dict(merge_commit_sha="old"), dict(merged_at=None), dict(labels=[]),
                       dict(base=dict(ref="other")), dict(head=dict(repo=dict(full_name="fork")))):
            with patch.dict(self.pr, change):
                self.assertRaises(ValueError, self.check)


if __name__ == "__main__":
    unittest.main()
