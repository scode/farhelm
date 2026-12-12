#!/usr/bin/env python3
"""Upgrade the installed agent CLIs, then run the opt-in real-agent drift cases, one recorded case at a time."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
from typing import NamedTuple

from agent_screen_host import OUTER_SESSION_MARKERS
import harness_upgrades

ROOT = Path(__file__).resolve().parents[1]
CASE_PATTERN = re.compile(r"real_agent_capture::drift::([a-z][a-z0-9_]*)::drift_([a-z][a-z0-9_-]*): test")
CaseKey = tuple[str, str]
VERDICT_ENV = "FARHELM_DRIFT_VERDICT_FILE"
EVIDENCE_PREFIX = "test-run evidence: "
LABELS = {"passed": "PASSED", "could_not_run": "COULD NOT RUN", "failed": "FAILED"}
# Grok's release line can name two versions, e.g. "grok 2.0.15 (..., public 1.0.106) [unified]".
# Only the leading version identifies the CLI. A plain update leaves the user's channel alone.
REQUIRED_VERSIONS = {
    "grok": (re.compile(r"(?:grok )?2\.[0-9]+\.[0-9]+(?:\s|$)"), "Grok Build 2.x"),
}


class Result(NamedTuple):
    """A terminal verdict and its private test evidence, if the recorder started."""

    verdict: str
    detail: str
    evidence: Path | None = None


def child_environment(environment: dict[str, str]) -> dict[str, str]:
    """Keep the caller's vendor logins without nesting the agent inside the invoking session."""
    return {
        key: value
        for key, value in environment.items()
        if key not in (*OUTER_SESSION_MARKERS, "TMUX", "TMUX_PANE") and not key.startswith("FARHELM_")
    }


def build_binary(env: dict[str, str]) -> Path:
    """Use Cargo's artifact record to locate the e2e test binary, including custom target directories."""
    built = subprocess.run(
        ["cargo", "test", "--locked", "--no-run", "-p", "farhelm", "--test", "e2e", "--message-format=json-render-diagnostics"],
        cwd=ROOT,
        env=env,
        text=True,
        stdout=subprocess.PIPE,
        check=True,
    )
    binaries = set()
    for line in built.stdout.splitlines():
        if not line.startswith("{"):
            continue
        item = json.loads(line)
        if (
            item.get("reason") == "compiler-artifact"
            and item["target"]["name"] == "e2e"
            and "test" in item["target"]["kind"]
            and item["executable"]
        ):
            binaries.add(Path(item["executable"]))
    if len(binaries) != 1:
        raise RuntimeError("Cargo did not report one executable e2e test artifact")
    return binaries.pop()


def discover(binary: Path, env: dict[str, str]) -> dict[CaseKey, str]:
    """Use the ignored Rust entry points as the inventory of categories and their harnesses."""
    listing = subprocess.run(
        [str(binary), "--ignored", "--list"], cwd=ROOT, env=env, text=True, stdout=subprocess.PIPE, check=True
    )
    cases = {}
    for line in listing.stdout.splitlines():
        if match := CASE_PATTERN.fullmatch(line):
            cases[(match[1], match[2])] = line.removesuffix(": test")
    if not cases:
        raise RuntimeError("No ignored harness drift cases were found. The real-agent e2e suite requires Linux.")
    return dict(sorted(cases.items()))


def recorder_manifest(evidence: Path | None) -> dict:
    """The recorder's finalized outcome distinguishes cancellation from a test ending with the same code."""
    if evidence is not None:
        try:
            manifest = json.loads((evidence / "manifest.json").read_text())
            if type(manifest["schema_version"]) is int and manifest["schema_version"] == 1:
                return manifest
        except (OSError, ValueError, TypeError, KeyError):
            pass
    return {}


def read_verdict(path: Path, exit_code: int, manifest: dict | None = None, *, cancelled: bool = False) -> Result | None:
    """Keep a case's own verdict on cancellation, and leave an interrupted case without a verdict unclassified."""
    try:
        payload = json.loads(path.read_text())
        verdict, detail = payload["verdict"], payload["detail"]
        if verdict not in LABELS or not isinstance(detail, str) or not detail.strip():
            raise ValueError("unknown or incomplete test verdict")
    except (OSError, ValueError, TypeError, KeyError):
        if cancelled:
            return None
        # Timeouts and spawn failures can end the recorder before libtest can write a verdict.
        if manifest is not None:
            if manifest.get("outcome") == "timed_out":
                return Result("failed", "recorder timed out before the test wrote a verdict")
            recorder = manifest.get("recorder")
            error = recorder.get("error") if isinstance(recorder, dict) else None
            if isinstance(error, str) and error.strip():
                return Result("failed", f"recorder failed before the test wrote a verdict: {error}")
        return Result("failed", f"test exited {exit_code} without a readable drift verdict")
    if not cancelled and exit_code != 0 and verdict != "failed":
        return Result("failed", f"test reported {LABELS[verdict]} but its recorder exited {exit_code}")
    return Result(verdict, detail)


def recorded_case(binary: Path, test: str, name: str, env: dict[str, str]) -> Result:
    """Run an exact case directly after one build, and retain its structured outcome with the recorder's files."""
    with tempfile.TemporaryDirectory(prefix="fh-drift-") as private:
        path = Path(private) / "verdict.json"
        command = [
            sys.executable, "-B", str(ROOT / "scripts/record-test-run.py"),
            "--kind", "development",
            "--selection", f"real {name} harness drift",
            "--concurrency", "one test, one libtest thread",
            # One harness's whole category shares this budget: a base case's two turns and both composer startups, or
            # a model selection case's launches one after another, plus private fixture cleanup.
            "--timeout", "720",
            "--keep-farhelm-env", VERDICT_ENV,
            "--", str(binary), "--ignored", "--exact", test, "--test-threads", "1", "--nocapture",
        ]
        evidence = None
        recorder = None
        interrupted = None

        def forward_signal(signum, _frame):
            """Let the recorder stop and reap its test process group before this runner exits."""
            nonlocal interrupted
            interrupted = interrupted or signum
            if recorder is not None:
                recorder.send_signal(signum)

        previous = {
            signum: signal.signal(signum, forward_signal) for signum in (signal.SIGINT, signal.SIGTERM)
        }
        try:
            with subprocess.Popen(
                command, cwd=ROOT, env={**env, VERDICT_ENV: str(path)}, stderr=subprocess.PIPE, text=True, errors="replace",
            ) as recorder:
                # A runner-only cancellation can arrive while Popen is handing ownership to us.
                if interrupted is not None:
                    recorder.send_signal(interrupted)
                assert recorder.stderr is not None
                for line in recorder.stderr:
                    sys.stderr.write(line)
                    # The recorder announces its own directory before it starts the test subprocess.
                    if evidence is None and line.startswith(EVIDENCE_PREFIX):
                        candidate = Path(line.removeprefix(EVIDENCE_PREFIX).strip())
                        if candidate.is_absolute() and (candidate / "manifest.json").is_file():
                            evidence = candidate
                exit_code = recorder.wait()
            manifest = recorder_manifest(evidence)
            outcome = manifest.get("outcome")
            cancelled = outcome == "interrupted" or (
                outcome in (None, "running") and interrupted is not None and exit_code in (128 + interrupted, -interrupted)
            )
            result = read_verdict(path, exit_code, manifest, cancelled=cancelled)
            if evidence is not None and result is not None:
                try:
                    (evidence / "drift-verdict.json").write_text(
                        json.dumps({"verdict": result.verdict, "detail": result.detail}, indent=2) + "\n"
                    )
                except OSError as error:
                    detail = f"could not retain the drift verdict: {error}"
                    if not cancelled:
                        return Result("failed", detail, evidence)
                    print(detail, file=sys.stderr)
            if cancelled:
                status = 128 - exit_code if exit_code < 0 else exit_code
                raise SystemExit(status or 1)
            assert result is not None
            if evidence is None:
                return Result("failed", f"recorder did not retain evidence: {result.detail}")
            return result._replace(evidence=evidence)
        finally:
            for signum, handler in previous.items():
                signal.signal(signum, handler)
            # A simultaneous spawn or recorder error must still end the suite after cancellation.
            if interrupted is not None:
                raise SystemExit(128 + interrupted)


def prepare(names: list[str], env: dict[str, str], upgrade: bool) -> dict[str, harness_upgrades.Upgrade]:
    """Upgrade (or only probe) each selected harness before any case runs, so every case tests the latest release.

    A drift case with no recipe is reported as a failed upgrade rather than silently tested on whatever is installed:
    adding a harness to the suite means deciding how it gets upgraded too. SIGINT or SIGTERM during an upgrade ends the
    run with 128 + the signal, as a cancelled case does, once the updater's scope is gone (`harness_upgrades.run_updater`);
    an updater's scope that cannot be confirmed stopped ends it with 1 before any further installer, probe or case runs.
    """
    upgrades = {}
    for name in names:
        recipe = harness_upgrades.RECIPES.get(name)
        if recipe is None:
            result = harness_upgrades.Upgrade("failed", "unknown", "unknown", "no recipe in scripts/harness_upgrades.py")
        elif upgrade:
            try:
                result = harness_upgrades.upgrade(recipe, env)
            except harness_upgrades.Cancelled as cancelled:
                print(f"upgrade of {name} cancelled; no case ran", flush=True)
                raise SystemExit(128 + cancelled.signum) from None
            except harness_upgrades.ContainmentLost as lost:
                print(f"UPGRADE FAILED {name}: {lost}; stopping before anything else runs", flush=True)
                raise SystemExit(1) from None
        else:
            result = harness_upgrades.probe(recipe, env)
        upgrades[name] = result
        print(harness_upgrades.describe(name, result), flush=True)
    return upgrades


def summarize(results: dict[CaseKey, Result], explicit: bool, upgrades: dict[str, harness_upgrades.Upgrade]) -> int:
    """Group verdicts while keeping unknown coverage separate from success.

    Each line names the version the case ran against, since a verdict is only meaningful for that version. A failed
    upgrade fails the run even when its case passed: the pass is real, but for a release users no longer get.
    """
    print(f"{'Verdict':<14}  {'Category':<22}  {'Harness':<13}  {'Version':<34}  Detail")
    for verdict, title in LABELS.items():
        for (category, name), result in results.items():
            if result.verdict == verdict:
                detail = result.detail.splitlines()[0]
                evidence = f"  ({result.evidence})" if result.evidence is not None else ""
                tested = upgrades[name].after if name in upgrades else "unknown"
                print(f"{title:<14}  {category:<22}  {name:<13}  {tested:<34}  {detail}{evidence}")
    stale = [name for name, result in upgrades.items() if result.status == "failed"]
    if stale:
        print(f"UPGRADE FAILED for {', '.join(stale)}. See the installed versions above.")
    return int(bool(stale) or any(
        result.verdict == "failed" or (explicit and result.verdict == "could_not_run")
        for result in results.values()
    ))


def main(argv: list[str] | None = None) -> int:
    """Build and list once, upgrade the selected harnesses, then keep going after each individual verdict."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--harness", action="append", default=[], metavar="NAME")
    parser.add_argument(
        "--category", action="append", default=[], metavar="NAME",
        help="select a drift category, or all. By default runs base and lists all",
    )
    parser.add_argument("--list", action="store_true", help="build and list the ignored cases without launching agents")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument(
        "--no-upgrade", action="store_true", help="test the installed versions, e.g. to reproduce a failure on them",
    )
    modes.add_argument("--upgrade-only", action="store_true", help="upgrade the selected harnesses and run no case")
    options = parser.parse_args(argv)
    env = child_environment(dict(os.environ))
    if options.upgrade_only:
        # Upgrading needs no test binary, so skip the build and select from the recipes instead of discovered cases.
        if options.category:
            parser.error("--category cannot be used with --upgrade-only")
        if options.list:
            parser.error("--list cannot be used with --upgrade-only")
        unknown = sorted(set(options.harness) - harness_upgrades.RECIPES.keys())
        if unknown:
            parser.error(f"unknown harness: {', '.join(unknown)} (choose from {', '.join(harness_upgrades.RECIPES)})")
        upgrades = prepare(list(dict.fromkeys(options.harness or harness_upgrades.RECIPES)), env, upgrade=True)
        return int(any(result.status == "failed" for result in upgrades.values()))
    try:
        binary = build_binary(env)
        cases = discover(binary, env)
    except (RuntimeError, OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"harness drift: {error}", file=sys.stderr)
        return 1
    categories = sorted({category for category, _ in cases})
    requested = options.category or (["all"] if options.list else ["base"])
    unknown = sorted(set(requested) - set(categories) - {"all"})
    if unknown:
        parser.error(f"unknown category: {', '.join(unknown)} (choose from {', '.join(categories)}, or all)")
    selected_categories = categories if "all" in requested else list(dict.fromkeys(requested))
    available = sorted({name for category, name in cases if category in selected_categories})
    unknown = sorted(set(options.harness) - {name for _, name in cases})
    if unknown:
        parser.error(f"unknown harness: {', '.join(unknown)} (choose from {', '.join(available)})")
    missing = sorted(set(options.harness) - set(available))
    if missing:
        parser.error(
            f"no case for {', '.join(missing)} in the selected categories "
            f"(available harnesses: {', '.join(available)})"
        )
    selected = [
        (category, name)
        for category in selected_categories
        for name in dict.fromkeys(options.harness or available)
        if (category, name) in cases
    ]
    if not selected:
        parser.error(
            f"no cases match the selected categories and harnesses (available harnesses: {', '.join(available)})"
        )
    if options.list:
        print("\n".join(f"{category}/{name}" for category, name in selected))
        return 0
    names = list(dict.fromkeys(name for _, name in selected))
    upgrades = prepare(names, env, upgrade=not options.no_upgrade)
    results = {}
    for category, name in selected:
        key = (category, name)
        # Consult the final probe, including on --no-upgrade. A case would spend turns even when the
        # installed CLI cannot exercise the integration under test.
        if requirement := REQUIRED_VERSIONS.get(name):
            version, label = requirement
            if not version.match(upgrades[name].after):
                results[key] = Result("could_not_run", f"requires {label}")
                continue
        try:
            results[key] = recorded_case(binary, cases[key], f"{category}/{name}", env)
        except OSError as error:
            results[key] = Result("failed", str(error))
    return summarize(results, bool(options.harness), upgrades)


if __name__ == "__main__":
    raise SystemExit(main())
