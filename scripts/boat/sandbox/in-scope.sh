#!/bin/bash
# Run a command on a boat sandbox inside a transient systemd user scope named `<unit>.scope`, and exit with its status.
#
# Why: `boat-tests.ts exec` holds a local member lock while a command runs on the member, but the local side can die
# (a killed agent, a dropped connection) while the remote command keeps going, building in the tree the next `exec`
# is about to sync into. The exec's units are named `farhelm-exec-*`, which reset.sh's sweep of `farhelm-*` units stops
# (scope and every process in it, however deep) before the next run touches the tree, so a leftover can never
# overlap the next command. A plain `pkill` pattern could not promise that for arbitrary commands.
#
# Usage: in-scope.sh <unit> <command> [arg...]
set -u
unit=$1
shift
XDG_RUNTIME_DIR=/run/user/$(id -u)
export XDG_RUNTIME_DIR
export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
# `--scope` runs the command in this process (systemd-run registers the scope, then execs it), so its exit status is
# this script's; `--collect` keeps a failed scope from lingering in the unit list until the next reset.
exec systemd-run --user --scope --quiet --collect --unit "$unit" -- "$@"
