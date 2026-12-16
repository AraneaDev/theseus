"""Read-only qualification of a Theseus release. No tag or release API writes."""
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib

NATIVE = (
    "Record native toolchain and runner identity",
    "Build trusted native application fixture",
    "Ordinary inherited stdio qualification (required)",
    "Native workspace all-target clippy",
    "Portable owned guest script bytes and preparation boundaries",
    "Verify production and test native feature boundaries",
    "Precompile native diagnostic executables (required)",
    "Full native application and explicit terminal acceptance",
    "Source-pinned integration and manager manifest (required)",
    "Native manager fixture and exact cases (required)",
    "Optimized native workspace build",
    "Package and test native download",
    "Upload tested download",
)
UNIX = ("Early Unix resize and key controls (required)",
        "Early Unix CLI and terminal diagnostics (required)")
REQUIRED = {
    "host-package (ubuntu-24.04)": NATIVE + UNIX + ("Workspace formatting",),
    "host-package (macos-15)": NATIVE + UNIX,
    "host-package (windows-2025)": NATIVE + (
        "Diagnose Windows pipe identities",
        "Early Windows legacy controls (required)",
        "Early Windows CLI and terminal diagnostics (required)",
        "Early Windows close MODEL (required)",
    ),
    "docker (all eight required suites)": (
        "Initialize total budget and all eight failure receipts",
        "Prepare image and trusted native targets within total budget",
        "Real Docker acceptance (all eight required)",
    ),
    "docker sidecar": (
        "Pull the guest, daemon and loaded images",
        "Real private daemon",
        "Nothing left on the runner's daemon",
    ),
}


def successful(records, name):
    matches = [r for r in records if r["name"] == name]
    if len(matches) != 1 or matches[0]["status"] != "completed" or matches[0]["conclusion"] != "success":
        raise ValueError(f"Missing, duplicate or unsuccessful check: {name}")
    return matches[0]


def qualify(jobs, pulls, repo, sha, run_id, attempt):
    # A matrix aggregate cannot prove that all three entries actually ran.
    for name, steps in REQUIRED.items():
        job = successful(jobs, name)
        if (job["head_sha"], job["run_id"], job["run_attempt"]) != (sha, run_id, attempt):
            raise ValueError(f"Wrong source or CI attempt: {name}")
        for step in steps:
            successful(job["steps"], step)
    candidates = [
        pr for pr in pulls
        if pr["merged_at"] and pr["merge_commit_sha"] == sha
        and pr["base"]["ref"] == "main" and pr["head"]["repo"]["full_name"] == repo
        and pr["head"]["ref"] == "release-please--branches--main--components--theseus"
        and any(label["name"] == "autorelease: pending" for label in pr["labels"])
    ]
    if len(candidates) != 1:
        raise ValueError("Expected one pending release PR merged at the accepted commit")
    return int(candidates[0]["number"])


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def main():
    env = os.environ
    sha = env["GITHUB_SHA"]
    if (env["GITHUB_EVENT_NAME"] != "push" or env["GITHUB_REF"] != "refs/heads/main"
            or output("git", "rev-parse", "HEAD") != sha):
        raise ValueError("Expected the exact main push checkout")
    manifest = ".release-please-manifest.json"
    previous = json.loads(output("git", "show", f"HEAD^1:{manifest}"))["."]
    version = json.loads(Path(manifest).read_text())["."]
    if previous == version:
        print("No version change on this commit")
        return
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) or (
            tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"] != version):
        raise ValueError("Invalid or inconsistent release version")

    repo = env["GITHUB_REPOSITORY"]
    run_id, attempt = int(env["GITHUB_RUN_ID"]), int(env["GITHUB_RUN_ATTEMPT"])
    jobs = json.loads(output("gh", "api",
        f"repos/{repo}/actions/runs/{run_id}/attempts/{attempt}/jobs?per_page=100"))
    if jobs["total_count"] != len(jobs["jobs"]):
        raise ValueError("Incomplete job inventory")
    pulls = json.loads(output("gh", "api", f"repos/{repo}/commits/{sha}/pulls"))
    pr = qualify(jobs["jobs"], pulls, repo, sha, run_id, attempt)
    with open(env["GITHUB_OUTPUT"], "a") as out:
        print(f"sha={sha}\ntag=v{version}\npr={pr}", file=out)


if __name__ == "__main__":
    main()
