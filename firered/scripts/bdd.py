#!/usr/bin/env python3
"""Gherkin BDD runner for open-pokefirered — Python stdlib only.

Modeled on open-pokered's scripts/bdd.py. Acceptance specs live as .feature
files under firered/scripts/features/ (English or zh-CN Gherkin keywords).
Step definitions live in firered/scripts/bdd_steps.py on top of the shared
SaveBuilder / scenarios / playthrough primitives.

Usage:
    python3 scripts/bdd.py [--list] [--only SUBSTR] [--dir DIR]
"""

import argparse
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

DEFAULT_DIR = ROOT / "scripts" / "features"

KEYWORDS = [
    ("Scenario Outline", None),
    ("Examples", None),
    ("Background", None),
    ("Feature", "feature"), ("功能", "feature"),
    ("Scenario", "scenario"), ("场景", "scenario"),
    ("Given", "given"), ("假如", "given"), ("假设", "given"),
    ("When", "when"), ("当", "when"),
    ("Then", "then"), ("那么", "then"),
    ("And", "and"), ("而且", "and"), ("并且", "and"),
    ("But", "but"), ("但是", "but"),
]


class Step:
    def __init__(self, kind: str, text: str, file: str, line: int):
        self.kind, self.text, self.file, self.line = kind, text, file, line

    def __str__(self) -> str:
        return f"{self.kind.capitalize()} {self.text}"


class ScenarioSpec:
    def __init__(self, name: str, file: str):
        self.name = name
        self.file = file
        self.steps: list[Step] = []

    def label(self) -> str:
        return f"{self.file} :: {self.name}"


def parse_feature(path: Path):
    feature = None
    scenarios: list[ScenarioSpec] = []
    cur: ScenarioSpec | None = None
    last_kind: str | None = None

    for lineno, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        for kw, kind in KEYWORDS:
            if not line.startswith(kw):
                continue
            rest = line[len(kw):].lstrip("：: ")
            if kind is None:
                raise SystemExit(f"{path}:{lineno}: unsupported Gherkin construct '{kw}'")
            if kind in ("feature", "scenario"):
                if not rest:
                    raise SystemExit(f"{path}:{lineno}: empty {kw} title")
                if kind == "feature":
                    feature = rest
                else:
                    cur = ScenarioSpec(rest, path.name)
                    scenarios.append(cur)
                last_kind = None
            else:
                if cur is None:
                    raise SystemExit(f"{path}:{lineno}: step outside a Scenario")
                if kind in ("and", "but"):
                    if last_kind is None:
                        raise SystemExit(f"{path}:{lineno}: '{kw}' with no previous Given/When/Then")
                    kind = last_kind
                if not rest:
                    raise SystemExit(f"{path}:{lineno}: empty step text")
                cur.steps.append(Step(kind, rest, path.name, lineno))
                last_kind = kind
            break
        else:
            if cur is None or not cur.steps:
                continue
            raise SystemExit(f"{path}:{lineno}: cannot parse line: {line!r}")

    if not scenarios:
        raise SystemExit(f"{path}: no scenarios found")
    return feature, scenarios


def run_scenario(sc: ScenarioSpec, bdd_steps) -> tuple[bool, str | None]:
    ctx = bdd_steps.Context()
    t0 = time.monotonic()
    try:
        print(f"== {sc.label()}", flush=True)
        for step in sc.steps:
            fn, kwargs = bdd_steps.match(step)
            print(f"    {step}", flush=True)
            fn(ctx, **kwargs)
        print(f"   PASS ({time.monotonic() - t0:.1f}s)", flush=True)
        return True, None
    except Exception as exc:
        print(f"   FAIL ({time.monotonic() - t0:.1f}s): {type(exc).__name__}: {exc}", flush=True)
        return False, f"{sc.label()}: {type(exc).__name__}: {exc}"
    finally:
        ctx.close()


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--dir", default=str(DEFAULT_DIR), help="directory of .feature files")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--only", default=None, help="substring filter on scenario label/name")
    args = ap.parse_args()

    import bdd_steps  # noqa: PLC0415

    feats = sorted(Path(args.dir).glob("*.feature"))
    if not feats:
        print(f"no .feature files under {args.dir}", file=sys.stderr)
        return 1

    all_scenarios: list[ScenarioSpec] = []
    for f in feats:
        _, scs = parse_feature(f)
        all_scenarios.extend(scs)

    if args.list:
        for sc in all_scenarios:
            print(sc.label())
        return 0

    picked = [sc for sc in all_scenarios if args.only is None or args.only in sc.label()]
    if not picked:
        print("no scenarios selected", file=sys.stderr)
        return 1

    fails = []
    for sc in picked:
        ok, detail = run_scenario(sc, bdd_steps)
        if not ok and detail:
            fails.append(detail)
    n = len(picked)
    print(
        f"BDD {n - len(fails)}/{n} SCENARIOS PASS"
        + (f" (failed: {len(fails)})" if fails else ""),
        flush=True,
    )
    return 1 if fails else 0


if __name__ == "__main__":
    raise SystemExit(main())
