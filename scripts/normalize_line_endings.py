from __future__ import annotations

import argparse
from pathlib import Path


def normalize(path: Path) -> None:
    if not path.is_file():
        raise FileNotFoundError(path)
    if path.is_symlink():
        raise ValueError(f"Refusing to edit symlink: {path}")

    data = path.read_bytes()
    if b"\0" in data:
        raise ValueError(f"Refusing to edit binary file: {path}")

    count = data.count(b"\r\n")
    if count:
        path.write_bytes(data.replace(b"\r\n", b"\n"))
    print(f"{path}: converted {count} CRLF line ending(s) to LF")


def main() -> None:
    parser = argparse.ArgumentParser(description="Convert CRLF line endings to LF.")
    parser.add_argument("paths", nargs="+", type=Path, help="text files to normalize")
    args = parser.parse_args()
    for path in args.paths:
        normalize(path)


if __name__ == "__main__":
    main()
