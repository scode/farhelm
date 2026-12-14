#!/bin/bash
# Return a reused boat sandbox to a clean state between test runs: stop what an earlier run left (Farhelm processes and
# their transient user scopes, a GUI run's app and compositor, containers), and remove its run directories and outputs.
# A sandbox is kept across runs because boat charges per start, so nothing from one run may leak into the next.
#
# Usage: reset.sh [keep-stage]. `keep-stage` keeps the uploaded packs and the unpacked tree, so a rerun of the same
# archive (`boat-tests.ts rust --reuse-stage`) sends nothing again.
#
# /tmp/farhelm-tmp is never wiped wholesale. Agent checkouts live under it (AGENTS.md, "Agent scratch space"), so the
# unpacked tree sits there too, and clearing it as `user` would take the tree with it (breaking `keep-stage`) or fail
# on the root-owned directories `unpack` creates above the tree. Under it, only the paths the last unpack recorded (the
# tree and its target symlink) are removed, and only without keep-stage. The runners record into /home/user/test-runs.
set -u
H=/home/user
XDG_RUNTIME_DIR=/run/user/$(id -u)
export XDG_RUNTIME_DIR
export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
# Transient scopes and services the supervisors under test created.
for u in $(systemctl --user list-units --all --plain --no-legend 'farhelm-*' 2>/dev/null | awk '{print $1}'); do
  systemctl --user stop "$u" >/dev/null 2>&1
done
systemctl --user reset-failed >/dev/null 2>&1
# The tree the last unpack made and the symlink that stood in for its target directory, which `unpack` (boat-tests.ts)
# lists in stage/tree before it creates them. Every path is checked against the rule boat-tests.ts's `treePathProblem`
# applies before it was written there: these are removed as root below, so a path that is not plain (two or more
# components of [A-Za-z0-9._+-], none of them . or ..) or that is, lies in or contains this account's home is never
# acted on, only reported.
safe_tree_path() {
  [[ $1 =~ ^(/[A-Za-z0-9._+-]+){2,}$ ]] || return 1
  case "$1/" in */./* | */../*) return 1 ;; esac
  case "$1" in "$H" | "$H"/*) return 1 ;; esac
  case "$H/" in "$1"/*) return 1 ;; esac
  return 0
}
trees=()
refused=
if [ -f "$H/stage/tree" ]; then
  while IFS= read -r path; do
    if safe_tree_path "$path"; then
      trees+=("$path")
    else
      echo "reset: refusing the recorded tree path '$path'"
      refused=1
    fi
  done <"$H/stage/tree"
fi
pkill -u "$(id -u)" -f 'target/debug/' 2>/dev/null
# Binaries started through a target directory outside the checkout run under its path (the symlink unpack made), which
# need not end in `target`. The path goes into pkill's regular expression, so its `.` and `+` are escaped.
for path in "${trees[@]}"; do
  pattern=${path//./\\.}
  pattern=${pattern//+/\\+}
  pkill -u "$(id -u)" -f "$pattern/debug/" 2>/dev/null
done
pkill -u "$(id -u)" -f 'cargo-nextest' 2>/dev/null
pkill -u "$(id -u)" -f 'gui-e2e-smoke.py|gui-lifecycle.py|gui-agent.py' 2>/dev/null
pkill -u "$(id -u)" -x mutter 2>/dev/null
podman ps -aq 2>/dev/null | xargs -r podman rm -f >/dev/null 2>&1
sleep 1
# Without keep-stage the previous run's tree goes too, and its target symlink: one pool serves checkouts at different
# paths (every agent workspace has its own), each tree holds a whole extracted archive, and `unpack` only replaces a
# tree at its own path, so a member would otherwise keep one per checkout it ever served. The tree may belong to
# `fhshots` after an interrupted docs run, and its parents to root, hence sudo. A failed or refused removal fails the
# reset, so the harness stops rather than reusing a member in an unknown state; everything else is still cleared, the
# stage (and its list) included, so the next reset starts clean.
failed=
if [ "${1:-}" != keep-stage ]; then
  [ -z "$refused" ] || failed=1
  for path in "${trees[@]}"; do
    sudo -n rm -rf -- "$path" || { echo "reset: could not remove $path"; failed=1; }
  done
  rm -rf "$H/stage" || { echo "reset: could not remove $H/stage"; failed=1; }
fi
rm -rf "$H/test-runs" "$H/out" || { echo "reset: could not remove the previous run's outputs"; failed=1; }
mkdir -p "$H/stage" "$H/out" || failed=1
if [ -n "$failed" ]; then
  echo "reset FAILED"
  exit 1
fi
echo "reset ok"
