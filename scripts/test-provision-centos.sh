#!/usr/bin/env bash
# Provision a CentOS Stream 9 host from this repository's helm, over ssh.
#
# ## Why this exists
#
# Provisioning accepts any Linux host with a usable systemd user manager; it
# used to accept only `ID=ubuntu`. Nothing proved the wider promise, because
# every provisioning integration test targets `localhost` — which on a
# GitHub-hosted runner, and in this project's CI, is Ubuntu. So the one
# scenario the removed gate existed to forbid — a helm on one distribution
# installing a supervisor onto another — was the one scenario with no
# coverage at all.
#
# GitHub hosts no non-Ubuntu Linux runner, so the honest stand-in is a
# systemd-booted CentOS Stream 9 container ON the runner, reached over ssh
# exactly like any other remote host: the helm dials an ssh destination,
# the container answers with its own sshd, its own PAM stack, its own systemd
# user manager, and its own `/etc/os-release`. Nothing about the transport is
# simulated.
#
# ## Why the payload is the release's static one
#
# The workspace's ordinary debug `farhelm` is linked against this machine's
# glibc and would fail to exec on CentOS Stream 9, whose glibc is older. The
# payload pushed here, the only one provisioning pushes to a Linux host, is
# therefore the one a real release ships: the musl-static `farhelm` for
# `x86_64-unknown-linux-musl`. That makes this leg a test of the artifact users
# actually receive, not of a build only this machine can run.
# `scripts/check-static-elf.sh` refuses the payload if it is not in fact a
# static ELF for the right machine, because a dynamic one would fail on first
# exec inside the container with nothing nearby to explain it.
#
# ## Known limit
#
# The container's SELinux is not enforcing (containers run under the host's
# policy, and the host here is not RHEL-family). This leg therefore covers
# CentOS's PAM, systemd, filesystem layout, and libc — not SELinux confinement
# of the installed supervisor. RHEL-family hosts with SELinux enforcing remain
# untested.
#
# Requires: docker, a Rust toolchain with the musl target (installed here if
# absent) and `musl-tools` for rusqlite's bundled SQLite, plus the usual
# ssh client. Takes a few minutes; the container image is built once and
# cached by the docker daemon.

set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
kind=development
record_args=(--kind "$kind")
while [ "$#" -gt 0 ]; do
  case "$1" in
    --kind|--output-root)
      [ "$#" -ge 2 ] || { echo "missing value for $1" >&2; exit 2; }
      [ "$1" != --kind ] || kind=$2
      record_args+=("$1" "$2")
      shift 2
      ;;
    *) echo "usage: $0 [--kind development|repetition|release] [--output-root PATH]" >&2; exit 2 ;;
  esac
done
target_triple=x86_64-unknown-linux-musl
# Cargo releases its build lock before the gate reads the payload. Keep its
# musl output and intermediates per checkout so a sibling using the same
# external target cannot replace the payload before it is staged.
payload_target_dir="$repo/target/centos-provision-payload"

# The image is derived rather than used bare: `quay.io/centos/centos:stream9`
# ships no systemd at all (no `/sbin/init`), and PID 1 cannot be changed after
# a container starts. The tag is fixed so repeat runs hit the daemon's layer
# cache instead of re-running dnf.
image=farhelm-centos-ci:stream9
container_user=farhelm
# Only the SSH test dials the container. The local case needs a user
# manager on the runner, which this gate does not assume.
test_filter=provisioning_and_update_over_ssh_preserve_an_operable_session

ssh_config="$HOME/.ssh/config"

run_dir=$(mktemp -d "${TMPDIR:-/tmp}/farhelm-centos-ci.XXXXXX")
# mktemp preserves a relative TMPDIR. The fixture opens the staged path
# after changing to the repository, and SSH needs absolute key paths too.
run_dir=$(cd "$run_dir" && pwd -P)
farhelm_payload="$run_dir/farhelm"
container=""
# This run's liveness lock, which later runs read to tell a live run's
# container from one a killed run left behind (see reap_dead_runs below). A
# separate holder process takes it so that no child of this script (docker,
# ssh, cargo) inherits the descriptor and keeps a dead run looking alive;
# `tail --pid` ends with this shell, even by SIGKILL. Its output goes to
# /dev/null so it never holds a pipe the test recorder waits on.
flock -o -w 10 "$run_dir/run.lock" tail --pid=$$ -f /dev/null </dev/null >/dev/null 2>&1 &
# The alias the test dials is PER RUN, suffixed with the run directory's
# random tail, and so are the markers that fence its block in `~/.ssh/config`.
# `~/.ssh/config` is shared by every checkout this user runs this script from,
# and a fixed alias meant a second concurrent run (another agent on the same
# machine) silently repointed the first run's destination at its own container
# and then deleted the block on exit, so the first run's test dialed a host
# that no longer existed. The prefix stays the same so a human can still find
# and remove every block this script ever wrote.
ssh_alias_prefix=farhelm-centos-target
ssh_alias="$ssh_alias_prefix-${run_dir##*.}"
config_begin_prefix="# BEGIN farhelm-centos-ci"
config_begin="$config_begin_prefix $ssh_alias (scripts/test-provision-centos.sh)"
config_end="# END farhelm-centos-ci $ssh_alias"
# Whether this run had to create `~/.ssh/config`. If it did, and scrubbing the
# block leaves it empty, the file goes too — a machine that had no ssh config
# before this ran should have none after.
created_ssh_config=no

# --------------------------------------------------------------------------
# Teardown
#
# Both halves must run on EVERY exit path, including a failed assertion in the
# middle of the suite: a leaked container holds a published port and a few
# hundred MB, and a leaked `~/.ssh/config` block would point a real alias at a
# port that no longer answers.
# --------------------------------------------------------------------------

# Every write to `~/.ssh/config` is a read-modify-write through a scratch
# file, and every run on this machine shares that one file. Without a lock,
# run B can snapshot the config before run A adds its stanza, and B's
# write-back then drops A's stanza (A's test
# dials a name that no longer resolves) or the user's own stanzas. The lock
# is an flock on a fixed file next to the config, held only across the
# sweep-and-write at setup and the removal at teardown, never across the
# test itself. Where flock(1) is missing the writes go ahead unlocked, as
# they always did; the loss is a narrow race, not a wrong result.
#
# The fd is unlocked explicitly before it is closed, because children
# spawned while it is open inherit the open file description and closing
# only this shell's fd would leave a still-running child holding the lock.
ssh_config_lock="$HOME/.ssh/.farhelm-centos-ci.lock"
ssh_config_locked=no
lock_ssh_config() {
  [ "$ssh_config_locked" = no ] || return 0
  command -v flock >/dev/null 2>&1 || return 0
  exec 8>>"$ssh_config_lock"
  flock -w 60 8 || {
    echo "another run has held $ssh_config_lock for over a minute; giving up" >&2
    return 1
  }
  ssh_config_locked=yes
}
unlock_ssh_config() {
  [ "$ssh_config_locked" = yes ] || return 0
  flock -u 8
  exec 8>&-
  ssh_config_locked=no
}

# Publish a complete replacement without exposing an empty or partial config.
# Callers hold the config lock and must check content generation separately.
# Resolve symlinks before placing the temporary beside the target: rename then
# stays on one filesystem and preserves the user's symlink and file mode. The
# inode changes; an interruption before rename leaves the old config intact
# and may leave only a recognisable temporary file beside it.
replace_ssh_config() {
  local target replacement
  target=$(readlink -f -- "$ssh_config") || return 1
  replacement=$(mktemp "$target.farhelm-centos-ci.XXXXXX") || return 1
  if ! cat -- "$1" >"$replacement" ||
    ! chmod --reference="$target" -- "$replacement" ||
    ! mv -f -- "$replacement" "$target"; then
    rm -f -- "$replacement"
    return 1
  fi
}

# Write the ssh config, minus the block between the exact marker lines `$1`
# and `$2`, to the file `$3`. Fails, with a message, when a start marker has
# no end marker after it; `$3` then holds a truncated copy, and the callers'
# failure paths are what keep it from being published. The block sits at the
# top of the file, so dropping everything after an unmatched start (a hand
# edit or a dotfiles merge can leave one) would replace the user's config with
# an empty or cut-short one.
scrub_ssh_config_block() {
  # Local, so the cleanup trap's global `status` (the run's exit code) survives.
  local status=0
  awk -v begin="$1" -v end="$2" '
    $0 == begin { skip = 1; next }
    $0 == end   { skip = 0; next }
    !skip       { print }
    END         { if (skip) exit 3 }
  ' "$ssh_config" >"$3" || status=$?
  if [ "$status" = 3 ]; then
    echo "$ssh_config has the line '$1' with no '$2' after it;" \
      "leaving it untouched: remove or close that block by hand" >&2
  fi
  return "$status"
}

# Remove one alias's block: this run's own by default, or the alias named by
# `$1`. Only exact markers match, so a concurrent run's block (a different
# alias, hence different markers) is left alone. Callers hold the ssh config
# lock; this function does not take it, so that the setup sweep can remove
# several blocks under one acquisition.
remove_ssh_config_block() {
  local begin="$config_begin" end="$config_end"
  if [ -n "${1:-}" ]; then
    begin="$config_begin_prefix $1 (scripts/test-provision-centos.sh)"
    end="# END farhelm-centos-ci $1"
  fi
  test -f "$ssh_config" || return 0
  # Publishing replaces the file, which breaks a hard link to it and resets
  # its owner and extended attributes; only pay that when there is a block
  # to remove, so a run that failed before adding one leaves the file as is.
  grep -qxF -- "$begin" "$ssh_config" || return 0
  scrubbed="$run_dir/ssh-config.scrubbed"
  scrub_ssh_config_block "$begin" "$end" "$scrubbed" || return 1
  replace_ssh_config "$scrubbed" || return 1
  if [ "$created_ssh_config" = yes ] && [ ! -s "$ssh_config" ]; then
    rm -f "$ssh_config"
  fi
}

# Remove the containers of earlier runs that died without their EXIT trap.
# The container runs systemd as PID 1, so a SIGKILLed run's container never
# exits on its own: it kept running, with its writable layer, until someone
# noticed. Each container carries its run directory as a label; a container
# whose run directory is gone, or whose run lock nobody holds, belongs to a
# dead run. A held lock is a live run on this machine, and its container is
# left alone.
reap_dead_runs() {
  local id dir
  docker ps -aq --filter label=farhelm-centos-ci.run-dir | while read -r id; do
    dir=$(docker inspect -f '{{ index .Config.Labels "farhelm-centos-ci.run-dir" }}' "$id" 2>/dev/null) || continue
    if [ -n "$dir" ] && [ -d "$dir" ] && ! flock -n "$dir/run.lock" true 2>/dev/null; then
      continue
    fi
    echo "   removing container ${id:0:12} left by a dead run" >&2
    docker rm -f "$id" >/dev/null 2>&1 || true
  done
}

cleanup() {
  status=$?
  if [ -n "$container" ]; then
    docker rm -f "$container" >/dev/null 2>&1 || true
  fi
  # A failure inside the locked setup section arrives here with the lock
  # still held; lock_ssh_config is a no-op in that case, and the unlock
  # afterwards releases either acquisition.
  if lock_ssh_config; then
    if ! remove_ssh_config_block; then
      echo "could not remove this run's ssh config block; leaving the config intact" >&2
    fi
    unlock_ssh_config || true
  else
    echo "skipping ssh config cleanup: could not take $ssh_config_lock" >&2
  fi
  rm -rf "$run_dir"
  exit "$status"
}
trap cleanup EXIT

# --------------------------------------------------------------------------
# Payloads
# --------------------------------------------------------------------------

echo "== building the musl-static farhelm payload"
# Select the checkout's Rust for both target installation and compilation, even
# when this script was invoked from outside it. Otherwise rustup can add musl to
# the caller's default toolchain while Cargo builds with the repository's pin.
(
  cd "$repo" || exit 1
  # Older rustup versions require the selected pin to exist before target operations.
  rustup show active-toolchain >/dev/null 2>&1 || rustup toolchain install || exit 1
  if ! rustup target list --installed 2>/dev/null | grep -qx "$target_triple"; then
    rustup target add "$target_triple" || exit 1
  fi
  CARGO_BUILD_BUILD_DIR="$payload_target_dir" \
    cargo build -p farhelm --target "$target_triple" --locked --target-dir "$payload_target_dir"
)
# Both the ELF check and the provisioning test (including its update) must
# read these same bytes, even if another run builds in this checkout later.
install -m 0755 "$payload_target_dir/$target_triple/debug/farhelm" "$farhelm_payload"
"$repo/scripts/check-static-elf.sh" "$farhelm_payload" "$target_triple"

# --------------------------------------------------------------------------
# The target host
# --------------------------------------------------------------------------

echo "== building the CentOS Stream 9 image"
cat >"$run_dir/Dockerfile" <<EOF
FROM quay.io/centos/centos:stream9
LABEL farhelm-centos-ci=1
# systemd is the point of the image: provisioning writes a user unit and
# expects a user manager to start it. openssh-server is the transport; the
# payload push streams over plain ssh, so no sftp subsystem is needed.
RUN dnf -y install --setopt=install_weak_deps=False systemd openssh-server \\
  && dnf clean all
RUN ssh-keygen -A && systemctl enable sshd
# A normal, unprivileged account: provisioning's whole no-root promise is that
# it installs under \$HOME.
RUN useradd --create-home $container_user
# Then remove that account's /etc/shadow entry and leave a '*' password in
# /etc/passwd instead. This is NOT about weakening authentication — '*' is
# still "no password can ever match", and only the injected key logs in. It is
# about pam_unix's account phase, which delegates shadow reads to the
# setcap'd unix_chkpwd helper. On an AppArmor host (Ubuntu, including
# GitHub-hosted runners) the host's unix-chkpwd profile confines that helper
# INSIDE the container too and denies it dac_read_search, so it cannot read
# /etc/shadow, and sshd refuses every login with "Access denied for user by
# PAM account configuration" — before pam_systemd ever runs, which is exactly
# the user session this leg needs. With no shadow entry, pam_unix answers from
# /etc/passwd itself and never invokes the helper.
RUN sed -i "/^$container_user:/d" /etc/shadow \\
  && sed -i "s|^$container_user:x:|$container_user:*:|" /etc/passwd
CMD ["/usr/sbin/init"]
EOF
docker build -t "$image" "$run_dir"
# A changed Dockerfile leaves the previous build's image dangling under no
# tag, and nothing else would ever remove it. The label limits the prune to
# this script's own images, and docker keeps any image a container still uses.
docker image prune -f --filter label=farhelm-centos-ci=1 >/dev/null || true
reap_dead_runs

echo "== booting the container"
# Flag by flag, because each one is load-bearing and none is cargo-culted:
#   --privileged        systemd needs to mount its own API filesystems and
#                       manage cgroups; an unprivileged container cannot.
#   --cgroupns=host     with the host's cgroup tree bind-mounted in, the
#                       container's systemd must be in the namespace that tree
#                       belongs to. A private cgroup namespace plus a host
#                       mount is contradictory, and PID 1 exits immediately
#                       (status 255, no log line) when given it.
#   -v /sys/fs/cgroup   systemd writes there for every unit it starts; read
#                       only would let it boot and then fail to start anything.
#   --tmpfs /run …lock  systemd wants a fresh, writable runtime tree, and this
#                       is where the user manager's /run/user/<uid> appears.
#   /usr/sbin/init      systemd as PID 1 — the whole reason for the image.
#   -p 127.0.0.1::22    published to loopback only, and to a port the DAEMON
#                       picks. Choosing one here would be a race between the
#                       check and the bind; asking docker afterwards cannot be.
container=$(docker run -d \
  --label "farhelm-centos-ci.run-dir=$run_dir" \
  --privileged \
  --cgroupns=host \
  -v /sys/fs/cgroup:/sys/fs/cgroup:rw \
  --tmpfs /run \
  --tmpfs /run/lock \
  -p 127.0.0.1::22 \
  "$image" /usr/sbin/init)
port=$(docker port "$container" 22 | head -n 1 | sed 's/.*://')
test -n "$port" || {
  echo "the container published no port for sshd" >&2
  exit 1
}
echo "   container ${container:0:12} sshd on 127.0.0.1:$port"

echo "== authorizing this run's key on the target"
ssh-keygen -q -t ed25519 -N '' -C "$ssh_alias" -f "$run_dir/id_ed25519"
# `docker exec` rather than a build argument: the key is generated per run and
# must never end up in a cached image layer.
docker exec -i "$container" bash -s <<EOF
set -euo pipefail
install -d -m 700 -o $container_user -g $container_user /home/$container_user/.ssh
install -m 600 -o $container_user -g $container_user /dev/stdin \
  /home/$container_user/.ssh/authorized_keys <<'KEY'
$(cat "$run_dir/id_ed25519.pub")
KEY
EOF

# Linger, not because the test asserts it, but because the supervisor must
# outlive the ssh session that installs it: without linger, systemd tears the
# user manager down when the last session ends, taking the just-started
# supervisor with it. logind may still be starting, so this retries.
for _ in $(seq 1 30); do
  if docker exec "$container" loginctl enable-linger "$container_user" >/dev/null 2>&1; then
    break
  fi
  sleep 1
done

echo "== teaching this user's ssh about the target"
mkdir -p "$HOME/.ssh"
chmod 700 "$HOME/.ssh"
# Held from the stale sweep through this run's own stanza landing in the file:
# the two are one logical edit, and the keyscan between them is fast.
lock_ssh_config
# Scrub stale blocks first, create second — and in that order, because the
# scrub can delete a config this script created, which the creation below has
# to happen after rather than before. A block is stale when the identity file
# it names is gone: a run killed before its trap fired leaves a block naming a
# port that no longer answers, and its run directory (where the key lived) is
# what a reboot or a /tmp cleaner removes. A block whose key still exists may
# belong to a run in another checkout that is live right now, and is left
# alone; this run's own alias cannot be in the file yet, so nothing here ever
# touches a live block.
if [ -f "$ssh_config" ]; then
  while read -r stale_alias; do
    [ -n "$stale_alias" ] || continue
    identity=$(awk -v begin="$config_begin_prefix $stale_alias (scripts/test-provision-centos.sh)" \
      -v end="# END farhelm-centos-ci $stale_alias" '
      $0 == begin { inside = 1; next }
      $0 == end   { inside = 0; next }
      inside && $1 == "IdentityFile" { print $2; exit }
    ' "$ssh_config")
    if [ -z "$identity" ] || [ ! -e "$identity" ]; then
      echo "   removing stale ssh config block for $stale_alias"
      remove_ssh_config_block "$stale_alias" || exit 1
    fi
  done <<EOF
$(awk -v prefix="$config_begin_prefix " -v alias_prefix="$ssh_alias_prefix-" \
  'index($0, prefix) == 1 && index($4, alias_prefix) == 1 { print $4 }' "$ssh_config")
EOF
  # Before aliases were per run, the block carried no alias in its markers. A
  # machine that ran that version and was then killed mid-run still has one of
  # those; nothing dials its alias any more, so it is always stale.
  if grep -qxF "$config_begin_prefix (scripts/test-provision-centos.sh)" "$ssh_config"; then
    echo "   removing the pre-per-run-alias ssh config block"
    scrubbed="$run_dir/ssh-config.scrubbed"
    scrub_ssh_config_block "$config_begin_prefix (scripts/test-provision-centos.sh)" \
      "# END farhelm-centos-ci" "$scrubbed" || exit 1
    replace_ssh_config "$scrubbed" || exit 1
  fi
fi
if [ ! -e "$ssh_config" ]; then
  created_ssh_config=yes
  # ssh refuses a group- or world-writable config, and the default umask on
  # some systems produces exactly that.
  install -m 600 /dev/null "$ssh_config"
fi
# BatchMode makes an unknown host key a hard failure rather than a prompt, so
# known_hosts is seeded before anything dials — the same `-H` keyscan
# `ci.yml`'s localhost step uses. It is seeded into a RUN-SCOPED file rather
# than `~/.ssh/known_hosts` because every run gets a fresh container with a
# fresh host key on a daemon-chosen port: a shared file would accumulate dead
# entries and, whenever the daemon reused a port, would report a host-key
# mismatch for what is simply the next container.
ssh-keyscan -H -p "$port" 127.0.0.1 >"$run_dir/known_hosts" 2>/dev/null
test -s "$run_dir/known_hosts" || {
  echo "sshd on 127.0.0.1:$port offered no host key to keyscan" >&2
  docker logs "$container" 2>&1 | tail -n 40 >&2
  exit 1
}
# The destination the test uses is a plain NAME, resolved by this user's own
# ssh configuration — which is how provisioning reaches every real host, and
# what keeps the port, the key, and the account out of the test's own code.
{
  # Explicit guards also hold when the surrounding command disables errexit.
  printf '%s\n' "$config_begin" || exit 1
  printf 'Host %s\n' "$ssh_alias" || exit 1
  printf '    HostName 127.0.0.1\n' || exit 1
  printf '    Port %s\n' "$port" || exit 1
  printf '    User %s\n' "$container_user" || exit 1
  printf '    IdentityFile %s\n' "$run_dir/id_ed25519" || exit 1
  printf '    IdentitiesOnly yes\n' || exit 1
  printf '    UserKnownHostsFile %s\n' "$run_dir/known_hosts" || exit 1
  printf '    StrictHostKeyChecking yes\n' || exit 1
  printf '    BatchMode yes\n' || exit 1
  # The original file may begin with global options. Reset the Host scope
  # inside our removable block so unrelated hosts keep receiving them.
  printf 'Match all\n' || exit 1
  printf '\n' || exit 1
  printf '%s\n' "$config_end" || exit 1
  cat "$ssh_config"
} >"$run_dir/ssh-config.new" || exit 1
replace_ssh_config "$run_dir/ssh-config.new" || exit 1
unlock_ssh_config

# Readiness is TWO conditions, and the second is the one that matters. ssh
# answering only proves sshd is up; provisioning additionally needs pam_systemd
# to have created a user session, because without it there is no
# XDG_RUNTIME_DIR, `systemctl --user` fails, and the reach check reports "no
# usable systemd user manager" — which the helm answers by declining to
# provision at all. Waiting on the real condition here turns a slow boot into a
# wait and a broken PAM stack into a loud failure, instead of both looking like
# an unprovisionable host later.
echo "== waiting for ssh and the target's systemd user manager"
ready=no
for _ in $(seq 1 60); do
  if ssh -o BatchMode=yes "$ssh_alias" 'systemctl --user show-environment' >/dev/null 2>&1; then
    ready=yes
    break
  fi
  sleep 2
done
if [ "$ready" != yes ]; then
  echo "the target never presented a usable systemd user session over ssh" >&2
  echo "--- ssh attempt ---" >&2
  ssh -v -o BatchMode=yes "$ssh_alias" 'id; systemctl --user show-environment' >&2 2>&1 || true
  echo "--- container journal ---" >&2
  docker exec "$container" journalctl --no-pager -n 200 >&2 2>&1 || true
  exit 1
fi

# --------------------------------------------------------------------------
# The test
# --------------------------------------------------------------------------

echo "== provisioning $ssh_alias from this workspace's helm"
# What Cargo builds to run the one test. The release gate has already built the
# whole workspace's tests (.github/workflows/release-candidate.yml, "Run the test suite"),
# so there the same selection reuses that build, while `-p farhelm` would
# resolve other features and compile much of it again. A run by hand
# usually starts without that build, and would compile the desktop GUI and
# everything else in the workspace for a test that needs none of it. The deflake
# sweep does have that build but passes no --kind, so it compiles some crates
# again, once per sweep; that is accepted.
if [ "$kind" = release ]; then
  build_selection=(--workspace --exclude farhelm-desktop)
else
  build_selection=(-p farhelm --test provisioning_real)
fi
output="$run_dir/nextest.log"
set +e
(
  cd "$repo" &&
    FARHELM_TEST_SSH_DESTINATION="$ssh_alias" \
      FARHELM_TEST_BINARY="$farhelm_payload" \
      python3 scripts/record-test-run.py --runner nextest --require-complete-console "${record_args[@]}" \
        --selection 'CentOS provisioning over ssh' --concurrency '4 nextest slots; one selected test' \
        --keep-farhelm-env FARHELM_TEST_SSH_DESTINATION \
        --keep-farhelm-env FARHELM_TEST_BINARY \
        -- cargo nextest run "${build_selection[@]}" \
        -E "package(farhelm) & binary(provisioning_real) & test(=$test_filter)"
) 2>&1 | tee "$output"
test_status=${PIPESTATUS[0]}
set -e

if [ "$test_status" -ne 0 ]; then
  echo "the provisioning suite failed against $ssh_alias" >&2
  exit "$test_status"
fi
# A missing payload fails the test outright. An unreachable SSH destination
# can still skip it, which is a failure here since this script provides one.
if grep -q '^[[:space:]]*SKIPPED ' "$output"; then
  echo "the provisioning test SKIPPED instead of running:" >&2
  grep '^[[:space:]]*SKIPPED ' "$output" >&2
  exit 1
fi
# Complete console forwarding is required above: a missing SKIPPED line
# cannot be treated as evidence that provisioning ran. Nextest indents its
# captured output, hence the whitespace allowance in the skip witness.
# Nextest refuses an empty exact selection. Its immediate success output
# also retains the underlying test process's one-pass witness and SKIPPED
# explanation, so a substrate skip cannot quietly turn this gate green.
if ! grep -q 'test result: ok\. 1 passed' "$output"; then
  echo "expected exactly one test to run and pass; the filter matched something else:" >&2
  grep 'test result:' "$output" >&2
  exit 1
fi

echo "== ok: provisioned a CentOS Stream 9 host over ssh"
