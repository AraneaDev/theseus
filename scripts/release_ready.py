"""Read-only precondition for opening the next Release Please PR."""
import json
import os
from pathlib import Path

from release_gate import output


def can_prepare(repo, version):
    # A tag can exist before the release is public. Wait for publication.
    latest = output("gh", "api", f"repos/{repo}/releases/latest", "--jq", ".tag_name")
    return latest == f"v{version}"


if __name__ == "__main__":
    version = json.loads(Path(".release-please-manifest.json").read_bytes())["."]
    if can_prepare(os.environ["GITHUB_REPOSITORY"], version):
        with open(os.environ["GITHUB_OUTPUT"], "a") as out:
            print("ready=true", file=out)
    else:
        print(f"Waiting for v{version} to be the latest published release.")
