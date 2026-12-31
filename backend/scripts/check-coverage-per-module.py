#!/usr/bin/env python3
"""Per-module coverage gate for `cargo llvm-cov --json` output.

Fails (exit 1) if the workspace total or any module (one source file) is below
the minimum line or branch coverage. Branch coverage is only checked when the
report contains branches (stable Rust does not emit them).

Usage: check-coverage-per-module.py <llvm-cov.json> [--min 85]
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path


def percent(summary: dict) -> float | None:
    """Return covered/count as a percentage, or None when there is nothing to measure."""
    count = summary.get("count", 0)
    if count == 0:
        return None
    return 100.0 * summary.get("covered", 0) / count


def failures(name: str, summary: dict, minimum: float) -> list[str]:
    """Return a failure message per metric (lines, branches) below the minimum."""
    messages = []
    for metric in ("lines", "branches"):
        value = percent(summary.get(metric, {}))
        if value is not None and value < minimum:
            messages.append(f"{name}: {metric} {value:.2f}% < {minimum:.0f}%")
    return messages


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path)
    parser.add_argument("--min", type=float, default=85.0)
    args = parser.parse_args(argv)

    data = json.loads(args.report.read_text(encoding="utf-8"))["data"][0]
    total = data["totals"]
    if total.get("lines", {}).get("count", 0) == 0:
        print("notice: no instrumented code yet; coverage gate skipped.")
        return 0

    problems = failures("TOTAL", total, args.min)
    for entry in data["files"]:
        problems.extend(failures(entry["filename"], entry["summary"], args.min))

    for problem in problems:
        print(f"error: {problem}")
    if problems:
        return 1
    print(f"Coverage OK: every module >= {args.min:.0f}% (lines/branches).")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
