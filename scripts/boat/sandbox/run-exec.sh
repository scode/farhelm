#!/bin/bash
# Run one command in a warm `exec` tree on a boat sandbox (`boat-tests.ts exec`): a build, a clippy, a narrow test
# selection through the recorder, a script's self-test, whatever the work's bottleneck is. The environment is the SSH
# test worker's (scripts/test-worker/remote/env.sh: cargo on PATH, the user manager's bus, the disk guard), plus the
# pinned nextest on PATH, so a command written for one remote runs on the other.
#
# Usage: run-exec.sh <tree> <command> [arg...]. Writes /home/user/out/exec/{summary.txt,console.log} and exits with the
# command's status, or DISK_FULL_STATUS (env.sh) when the disk is full by something other than this tree's build output.
set -u
# Boat's exec hands every command the ambient capability CAP_DAC_READ_SEARCH (observed 2026-11-13 and 2026-11-17), so
# the unprivileged `user` reads files whose mode forbids it, and tests that expect a permission refusal fail. Re-exec
# once without inheritable or ambient capabilities, as an ordinary login would run.
if [ -z "${BOAT_CAPS_DROPPED:-}" ] && ! grep -qE '^CapAmb:[[:space:]]*0+$' /proc/self/status; then
  export BOAT_CAPS_DROPPED=1
  exec setpriv --inh-caps=-all --ambient-caps=-all bash "$0" "$@"
fi
# Stay alive while a foreground recorder handles TERM and captures its child's last evidence (as run-run.sh does).
cancelled=
trap 'cancelled=1' TERM
tree=$1
shift
[ $# -gt 0 ] || { echo "run-exec.sh: no command given" >&2; exit 2; }
OUT=/home/user/out/exec
mkdir -p "$OUT" || exit 1
# The source line `substrate` prints comes from the stage here, not from beside the tree as on the SSH worker.
export FARHELM_SOURCE_FILE=/home/user/stage/source.txt
# env.sh is checked on its own (the SSH worker's inventory entry); here it is uploaded beside this script.
# shellcheck source=/dev/null
. "$(dirname "$0")/env.sh"
# The recorder's default evidence root is /tmp/farhelm-tmp, a root-owned parent of the tree when the checkout lives
# under it (see run-rust-shard.sh); this is where boat-tests.ts collects a failed run's evidence from.
export FARHELM_TEST_RUN_DEFAULT_ROOT=/home/user/test-runs
cd "$tree" || exit 1
use_pinned_toolchain
if ! disk=$(keep_disk_free); then
  { echo "command: $*"; echo "$disk"; echo "exit: $DISK_FULL_STATUS"; } >"$OUT/summary.txt"
  cat "$OUT/summary.txt"
  exit "$DISK_FULL_STATUS"
fi
nextest_dir=$(python3 scripts/install-pinned-nextest.py 2>/dev/null) && export PATH="$nextest_dir:$PATH"
[ -z "$cancelled" ] || exit 143
start=$(date +%s)
"$@" >"$OUT/console.log" 2>&1
code=$?
[ -z "$cancelled" ] || code=143
{
  echo "command: $*"
  substrate
  echo "$disk"
  echo "elapsed: $(($(date +%s) - start)) s"
  echo "exit: $code"
  grep -oE 'test-run evidence: [^ ]+' "$OUT/console.log" | tail -1
  tail -n 30 "$OUT/console.log"
} >"$OUT/summary.txt"
cat "$OUT/summary.txt"
exit "$code"
