"""Pack the native CLI and smoke-test the exact archive before uploading it."""
import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

TARGETS = ("x86_64-unknown-linux-gnu", "aarch64-apple-darwin", "x86_64-pc-windows-msvc")
EXAMPLE = Path("examples/interrupted-rollback")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=TARGETS)
    parser.add_argument("--target-dir", type=Path, default=Path("target"))
    args = parser.parse_args()
    version = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    windows = args.target.endswith("windows-msvc")
    exe = "theseus.exe" if windows else "theseus"
    name = f"theseus-{version}-{args.target}"
    output = args.target_dir.resolve() / "downloads"
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        bundle = root / name
        bundle.mkdir()
        shutil.copy2(args.target_dir / "release" / exe, bundle / exe)
        # Exclude ignored run evidence and other local files from the download.
        files = subprocess.check_output(
            ["git", "ls-files", "-z", "--", "LICENSE", "README.md", EXAMPLE.as_posix()]
        ).decode().split("\0")
        for filename in filter(None, files):
            path = Path(filename)
            if path.is_symlink() or not path.is_file():
                raise ValueError(f"Expected a regular release file: {path}")
            (bundle / path).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, bundle / path)
        archive = Path(shutil.make_archive(
            str(output / name), "zip" if windows else "gztar", root, name
        ))
        unpacked = root / "unpacked"
        shutil.unpack_archive(archive, unpacked)
        cwd = unpacked / name
        cli = cwd / exe
        reported = subprocess.check_output([cli, "--version"], cwd=cwd, text=True).strip()
        if reported != f"theseus {version}":
            raise ValueError(f"Unexpected CLI version: {reported}")
        subprocess.run([cli, "--help"], cwd=cwd, check=True, stdout=subprocess.DEVNULL)
        for recipe in ("binary-only.toml", "restore-data.toml"):
            subprocess.run([cli, "validate", "--recipe", EXAMPLE / recipe], cwd=cwd, check=True)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    archive.with_name(archive.name + ".sha256").write_text(
        f"{digest}  {archive.name}\n", encoding="ascii", newline="\n"
    )
    print(f"{archive.name}  {digest}")


if __name__ == "__main__":
    main()
