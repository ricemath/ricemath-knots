#!/usr/bin/env python3
"""Check that each wheel contains the root licence texts in dist-info/licenses."""

import sys
import zipfile
from pathlib import Path

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Normalize line endings for cross-platform licence comparison."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: Path, root: Path | None = None) -> None:
    """Check all wheels in folder for matching root licence files."""
    if root is None:
        root = Path.cwd()
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        message = f"wheel licence check: no .whl files in {folder}"
        raise SystemExit(message)
    expected = {}
    for filename in LICENCES:
        path = root / filename
        if not path.is_file():
            message = f"wheel licence check: missing repository-root file {filename}"
            raise SystemExit(message)
        expected[filename] = normalized(path.read_bytes())
    for wheel_path in wheels:
        try:
            with zipfile.ZipFile(wheel_path) as wheel:
                names = wheel.namelist()
                for filename, contents in expected.items():
                    found = [
                        name
                        for name in names
                        if name.endswith(f".dist-info/licenses/{filename}")
                        and len(name.split("/")) >= 3
                        and name.split("/")[-3].endswith(".dist-info")
                        and name.split("/")[-2] == "licenses"
                    ]
                    if len(found) != 1:
                        message = (
                            f"wheel licence check: {wheel_path.name} must contain one "
                            f"*.dist-info/licenses/{filename}; found {found}"
                        )
                        raise SystemExit(message)
                    if normalized(wheel.read(found[0])) != contents:
                        message = (
                            f"wheel licence check: {wheel_path.name} has different {filename} text"
                        )
                        raise SystemExit(message)
        except zipfile.BadZipFile as error:
            message = f"wheel licence check: invalid wheel {wheel_path}: {error}"
            raise SystemExit(message) from error
    print(f"wheel licence check: {len(wheels)} wheel(s) contain matching licence files")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        usage = f"usage: {Path(sys.argv[0]).name} FOLDER"
        raise SystemExit(usage)
    check(Path(sys.argv[1]))
