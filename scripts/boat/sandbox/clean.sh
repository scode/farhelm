#!/bin/bash
# Clear what an earlier Farhelm run left on a boat, before the next one starts. Every runner here calls it first.
#
# kd stops everything a command started before it runs the next one, but it knows a command's processes by their systemd
# scope, and Farhelm's tests start processes outside it: a supervisor under test gives sessions and terminal hosts
# scopes of their own (`farhelm-*`), and the ssh-to-localhost second host runs under sshd's session. Those are stopped
# here. The previous run's evidence goes too, so what a run leaves in these directories is its own.
set -u
H=/home/user
# Off a boat this would stop a developer's own Farhelm and delete their containers.
[ -d $H/.kd-boatpool ] || { echo "$0: this is not a kd pool boat" >&2; exit 1; }
units=$(systemctl --user list-units --all --plain --no-legend 'farhelm-*') || exit 1
printf '%s\n' "$units" | awk 'NF {print $1}' | xargs -r systemctl --user stop >/dev/null 2>&1
systemctl --user reset-failed 'farhelm-*' >/dev/null 2>&1
# Anything else running a program from build output is a leftover, unless it is in a kd scope, which only the command
# this script belongs to can have. Judged by the program's own path: command lines will not do, since boat's shell around
# the current command holds all of it, and stopping that shell for naming `target/debug` would cut the command off.
for proc in /proc/[0-9]*; do
  case "$(readlink "$proc/exe" 2>/dev/null)" in */debug/*) ;; *) continue ;; esac
  grep -q 'kd-boatpool-' "$proc/cgroup" 2>/dev/null || kill -KILL "${proc#/proc/}" 2>/dev/null
done
# A docs capture runs as an account of its own (run-docs.sh), whose processes neither kd nor the loop above can touch.
if id -u fhshots >/dev/null 2>&1; then
  sudo -n loginctl terminate-user fhshots >/dev/null 2>&1
  sudo -n pkill -KILL -u fhshots
  # pkill says 1 when there was nothing to kill. Wait for the rest to be gone, or fail. The runtime directory goes last,
  # and the next capture takes its presence for a running user manager.
  runtime=/run/user/$(id -u fhshots)
  for _ in $(seq 100); do
    pgrep -u fhshots >/dev/null || [ -d "$runtime" ] || break
    sleep 0.1
  done
  pgrep -u fhshots >/dev/null && { echo "an earlier docs capture could not be stopped" >&2; exit 1; }
fi
podman ps -aq 2>/dev/null | xargs -r podman rm -f >/dev/null 2>&1
rm -rf "$H/test-runs" "$H/out" || { echo "could not remove the previous run's outputs" >&2; exit 1; }
mkdir -p "$H/out"
