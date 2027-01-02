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
    """Keep the caller's vendor logins without nesting the agent inside the invoking session.

    A remote session's BROWSER can point at the installed Farhelm. Drop even an empty value (R-PN7QM).
    """
    return {
        key: value
        for key, value in environment.items()
        if key not in (*OUTER_SESSION_MARKERS, "TMUX", "TMUX_PANE", "BROWSER") and not key.startswith("FARHELM_")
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


# How long the recorder lets one case run, in seconds, before it kills the case. The test's own step limits (in
# `crates/farhelm/tests/e2e/real_agent_capture/drift/`) should all fire first, because each of them names the step
# that stalled and prints the screen, while this outer limit only reports that the recorder timed out. So each budget
# is the sum of the case's worst-case step waits, rounded up with about a tenth more for supervisor startup and private
# fixture cleanup. A step that gains a wait can push its case past its budget: recount the case when that happens.
#
# The waits counted, from `drift/mod.rs` unless named: an attach 30 s, `ready` START_LIMIT 90 s, typing a prompt 20 s,
# and TURN_LIMIT 180 s for each wait for a turn, a reply or a settled session. A startup is attach and `ready`, 120 s;
# a turn is typing, the turn and its reply, 200 s, plus a settle wait of 180 s where the case has one.
#
# The default covers the largest cases without an entry: a tracked base case (a startup, a turn and a settle, then Stop,
# Restart, a startup and the recall turn) about 820 s, `persistent_hooks` (a consented turn, then the outside run's two
# untracked turns) about 875 s, and `permission_modes` outside Antigravity about 890 s. The categories that launch once
# per catalog entry (`model_selection`, `reasoning_effort`) have no fixed sum; each launch is a startup bounded by that
# category's own shorter limit, and none comes near this.
DEFAULT_CASE_BUDGET = 1000

# Categories whose cases outgrow the default for every harness they cover, with the worst harness's sum.
CATEGORY_BUDGETS = {
    # Allow a fresh handshake and a Restart handshake, each with a turn and a wait for its result.
    "acp_base": 1200,
    # The host's prerequisites (30 s), the helm's start, its connection to the supervisor and its stop (90 s each), two
    # startups with a 90 s attach, two prompts (30 s each) and two replies (180 s each) take up to 900 s before the
    # launches themselves and cleanup.
    "claude_direct": 1200,
    # Two startups, four turn waits (first start, command heartbeat and both replies), three writes and a steer
    # acknowledgement take up to 1020 s before cleanup.
    "codex_direct": 1200,
    # Two sessions. Allow each a startup, three turn waits (start, handoff, finish), input writes and cleanup.
    "acp_mid_turn_prompt": 1800,
    # Claude: the startup and seed, its startup capture, then one `/clear` rotation: a settle, the command's two
    # COMMAND_LIMIT (60 s) phases, the wait for the new conversation, a seed and its settle, Restart and the recall,
    # about 1500 s. Antigravity needs about 1320 s. The harnesses with more steps have their own entries.
    "conversation_rotation": 1680,
    # The startup, the seed turn and its settle, the native phase (a turn, two settles and the NATIVE_LIMIT witness
    # wait), and the shell-out phase (typing, CHILD_LIMIT 240 s, the reply, a settle and VERDICT_LIMIT 30 s), about
    # 1890 s for a harness that runs the child with its shell tool.
    "subagent_rejection": 2100,
    # Goose: a seed, a named recall, a seed and a named Restart recall, each with its startup, and a settle after each
    # seed, about 1640 s.
    "named_conversation": 1800,
    # A fresh start with its turn and a settle, a Restart, and a named start with its turn, about 1080 s.
    "initial_prompt": 1200,
    # The startup, three waits for an idle session and two turns, then the queued prompt's running-and-holding wait,
    # QUEUE_LIMIT, the second reply and a last idle wait, about 1220 s.
    "prompt_delivery": 1380,
    # Claude: two approved commands (each a submit, the dialog, working and idle waits), the overlays, the idle checks
    # and the untrusted workspace check, about 1450 s.
    "screen_status": 1620,
    # Claude: a startup capture, a Restart before the prompt with another startup and capture, the turn, its reports,
    # then the hooks-off session, about 960 s.
    "capture_timing_hooks": 1080,
}

# Single cases that outgrow their category's budget.
CASE_BUDGETS = {
    # The tracked base session (about 820 s), then the process-tree probe in a second supervisor: the private server's
    # start and two readiness checks (DAEMON_LIMIT 60 s each), two probe sessions (each an attach, the trust prompt,
    # `ready`, shell mode, typing and CHAIN_LIMIT 30 s, about 280 s) and the server's teardown (a stop and up to three
    # SCOPE_GONE_LIMIT 10 s waits), about 1650 s. Keep `CASE_BUDGET` in `drift/base.rs` equal to this: the private
    # server's scope gets what remains of it, so the server outlives a case the recorder killed by seconds at most.
    ("base", "codex"): 1800,
    # Three rotations (`/new`, `/resume`, `/fork`), each a settle, the command's two phases, another settle and a
    # Restart with its startup and recall, plus the fresh conversation's seed, the session picker and the return to the
    # first conversation, and the fork's notice, seed and copied composer, about 3390 s (OMP about 3330 s).
    ("conversation_rotation", "pi"): 3720,
    ("conversation_rotation", "omp"): 3720,
    # Two rotations (`/new` and `/clear`), each a settle, the command's two phases, a seed and its settle, and a Restart
    # with its startup and recall, about 2320 s.
    ("conversation_rotation", "codex"): 2580,
    ("conversation_rotation", "muse"): 2580,
    # Grok Build: one rotation as above, about 1410 s. Then the return inside one process: a settle, `/new`'s two phases
    # and its 5 s check, a seed and its settle, typing `/resume` and its COMMAND_LIMIT wait, a seed and its settle, and
    # a Restart with its startup and recall, about 2880 s.
    ("conversation_rotation", "grok"): 3120,
    # Antigravity's fixed list of modes: YOLO (a startup, 120 s), then two custom modes, each a startup, a turn, a
    # settle and a Restart with its startup (620 s), about 1360 s. The other harnesses' modes need at most about 890 s.
    ("permission_modes", "antigravity"): 1500,
}


def case_budget(category: str, name: str) -> int:
    """The recorder timeout for one case: its own entry, else its category's, else the default."""
    return CASE_BUDGETS.get((category, name), CATEGORY_BUDGETS.get(category, DEFAULT_CASE_BUDGET))


def recorded_case(binary: Path, test: str, name: str, env: dict[str, str], budget: int) -> Result:
    """Run an exact case directly after one build, and retain its structured outcome with the recorder's files."""
    with tempfile.TemporaryDirectory(prefix="fh-drift-") as private:
        path = Path(private) / "verdict.json"
        command = [
            sys.executable, "-B", str(ROOT / "scripts/record-test-run.py"),
            "--kind", "development",
            "--selection", f"real {name} harness drift",
            "--concurrency", "one test, one libtest thread",
            # The case's whole run shares this budget (`case_budget`), cleanup included.
            "--timeout", str(budget),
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
    """Prepare each binary once and report its result under every selected harness name.

    Retain failures too. Retrying a shared updater for the second harness could change the binary after
    the runner recorded its version for the first.

    A drift case with no recipe is reported as a failed upgrade rather than silently tested on whatever is installed:
    adding a harness to the suite means deciding how it gets upgraded too. SIGINT or SIGTERM during an upgrade ends the
    run with 128 + the signal, as a cancelled case does, once the updater's scope is gone (`harness_upgrades.run_updater`);
    an updater's scope that cannot be confirmed stopped ends it with 1 before any further installer, probe or case runs.
    """
    upgrades = {}
    by_binary: dict[str, harness_upgrades.Upgrade] = {}
    for name in names:
        recipe = harness_upgrades.RECIPES.get(name)
        if recipe is None:
            result = harness_upgrades.Upgrade("failed", "unknown", "unknown", "no recipe in scripts/harness_upgrades.py")
        elif recipe.binary in by_binary:
            result = by_binary[recipe.binary]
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
        if recipe is not None:
            by_binary[recipe.binary] = result
        upgrades[name] = result
        print(harness_upgrades.describe(name, result), flush=True)
    return upgrades


def summarize(results: dict[CaseKey, Result], explicit: bool, upgrades: dict[str, harness_upgrades.Upgrade]) -> int:
    """Group verdicts while keeping unknown coverage separate from success.

    Each line names the version the case ran against, since a verdict is only meaningful for that version. A failed
    upgrade fails the run even when its case passed: the pass is real, but for a release users no longer get.
    """
    print(f"{'Verdict':<14}  {'Category':<22}  {'Harness':<16}  {'Version':<34}  Detail")
    for verdict, title in LABELS.items():
        for (category, name), result in results.items():
            if result.verdict == verdict:
                detail = result.detail.splitlines()[0]
                evidence = f"  ({result.evidence})" if result.evidence is not None else ""
                tested = upgrades[name].after if name in upgrades else "unknown"
                print(f"{title:<14}  {category:<22}  {name:<16}  {tested:<34}  {detail}{evidence}")
    stale = [name for name, result in upgrades.items() if result.status == "failed"]
    if stale:
        print(f"UPGRADE FAILED for {', '.join(stale)}. See the installed versions above.")
    return int(bool(stale) or any(
        result.verdict == "failed" or (explicit and result.verdict == "could_not_run")
        for result in results.values()
    ))


def main(argv: list[str] | None = None) -> int:
    """Dispatch the isolated proof first. Otherwise build and list once, upgrade the selected
    harnesses and keep going after each individual verdict.
    """
    if argv is None:
        argv = sys.argv[1:]
    # The ordinary runner keeps vendor logins and probes installed CLIs even with --no-upgrade.
    # Parse the proof separately so no drift option can opt it into that setup (or vice versa).
    proof_help = "Run the isolated Claude host experiment with --claude-host-proof [--scripted-only]."
    if "--claude-host-proof" in argv or "--scripted-only" in argv:
        proof = argparse.ArgumentParser(description=proof_help, allow_abbrev=False)
        proof.add_argument("--claude-host-proof", action="store_true", required=True)
        proof.add_argument("--scripted-only", action="store_true", help="use only the scripted peer, without Claude")
        options = proof.parse_args(argv)
        # The fixture owns recording and teardown. Keep its signal handling and exit status, including 77.
        command = [sys.executable, "-I", "-B", str(ROOT / "scripts/claude-host-proof/run.py")]
        if options.scripted_only:
            command.append("--scripted-only")
        os.execv(sys.executable, command)

    parser = argparse.ArgumentParser(description=__doc__, epilog=proof_help)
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
            results[key] = recorded_case(
                binary, cases[key], f"{category}/{name}", env, case_budget(category, name)
            )
        except OSError as error:
            results[key] = Result("failed", str(error))
    return summarize(results, bool(options.harness), upgrades)


if __name__ == "__main__":
    raise SystemExit(main())
