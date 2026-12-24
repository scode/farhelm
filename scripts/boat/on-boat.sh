#!/bin/bash
# Run one command in the synced tree on a boat, with what Farhelm's builds and tests need around it:
#
#   kd boatpool exec --lease <id> -- scripts/boat/on-boat.sh <command> [arg...]
#
# The environment is the SSH test worker's (scripts/test-worker/remote/env.sh: cargo on PATH, the user manager's bus,
# the disk guard) plus the pinned nextest on PATH, so a command written for one remote runs on the other. It prints
# what the run's evidence depends on before the command's own output, and exits with the command's status, or
# DISK_FULL_STATUS (env.sh) when something other than this tree's build output fills the disk.
#
# The recorder's evidence goes to /home/user/test-runs, which the next run through here clears; fetch it with
# `kd boatpool pull`. Its default root, /tmp/farhelm-tmp, is a parent of every agent workspace, which kd creates owned
# by root.
set -u
[ $# -gt 0 ] || { echo "usage: on-boat.sh <command> [arg...]" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd) || exit 1
# Also refuses to go on when this is not a boat.
bash "$root/scripts/boat/sandbox/clean.sh" || exit 1
# shellcheck source=/dev/null
. "$root/scripts/test-worker/remote/env.sh"
export FARHELM_TEST_RUN_DEFAULT_ROOT=/home/user/test-runs
# The guard, the toolchain and the pinned nextest work on the tree's root; the command runs where it was started.
here=$PWD
cd "$root" || exit 1
use_pinned_toolchain
disk=$(keep_disk_free)
full=$?
echo "$disk"
[ "$full" = 0 ] || exit "$DISK_FULL_STATUS"
git log -1 --format='source: %s'
substrate | grep -v '^source commit:'
nextest_dir=$(python3 scripts/install-pinned-nextest.py) && export PATH="$nextest_dir:$PATH"
cd "$here" || exit 1
exec "$@"
