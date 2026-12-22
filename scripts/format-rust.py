#!/usr/bin/env python3
"""Add blank lines only at Rust item boundaries, then run stable rustfmt.

Usage: python3 scripts/format-rust.py [--check]
No third-party dependencies. Generated .nsh workspaces are excluded.
"""

from __future__ import annotations

import argparse
import difflib
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
ITEM = re.compile(
    r"^(?:pub(?:\([^)]*\))?\s+)?"
    r"(?:(?:async|unsafe|default)\s+)*"
    r"(?P<kind>use|mod|fn|struct|enum|impl|trait|type|const|static|extern|union|macro_rules)\b"
)


def mask_literals(source: str) -> str:
    """Hide comments/literals without changing offsets or line boundaries."""
    result = list(source)
    i = 0
    while i < len(source):
        end = i
        if source.startswith("//", i):
            end = source.find("\n", i)
            if end < 0:
                end = len(source)
        elif source.startswith("/*", i):
            end, nesting = i + 2, 1
            while end < len(source) and nesting:
                if source.startswith("/*", end):
                    nesting += 1
                    end += 2
                elif source.startswith("*/", end):
                    nesting -= 1
                    end += 2
                else:
                    end += 1
        else:
            raw = re.match(r'(?:br|cr|r)(\#*)"', source[i:])
            if raw and (i == 0 or not (source[i - 1].isalnum() or source[i - 1] == "_")):
                closing = '"' + raw.group(1)
                found = source.find(closing, i + raw.end())
                end = len(source) if found < 0 else found + len(closing)
            elif source[i] == '"':
                end = i + 1
                while end < len(source):
                    if source[end] == "\\":
                        end += 2
                    elif source[end] == '"':
                        end += 1
                        break
                    else:
                        end += 1
            elif source[i] == "'":
                # A lifetime is not a character literal.
                char = re.match(r"'(?:\\(?:u\{[^}]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'", source[i:])
                if char:
                    end = i + char.end()
        if end > i:
            for index in range(i, min(end, len(source))):
                if source[index] not in "\r\n":
                    result[index] = " "
            i = end
        else:
            i += 1
    return "".join(result)


def item_spacing(source: str) -> str:
    """Separate file/module/impl/trait items, not statements or attributes."""
    masked = mask_literals(source)
    lines = source.splitlines(keepends=True)
    masked_lines = masked.splitlines(keepends=True)
    scopes = ["items"]
    parents = []
    bracket_depth = 0
    paren_depth = 0
    boundary = 0
    offset = 0
    pending = None
    previous = None
    insertions = set()
    for number, (line, hidden) in enumerate(zip(lines, masked_lines)):
        eligible = scopes[-1] == "items" and bracket_depth == 0 and paren_depth == 0
        stripped = hidden.strip()
        if eligible:
            match = ITEM.match(stripped)
            if match:
                kind = match.group("kind")
                start = pending if pending is not None else number
                if previous is not None:
                    same_group = kind == previous and kind in ("use", "mod", "extern")
                    if not same_group and start > 0 and lines[start - 1].strip():
                        insertions.add(start)
                previous = kind
                pending = None
            elif line.lstrip().startswith(("///", "/**", "//")) and not line.lstrip().startswith("//!"):
                if pending is None:
                    pending = number
            elif stripped.startswith("#") and not stripped.startswith("#!"):
                if pending is None:
                    pending = number
            elif stripped:
                pending = None
        for local, char in enumerate(hidden):
            at = offset + local
            if char == "[":
                bracket_depth += 1
            elif char == "]":
                bracket_depth -= 1
            elif char == "(":
                paren_depth += 1
            elif char == ")":
                paren_depth -= 1
            elif char == "{" and bracket_depth == 0:
                header = masked[boundary:at].strip()
                is_items = bool(re.search(r"\b(?:impl|trait|mod)\b", header)) and not re.search(r"\bfn\b", header)
                parents.append((previous, pending, boundary))
                scopes.append("items" if is_items else "body")
                boundary = at + 1
                pending = None
                previous = None
            elif char == "}" and bracket_depth == 0:
                if len(scopes) > 1:
                    scopes.pop()
                    previous, pending, old_boundary = parents.pop()
                else:
                    previous, pending = "body", None
                boundary = at + 1
            elif char == ";" and bracket_depth == 0:
                boundary = at + 1
        offset += len(hidden)
    return "".join(("\n" if number in insertions else "") + line for number, line in enumerate(lines))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Check without modifying files")
    args = parser.parse_args()
    files = [ROOT / "build.rs"]
    for directory in (ROOT / "src", ROOT / "tests"):
        files.extend(sorted(directory.rglob("*.rs")))
    failed = False
    for path in files:
        before = path.read_text()
        after = item_spacing(before)
        if before == after:
            continue
        if args.check:
            failed = True
            print("".join(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=str(path.relative_to(ROOT)), tofile="expected item spacing")))
        else:
            path.write_text(after)
    # Explicit rustup entry also works when `cargo` is a direct toolchain binary.
    command = ["rustup", "run", "stable", "cargo", "fmt", "--all"]
    if args.check:
        command.extend(["--", "--check"])
    try:
        formatted = subprocess.run(command, cwd=ROOT, timeout=60)
    except subprocess.TimeoutExpired:
        print("rustfmt exceeded 60 seconds", file=sys.stderr)
        return 124
    return 1 if failed else formatted.returncode


if __name__ == "__main__":
    raise SystemExit(main())
