#!/usr/bin/env python3
"""Keep the crates' layering: GUI off the helm, helm and supervisor unlinked, hosts standalone, GPUI in the app, no unwrap.

R-07KG1, R-9ET1B: everything the GUI knows about the helm arrives over the UI channel, a terminal stream or plain HTTP,
even in the desktop app, which runs the helm in its own process. The desktop binary that embeds the helm is the only
place both meet. A dependency edge from a GUI crate to the helm crate would let GUI code call helm internals and quietly
end the split that keeps a remote helm possible, so it is refused here rather than left to review.

Rules, over `cargo metadata --format-version 1 --locked --all-features` (so an optional dependency cannot hide an edge),
following normal and build dependencies transitively (dev-dependencies do not count; tests may stand up a helm):

- No crate under `crates/gui/` may reach `farhelm-helm` or `farhelm-supervisor`.
- `farhelm-helm` may not reach `farhelm-supervisor`, nor the supervisor the helm (R-8F135): the two meet over the wire,
  and what both need lives in `farhelm-proto` or `farhelm-common`. The helm's tests run a real supervisor through a
  dev-dependency, which is allowed.
- `farhelm-common` may not reach any other workspace member (R-MVW53): it is what the helm and the supervisor share, so
  an edge from it to either would bring back the link it exists to avoid.
- The host crates in `STANDALONE` (`terminal-host`, `agent-host`) may not reach any other workspace member (R-3P6FJ and
  R-M6VSZ): a running host outlives every release that started it, so it must not carry code that changes with Farhelm.
  Their tests may use other members through dev-dependencies (the agent host's tests compare its bytes with the
  terminal host's codec).
- No crate under `crates/gui/` other than the GPUI app crates in `GPUI_CRATES` may reach GPUI (`gpui-pre`) or GPUI Kit
  (`gpui-component`, `gpui-base`). The framework-free crates (grid model, input mapping, escape table, store and draft
  logic) stay testable without a window, and Kit stays behind the app crate's component layer.
- Every crate under `crates/gui/`, and the crates outside it that GUI code runs through (`ALSO_DENY_UNWRAP`: the
  desktop app's process and the helm client), denies clippy's `unwrap_used` and `expect_used` in its own
  `[lints.clippy]`, or inherits a `[workspace.lints.clippy]` table that does. Nearly all GUI code runs inside platform
  callbacks, where a panic aborts the app on macOS, so a crate that forgets the table is a crate where the rule
  silently stops.
  Only manifests are read: a crate-level `#![allow(clippy::unwrap_used)]` in source would still switch the rule off,
  and the review gate covers that.

The crates those rules name (`HELM`, `SUPERVISOR`, `COMMON`, `STANDALONE`) must stay workspace members: a rename or removal is reported
rather than letting the rules stop applying unnoticed.

`scripts/test-check-crate-layering.py` covers the rules with fixture metadata and manifests. Runs from any directory.
"""
from __future__ import annotations

import collections
import json
import pathlib
import subprocess
import sys
import tomllib

# The crates under crates/gui/ that ARE the GPUI app and may depend on GPUI and GPUI Kit. Everything else under
# crates/gui/ is framework-free. Adding a crate here is a layering decision; say why in its Cargo.toml.
GPUI_CRATES = {
    "farhelm-gui",
    # One deliberate violation of each GUI lint ban (scripts/check-gui-lints.py), so it needs the GPUI and Kit types.
    "farhelm-gui-lint-demo",
}
# Crates outside crates/gui/ that R-PYF94 holds to the same no-unwrap rule: the
# desktop binary, whose process runs the GPUI app, and the helm client, which GUI code calls from platform callbacks.
ALSO_DENY_UNWRAP = ("farhelm-desktop", "farhelm-helm-client")
# The crates outside crates/gui/ that the layering rules name: the helm and the supervisor, which GUI crates may not
# reach and which may not reach each other (R-8F135), and the crate they share, which reaches no workspace crate
# (R-MVW53).
HELM = "farhelm-helm"
SUPERVISOR = "farhelm-supervisor"
COMMON = "farhelm-common"
# The host programs, which run for as long as the program in them does and so outlive every Farhelm release: each
# depends on no other workspace crate (R-3P6FJ for the terminal host, R-M6VSZ for the agent host).
STANDALONE = ("terminal-host", "agent-host")
HELM_CRATES = {HELM, SUPERVISOR}
FRAMEWORK_CRATES = {"gpui-pre", "gpui-component", "gpui-base"}
DENIED_LINTS = ("unwrap_used", "expect_used")


def violations(metadata: dict, gui_dir: pathlib.Path) -> list[str]:
    """Every dependency violation in parsed `cargo metadata` output, as a sentence naming the offending chain.

    A rule for a named crate outside crates/gui/ applies only while that crate is a workspace member, so the fixtures
    of one rule need not spell out the others' crates; `missing_named_crates` is what keeps the real workspace from
    dropping one unnoticed.
    """
    packages = {p["id"]: p for p in metadata["packages"]}
    edges = {
        node["id"]: [
            dep["pkg"]
            for dep in node["deps"]
            if any(kind.get("kind") in (None, "build") for kind in dep.get("dep_kinds", [{"kind": None}]))
        ]
        for node in metadata["resolve"]["nodes"]
    }
    problems = []
    for member in gui_members(metadata, packages, gui_dir):
        name = packages[member]["name"]
        for target, chain in reachable(member, edges, packages).items():
            route = " -> ".join(chain)
            if target in HELM_CRATES:
                problems.append(f"{name} reaches {target} ({route}); GUI crates talk to the helm only over its API")
            elif target in FRAMEWORK_CRATES and name not in GPUI_CRATES:
                problems.append(
                    f"{name} reaches {target} ({route}); only the GPUI app crates may depend on GPUI or GPUI Kit"
                )
    members = {packages[m]["name"]: m for m in metadata["workspace_members"]}
    for source, target in ((HELM, SUPERVISOR), (SUPERVISOR, HELM)):
        if source in members:
            chain = reachable(members[source], edges, packages).get(target)
            if chain:
                problems.append(
                    f"{source} reaches {target} ({' -> '.join(chain)}); the helm and the supervisor meet over the "
                    "wire, and code both need lives in farhelm-proto or farhelm-common"
                )
    if COMMON in members:
        for target, chain in reachable(members[COMMON], edges, packages).items():
            if target in members:
                problems.append(
                    f"{COMMON} reaches {target} ({' -> '.join(chain)}); the shared crate depends on no other "
                    "workspace crate"
                )
    for host in STANDALONE:
        if host not in members:
            continue
        for target, chain in reachable(members[host], edges, packages).items():
            if target in members:
                problems.append(
                    f"{host} reaches {target} ({' -> '.join(chain)}); a host crate depends on no other workspace "
                    "crate, since a running host outlives every release"
                )
    return problems


def lint_violations(
    metadata: dict, gui_dir: pathlib.Path, workspace_manifest: dict, also: tuple[str, ...] = ALSO_DENY_UNWRAP
) -> list[str]:
    """Checked crates whose manifest does not deny `unwrap_used` and `expect_used`, directly or through the workspace.

    Checked means every crate under `gui_dir` plus the workspace members named in `also`. A name in `also` that is no
    longer a workspace member is a problem too, so renaming or removing one of those crates cannot drop it from the
    rule unnoticed.
    """
    packages = {p["id"]: p for p in metadata["packages"]}
    workspace_clippy = workspace_manifest.get("workspace", {}).get("lints", {}).get("clippy", {})
    problems = []
    by_name = {packages[m]["name"]: m for m in metadata["workspace_members"]}
    checked = gui_members(metadata, packages, gui_dir)
    for name in also:
        if name not in by_name:
            problems.append(f"{name} is not a workspace member; update ALSO_DENY_UNWRAP")
        elif by_name[name] not in checked:
            checked.append(by_name[name])
    for member in checked:
        manifest = tomllib.loads(pathlib.Path(packages[member]["manifest_path"]).read_text())
        lints = manifest.get("lints", {})
        clippy = workspace_clippy if lints.get("workspace") is True else lints.get("clippy", {})
        missing = [lint for lint in DENIED_LINTS if level(clippy.get(lint)) not in ("deny", "forbid")]
        if missing:
            problems.append(
                f"{packages[member]['name']} does not deny {', '.join(missing)} in [lints.clippy]; code that platform "
                "callbacks can reach (the GUI crates, the desktop app, the helm client) never unwraps or expects "
                "outside tests"
            )
    return problems


def level(setting) -> str | None:
    """A lint's level from a `[lints]` entry, which is either a string or a table with a `level` key."""
    return setting.get("level") if isinstance(setting, dict) else setting


def missing_named_crates(metadata: dict) -> list[str]:
    """The crates the layering rules name that are not workspace members, each as a problem sentence.

    `violations` skips a rule whose crate is absent so fixtures stay small; on the real workspace an absent crate means
    a rename or removal the constants did not follow, and the rule would silently stop applying.
    """
    packages = {p["id"]: p for p in metadata["packages"]}
    names = {packages[m]["name"] for m in metadata["workspace_members"]}
    return [
        f"{name} is not a workspace member; update the layering rules' crate names"
        for name in (HELM, SUPERVISOR, COMMON, *STANDALONE)
        if name not in names
    ]


def gui_members(metadata: dict, packages: dict, gui_dir: pathlib.Path) -> list[str]:
    """Workspace members whose manifest lives under `gui_dir`, sorted by package name."""
    members = [
        member
        for member in metadata["workspace_members"]
        if pathlib.Path(packages[member]["manifest_path"]).resolve().is_relative_to(gui_dir.resolve())
    ]
    return sorted(members, key=lambda m: packages[m]["name"])


def reachable(start: str, edges: dict, packages: dict) -> dict[str, list[str]]:
    """Package names reachable from `start`, each with one shortest dependency chain of names (breadth first)."""
    seen = {start: [packages[start]["name"]]}
    queue = collections.deque([start])
    while queue:
        current = queue.popleft()
        for dep in edges.get(current, []):
            if dep not in seen:
                seen[dep] = seen[current] + [packages[dep]["name"]]
                queue.append(dep)
    return {packages[pkg]["name"]: chain for pkg, chain in seen.items() if pkg != start}


def main() -> int:
    repo = pathlib.Path(__file__).resolve().parent.parent
    result = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--all-features"],
        cwd=repo,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        sys.stderr.write(f"check-crate-layering: cargo metadata failed (exit {result.returncode}):\n{result.stderr}")
        return 1
    metadata = json.loads(result.stdout)
    workspace_manifest = tomllib.loads((repo / "Cargo.toml").read_text())
    gui_dir = repo / "crates/gui"
    problems = (
        missing_named_crates(metadata)
        + violations(metadata, gui_dir)
        + lint_violations(metadata, gui_dir, workspace_manifest)
    )
    for problem in problems:
        print(f"check-crate-layering: {problem}", file=sys.stderr)
    print(f"check-crate-layering: {len(problems)} violations")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
