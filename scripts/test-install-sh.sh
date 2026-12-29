#!/usr/bin/env bash
# Integration harness for scripts/install.sh.
#
# install.sh is POSIX sh and deliberately has no test hooks of its own — it
# is meant to be readable end to end, not instrumented — so this harness
# tests it the way a user runs it: as a real `/bin/sh` child process against
# a real HTTP server serving real (tiny, fake) release fixtures, with every
# assertion made from the outside (exit status, stdout/stderr text, and
# what changed on disk). Nothing here imports or sources install.sh; every
# scenario is a fresh, fully isolated invocation.
#
# Written in bash (not POSIX sh, unlike install.sh itself): this file is
# never piped into a stranger's shell the way install.sh is, so there is no
# portability constraint driving it, and bash's arrays, [[ ]], and local
# variables make the fixture/assertion bookkeeping far less error-prone.
#
# Isolation rule (.agents/test-authoring.md: tests never mutate the environment of the
# process running them): every install.sh invocation goes through
# run_install(), which execs `/bin/sh install.sh` under `env -i` with an
# explicit, minimal environment — this script's own $PATH, $HOME, and every
# other variable are never touched. "Isolated command directories" (F26)
# means each scenario gets its own synthetic $PATH pointing at a curated
# set of tool symlinks, built once and pared down per scenario, rather than
# this script hiding real tools from itself.
set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(cd -- "$SCRIPT_DIR/.." && pwd)
INSTALL_SH="$REPO_ROOT/scripts/install.sh"

# This tree's real `farhelm`, required: install.sh hands everything it does
# under the installation lock to the downloaded release's own farhelm
# (`farhelm internal install`), so a fake release whose farhelm could not do
# that work would test nothing past the download. Every fake release's
# farhelm is a wrapper around it (see write_binary). It must run on the host
# the harness runs on: a glibc build for an ordinary Linux host, a static
# musl build for the Alpine/BusyBox run. A required argument rather than an
# environment variable, so a run cannot silently lose the real-binary cases
# (and the test-run recorder scrubs FARHELM_* variables anyway).
REAL_FARHELM=""
while [ $# -gt 0 ]; do
  case $1 in
    --farhelm)
      REAL_FARHELM=${2:-}
      shift 2 || { echo "--farhelm needs a path" >&2; exit 2; }
      ;;
    *)
      echo "unknown argument: $1" >&2
      exit 2
      ;;
  esac
done
if [ -z "$REAL_FARHELM" ] || [ ! -x "$REAL_FARHELM" ] || [ -d "$REAL_FARHELM" ]; then
  echo "usage: $0 --farhelm PATH (this tree's farhelm, e.g. target/debug/farhelm)" >&2
  exit 2
fi
REAL_FARHELM=$(cd -- "$(dirname -- "$REAL_FARHELM")" && pwd)/$(basename -- "$REAL_FARHELM")
if ! "$REAL_FARHELM" --version >/dev/null 2>&1; then
  echo "$REAL_FARHELM does not run on this host" >&2
  exit 2
fi

WORKDIR=$(mktemp -d "${TMPDIR:-/tmp}/farhelm-install-test.XXXXXX")
SERVER_PID=""

cleanup() {
  if [ -n "$SERVER_PID" ] && kill -0 "$SERVER_PID" 2>/dev/null; then
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  rm -rf "$WORKDIR"
}
trap cleanup EXIT

# ---------------------------------------------------------------------------
# Assertion bookkeeping: a running pass/fail count and a one-line verdict per
# check, printed as it happens (TAP-adjacent, not literal TAP) so a failure
# in scenario 12 of 40 is still easy to find without re-reading everything.
# ---------------------------------------------------------------------------
CHECKS=0
FAILURES=0

pass() {
  CHECKS=$((CHECKS + 1))
  printf 'ok - %s\n' "$1"
}

fail() {
  CHECKS=$((CHECKS + 1))
  FAILURES=$((FAILURES + 1))
  printf 'NOT OK - %s\n' "$1" >&2
  if [ "$#" -gt 1 ]; then
    printf '    %s\n' "$2" >&2
  fi
}

# check DESCRIPTION -- asserts $1 is true (exit 0); everything else is a
# thin wrapper around this so failures always print with the same shape.
check() {
  local desc=$1
  shift
  if "$@"; then
    pass "$desc"
  else
    fail "$desc" "condition failed: $*"
  fi
}

contains() { [[ "$1" == *"$2"* ]]; }
not_contains() { [[ "$1" != *"$2"* ]]; }

# ---------------------------------------------------------------------------
# Fixture construction. Every release fixture is a directory of the exact
# assets a real GitHub release publishes: archives named
# `<package>-<target>.tar.gz` holding one member at `<package>-<target>/
# <binary>`, and a SHA256SUMS covering whichever of those are present.
# The "binaries" are two-line shell scripts, per the committed fixtures' own
# convention (crates/farhelm-helm/tests/fixtures/release/README.md) — except
# farhelm's specifically prints `farhelm <version>`, because install.sh's own
# version check depends on that exact text.
# ---------------------------------------------------------------------------

# write_binary DIR MEMBER_NAME CONTENT_LINE
# Every member prints CONTENT_LINE. A `farhelm` member is also a working
# farhelm: a wrapper that answers `--version` with CONTENT_LINE (install.sh's
# version check), declines the forwarder's version claim the way a farhelm
# from before version locks does (exit 2, so the forwarder starts it without a
# lock; the claim itself is proven with the real binary in
# crates/farhelm/tests/version_lock_forwarder.rs), and runs this tree's real
# farhelm for everything else, the locked install work included. The real
# binary runs from outside any app, so no version-lock identity check applies
# to it, and the locked work installs the staged wrapper, never itself.
write_binary() {
  local dir=$1 member=$2 content=$3
  mkdir -p "$dir"
  if [ "$member" = farhelm ]; then
    local quoted=${REAL_FARHELM//\'/\'\\\'\'}
    # Only the fixture wrapper sees these switches. Capture exactly what
    # an older script would read, or hide the optional file to model an
    # older binary after the real locked work succeeds.
    {
      printf "#!/bin/sh\nreal='%s'\n" "$quoted"
      # shellcheck disable=SC2016 # The positional parameter belongs to the wrapper.
      printf 'if [ "$1" = --version ]; then echo "%s"; exit 0; fi\n' "$content"
      cat <<'WRAPPER'
case "${1:-} ${2:-}" in
  "internal version-lock") exit 2 ;;
  "internal install")
    if [ -n "${TEST_RESULT_LINE:-}" ]; then
      "$real" "$@" || exit $?
      [ "$3" = --staging ] || exit 1
      sed -n 1p "$4/install-result" >"$TEST_RESULT_LINE" || exit 1
      case "${TEST_PREVIOUS:-}" in
        absent) rm -f "$4/install-previous" || exit 1 ;;
        multiline) printf '1.2.3\n\n' >"$4/install-previous" || exit 1 ;;
      esac
      exit 0
    fi ;;
esac
exec "$real" "$@"
WRAPPER
    } >"$dir/$member"
  else
    printf '#!/bin/sh\necho "%s"\n' "$content" >"$dir/$member"
  fi
  chmod 755 "$dir/$member"
}

# build_archive OUT_TAR PACKAGE TARGET CONTENT_LINE [no-icns] [no-marker]
# Builds one well-formed release archive: PACKAGE-TARGET/<binary>, holding a
# shell script that prints CONTENT_LINE. <binary> is "farhelm-desktop" for
# the farhelm-desktop package and "farhelm" for everything else, matching
# RELEASE_ARCHIVES.
#
# A farhelm-desktop archive also carries PACKAGE-TARGET/Farhelm.icns, the way
# real desktop archives have since the app icon shipped, with the
# deterministic content "fake icns: CONTENT_LINE" so bundle assertions can
# byte-compare it. Pass "no-icns" as the fifth argument to build the OLDER
# desktop-archive shape (releases that predate the icon), which install.sh
# refuses before replacing any installed file.
#
# A farhelm-desktop program also carries, as a comment line, the text every
# desktop build since the side-by-side version layout contains, which
# install.sh checks for before installing anything; pass "no-marker" as the
# sixth argument to build a release from before that layout.
build_archive() {
  local out=$1 package=$2 target=$3 content=$4 icns=${5:-icns} marker=${6:-marker}
  local binary=farhelm
  [ "$package" = farhelm-desktop ] && binary=farhelm-desktop
  local stage
  stage=$(mktemp -d "$WORKDIR/archive-stage.XXXXXX")
  write_binary "$stage/$package-$target" "$binary" "$content"
  if [ "$package" = farhelm-desktop ] && [ "$marker" != no-marker ]; then
    printf '# farhelm-desktop needs its own version of the farhelm binary at its folder\n' \
      >>"$stage/$package-$target/$binary"
  fi
  local members=("$package-$target/$binary")
  if [ "$package" = farhelm-desktop ] && [ "$icns" != no-icns ]; then
    printf 'fake icns: %s\n' "$content" >"$stage/$package-$target/Farhelm.icns"
    chmod 644 "$stage/$package-$target/Farhelm.icns"
    members+=("$package-$target/Farhelm.icns")
  fi
  tar -czf "$out" -C "$stage" "${members[@]}"
  rm -rf "$stage"
}

# build_good_release DIR VERSION -- the Mac CLI/app pair, independently hashed.
# Linux release assets belong to provisioning and are not installer fixtures.
build_good_release() {
  local dir=$1 version=$2
  mkdir -p "$dir"
  build_archive "$dir/farhelm-aarch64-apple-darwin.tar.gz" farhelm aarch64-apple-darwin "farhelm $version"
  build_archive "$dir/farhelm-desktop-aarch64-apple-darwin.tar.gz" farhelm-desktop aarch64-apple-darwin "farhelm-desktop $version"
  (cd "$dir" && sha256sum -- *.tar.gz >SHA256SUMS)
}

# corrupt_checksum DIR ARCHIVE_NAME
# Flips ARCHIVE_NAME's last hex digit in DIR/SHA256SUMS to a DIFFERENT
# digit ("1" unless it was already "1", in which case "0"), so the
# byte-for-byte archive still downloads fine but no longer verifies. Always
# a real change regardless of what digit was originally there -- an
# unconditional "set the last digit to X" would occasionally be a no-op
# (and silently turn this into a checksum-MATCH fixture) on the roughly
# one-in-sixteen real hashes that already end in X.
corrupt_checksum() {
  local dir=$1 archive=$2
  awk -v arch="$archive" '
    $2 == arch {
      last = substr($1, length($1), 1)
      replacement = (last == "1") ? "0" : "1"
      $1 = substr($1, 1, length($1) - 1) replacement
    }
    { print }
  ' "$dir/SHA256SUMS" >"$dir/SHA256SUMS.tmp"
  mv "$dir/SHA256SUMS.tmp" "$dir/SHA256SUMS"
}

# build_two_member_archive_release DIR VERSION
# One Mac CLI archive whose
# member list has TWO entries basename-matching "farhelm". Exercises the
# "more than one candidate member" refusal.
build_two_member_archive_release() {
  local dir=$1 version=$2
  mkdir -p "$dir"
  local stage
  stage=$(mktemp -d "$WORKDIR/two-member-stage.XXXXXX")
  write_binary "$stage/a" farhelm "farhelm $version"
  write_binary "$stage/b" farhelm "farhelm $version"
  tar -czf "$dir/farhelm-aarch64-apple-darwin.tar.gz" -C "$stage" a/farhelm b/farhelm
  rm -rf "$stage"
  (cd "$dir" && sha256sum -- farhelm-aarch64-apple-darwin.tar.gz >SHA256SUMS)
}

# build_nonregular_member_release DIR VERSION
# One archive whose "farhelm" member is a SYMLINK rather than a regular
# file -- the basename match alone would accept it; the type check must
# not.
build_nonregular_member_release() {
  local dir=$1
  mkdir -p "$dir"
  local stage
  stage=$(mktemp -d "$WORKDIR/nonregular-stage.XXXXXX")
  mkdir -p "$stage/farhelm-aarch64-apple-darwin"
  ln -s /nonexistent-target "$stage/farhelm-aarch64-apple-darwin/farhelm"
  # tar does not dereference a symlink source by default -- the archive
  # member itself is a symlink entry, which is exactly the case under test.
  tar -czf "$dir/farhelm-aarch64-apple-darwin.tar.gz" -C "$stage" farhelm-aarch64-apple-darwin/farhelm
  rm -rf "$stage"
  (cd "$dir" && sha256sum -- farhelm-aarch64-apple-darwin.tar.gz >SHA256SUMS)
}

# build_zero_rows_release DIR VERSION (F18)
# A valid archive, but an EMPTY SHA256SUMS -- zero matching rows, not one.
build_zero_rows_release() {
  local dir=$1 version=$2
  mkdir -p "$dir"
  build_archive "$dir/farhelm-aarch64-apple-darwin.tar.gz" farhelm aarch64-apple-darwin "farhelm $version"
  : >"$dir/SHA256SUMS"
}

# build_duplicate_rows_release DIR VERSION (F18)
# A valid archive whose SHA256SUMS lists it TWICE (both lines correct) --
# ambiguous multiplicity even though every individual line verifies.
build_duplicate_rows_release() {
  local dir=$1 version=$2
  mkdir -p "$dir"
  build_archive "$dir/farhelm-aarch64-apple-darwin.tar.gz" farhelm aarch64-apple-darwin "farhelm $version"
  (cd "$dir" && sha256sum -- farhelm-aarch64-apple-darwin.tar.gz >SHA256SUMS)
  cat "$dir/SHA256SUMS" "$dir/SHA256SUMS" >"$dir/SHA256SUMS.tmp"
  mv "$dir/SHA256SUMS.tmp" "$dir/SHA256SUMS"
}

# build_zero_members_release DIR VERSION (F18)
# A checksum-valid archive whose sole member is named something OTHER than
# "farhelm" -- the basename search must find zero candidates, not silently
# extract the wrong file.
build_zero_members_release() {
  local dir=$1 version=$2
  mkdir -p "$dir"
  local stage
  stage=$(mktemp -d "$WORKDIR/zero-members-stage.XXXXXX")
  write_binary "$stage/farhelm-aarch64-apple-darwin" not-farhelm "farhelm $version"
  tar -czf "$dir/farhelm-aarch64-apple-darwin.tar.gz" -C "$stage" farhelm-aarch64-apple-darwin/not-farhelm
  rm -rf "$stage"
  (cd "$dir" && sha256sum -- farhelm-aarch64-apple-darwin.tar.gz >SHA256SUMS)
}

# build_wrong_version_release DIR ACTUAL_VERSION (F18)
# A checksum-valid, correctly-shaped archive whose farhelm prints a
# DIFFERENT version than the one that will be requested -- the
# post-extraction `farhelm --version` sanity check, not the checksum, is
# what must catch this.
build_wrong_version_release() {
  local dir=$1 actual_version=$2
  build_good_release "$dir" "$actual_version"
}

# build_decoy_bypass_release DIR (F18, regression for F10)
# An archive with TWO entries: a REGULAR decoy "farhelm.extra" (whose name
# contains the real member's name as a substring -- what a naive substring
# search over `tar tv` output could mismatch) and the REAL member "farhelm"
# itself, which is a SYMLINK. Basename selection must choose only the exact
# "farhelm" entry, and the regular-file check on it must see the symlink,
# not get fooled by the earlier decoy's "-" type character.
build_decoy_bypass_release() {
  local dir=$1 version=$2
  mkdir -p "$dir"
  local stage
  stage=$(mktemp -d "$WORKDIR/decoy-stage.XXXXXX")
  mkdir -p "$stage/farhelm-aarch64-apple-darwin"
  printf '#!/bin/sh\necho "farhelm %s (decoy, should never run)"\n' "$version" \
    >"$stage/farhelm-aarch64-apple-darwin/farhelm.extra"
  chmod 755 "$stage/farhelm-aarch64-apple-darwin/farhelm.extra"
  ln -s /nonexistent-target "$stage/farhelm-aarch64-apple-darwin/farhelm"
  tar -czf "$dir/farhelm-aarch64-apple-darwin.tar.gz" -C "$stage" \
    farhelm-aarch64-apple-darwin/farhelm.extra farhelm-aarch64-apple-darwin/farhelm
  rm -rf "$stage"
  (cd "$dir" && sha256sum -- farhelm-aarch64-apple-darwin.tar.gz >SHA256SUMS)
}

# ---------------------------------------------------------------------------
# A minimal HTTP server standing in for get.farhelm.io: each top-level
# directory under $1 is one scenario's whole ORIGIN, served in the site's
# layout. `/<scenario>/latest` is that directory's `latest` file, and
# `/<scenario>/<tag>/<file>` is that directory's <file>, whatever the tag
# (one fixture directory holds one release). A release file asked for
# WITHOUT a tag segment answers 404, so an installer that regressed to the
# old one-directory-per-release layout fails here instead of passing.
# Plus one deliberate redirect prefix. Every request under /redirect/<path> answers 302 to
# /redirect-real/<path> rather than serving directly -- GitHub serves
# release assets (SHA256SUMS included) through exactly this kind of
# redirect, and without `-L` on that specific request the installer never
# reaches the manifest at all (that was F1: a real regression, only visible
# through an actual redirect, which is why this fixture exists rather than
# serving every file directly).
# ---------------------------------------------------------------------------
start_server() {
  local root=$1
  local server_py="$WORKDIR/fixture-server.py"
  cat >"$server_py" <<'PY'
import http.server
import os
import socket
import sys
import time

root, port, log_path = sys.argv[1], int(sys.argv[2]), sys.argv[3]


class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, fmt, *args):
        with open(log_path, "a") as f:
            f.write("%s %s\n" % (self.address_string(), fmt % args))

    def do_GET(self):
        # A valid tag prefix must not become a release selection when curl
        # detects that the origin's successful answer stopped before its
        # advertised length. HTTP/1.0 closes this connection after returning.
        if self.path == "/latest-short/latest":
            self.send_response(200)
            self.send_header("Content-Length", str(len(b"v1.2.12\n")))
            self.end_headers()
            self.wfile.write(b"v1.2.1")
            return
        # A redirect to a host that does not exist (.invalid never
        # resolves): only reachable if the installer pins every connection
        # of its loopback test mode to this machine, which is the point.
        remote = "/redirect-remote/"
        if self.path.startswith(remote):
            target = "http://remote.invalid:%d/redirect-real/%s" % (port, self.path[len(remote):])
            self.send_response(302)
            self.send_header("Location", target)
            self.end_headers()
            return
        prefix = "/redirect/"
        if self.path.startswith(prefix):
            target = "/redirect-real/" + self.path[len(prefix):]
            self.send_response(302)
            self.send_header("Location", target)
            self.end_headers()
            return
        # A deterministic non-404 manifest failure (F25): every request
        # under /sums503/ answers 503, regardless of path, so the generic
        # "download failed (HTTP <code>)" branch has something other than a
        # 404 to be tested against.
        if self.path.startswith("/sums503/"):
            self.send_response(503)
            self.end_headers()
            return
        # A deliberate delay before every response under /slow/, so a test
        # has a reliable window to send install.sh a signal mid-download
        # (F29: proving the INT/TERM/HUP traps actually clean up, not just
        # the EXIT trap on an ordinary success/failure).
        if self.path.startswith("/slow/"):
            time.sleep(2)
        parts = self.path.split("?", 1)[0].split("/")
        # ["", <scenario...>, <tag>, <file>]: drop the tag segment.
        if len(parts) >= 4 and parts[-2].startswith("v"):
            self.path = "/".join(parts[:-2] + parts[-1:])
        elif parts[-1] == "SHA256SUMS" or parts[-1].endswith(".tar.gz"):
            self.send_response(404)
            self.end_headers()
            return
        super().do_GET()


os.chdir(root)
server = http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler)
# Keep a second port bound but never listen on it. Curl gets a real
# connection refusal and no other test can take the port between requests.
with socket.socket() as refused:
    refused.bind(("127.0.0.1", 0))
    with open(sys.argv[4], "w") as f:
        print(refused.getsockname()[1], file=f)
    server.serve_forever()
PY

  SERVER_PORT=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1]); s.close()')
  SERVER_LOG="$WORKDIR/server.log"
  : >"$SERVER_LOG"
  python3 "$server_py" "$root" "$SERVER_PORT" "$SERVER_LOG" "$WORKDIR/refused-port" &
  SERVER_PID=$!

  local tries=100
  until curl -fsS -o /dev/null "http://127.0.0.1:$SERVER_PORT/good/v1.2.3/SHA256SUMS" 2>/dev/null; do
    tries=$((tries - 1))
    if [ "$tries" -le 0 ]; then
      echo "fixture server never came up" >&2
      exit 1
    fi
    sleep 0.1
  done
}

server_request_count() {
  wc -l <"$SERVER_LOG" | tr -d ' '
}

# ---------------------------------------------------------------------------
# A curated $PATH: symlinks to the real tools install.sh needs, built once
# and then pared down (a symlink omitted, or a fake substituted) per
# scenario, so "prerequisite missing" tests control exactly one variable
# each rather than install.sh's whole ambient environment.
# ---------------------------------------------------------------------------
# gzip is not something install.sh calls directly or documents as a
# prerequisite -- but GNU tar's `-z` shells out to a separate `gzip`
# binary to decompress, so a toolchain missing it would make every "should
# succeed" scenario fail for a reason that has nothing to do with what is
# actually under test. It has no "omit gzip" scenario of its own.
BASE_TOOLS=(uname mkdir mktemp rmdir ls cp curl tar gzip sha256sum shasum openssl awk sed grep tr head cut mv rm chmod cat sysctl sleep find ln date readlink touch)

# make_toolchain DIR [OMIT...]
# Populates DIR with symlinks to every tool in BASE_TOOLS found on this
# machine's real PATH, except any named in OMIT.
make_toolchain() {
  local dir=$1
  shift
  local omit=("$@")
  mkdir -p "$dir"
  local tool real skip
  for tool in "${BASE_TOOLS[@]}"; do
    skip=0
    for o in "${omit[@]:-}"; do
      if [ "$tool" = "$o" ]; then
        skip=1
      fi
    done
    if [ "$skip" -eq 1 ]; then
      continue
    fi
    real=$(command -v "$tool" 2>/dev/null || true)
    # Not every tool in BASE_TOOLS exists on every OS (sysctl is macOS-only,
    # for instance) -- that is expected, not a setup failure, so this must
    # not be a bare `A && B` whose failure when $real is empty would abort
    # the whole harness under `set -e`.
    if [ -n "$real" ]; then
      ln -sf "$real" "$dir/$tool"
    fi
  done
  # The installer runs Mac-shaped even on the Linux/BusyBox CI hosts.
  # Replace the symlink, never write through it to the host's real uname.
  rm -f "$dir/uname"
  cat >"$dir/uname" <<'UNAMEEOF'
#!/bin/sh
case "$1" in
  -s) echo Darwin ;;
  -m) echo arm64 ;;
esac
UNAMEEOF
  chmod 755 "$dir/uname"
}

TOOLCHAIN_FULL="$WORKDIR/toolchain-full"
make_toolchain "$TOOLCHAIN_FULL"

# ---------------------------------------------------------------------------
# run_install: the one place every scenario invokes the installer. Always
# `env -i` (this script's own environment never leaks in), always an
# isolated $HOME supplied by the caller, always
# `/bin/sh` naming install.sh by absolute path (so no scenario's stripped-
# down $PATH needs to contain "sh" itself).
#
# Sets globals RC (exit status), OUT (stdout), ERR (stderr) for the caller
# to assert against.
# ---------------------------------------------------------------------------
run_install() {
  local path_dir=$1 home=$2 base_url=$3 version=$4
  # Anything after the four fixed arguments is extra VAR=VALUE assignments
  # spliced into the child environment (still under `env -i`), for the few
  # scenarios whose command doubles need explicit fixture inputs.
  shift 4
  local out_file err_file
  out_file=$(mktemp "$WORKDIR/out.XXXXXX")
  err_file=$(mktemp "$WORKDIR/err.XXXXXX")
  set +e
  env -i \
    PATH="$path_dir" \
    HOME="$home" \
    FARHELM_INSTALL_TEST_BASE_URL="$base_url" \
    FARHELM_VERSION="$version" \
    "$@" \
    /bin/sh "$INSTALL_SH" >"$out_file" 2>"$err_file"
  RC=$?
  set -e
  OUT=$(cat "$out_file")
  ERR=$(cat "$err_file")
}

# run_install_bg: like run_install, but starts install.sh in the background
# and returns immediately with its pid in BG_PID -- for the one scenario
# (F29) that needs to send it a signal mid-run rather than wait for it to
# finish on its own. Point base_url at a /slow/-prefixed fixture (see
# start_server) so there is a reliable window to act in.
run_install_bg() {
  local path_dir=$1 home=$2 base_url=$3 version=$4
  env -i \
    PATH="$path_dir" \
    HOME="$home" \
    FARHELM_INSTALL_TEST_BASE_URL="$base_url" \
    FARHELM_VERSION="$version" \
    /bin/sh "$INSTALL_SH" >"$WORKDIR/bg-out" 2>"$WORKDIR/bg-err" &
  BG_PID=$!
}

# find_snapshot DIR -- a stable, sorted directory listing used for the
# "nothing outside the bin directory and bundle changed" check. Includes file types
# so a file silently becoming a directory (or vice versa) would show up
# too, not just its name.
find_snapshot() {
  find "$1" -mindepth 0 -exec sh -c 'printf "%s %s\n" "$(stat -c %F "$1" 2>/dev/null || echo "?")" "$1"' _ {} \; | sort
}

echo "== Fixture setup =="
WWW="$WORKDIR/www"
mkdir -p "$WWW"
build_good_release "$WWW/good" 1.2.3
mkdir -p "$WWW/redirect-real"
build_good_release "$WWW/redirect-real" 1.2.3
mkdir -p "$WWW/norelease" # deliberately empty: every request 404s
build_good_release "$WWW/badchecksum" 1.2.3
corrupt_checksum "$WWW/badchecksum" farhelm-aarch64-apple-darwin.tar.gz
build_two_member_archive_release "$WWW/twomember" 1.2.3
build_nonregular_member_release "$WWW/nonregular"
build_good_release "$WWW/prerelease" 1.2.3-rc.1
build_good_release "$WWW/prerelease-dev" 1.2.3-dev.1
build_good_release "$WWW/unreleased" 0.0.0-unreleased
mkdir -p "$WWW/slow"
cp -r "$WWW/good"/. "$WWW/slow/"
mkdir -p "$WWW/sums503" # never actually read: the server 503s the whole prefix
build_zero_rows_release "$WWW/zerorows" 1.2.3
build_duplicate_rows_release "$WWW/duprows" 1.2.3
build_zero_members_release "$WWW/zeromembers" 1.2.3
build_wrong_version_release "$WWW/wrongversion" 1.2.2
build_decoy_bypass_release "$WWW/decoybypass" 1.2.3
# A second, genuinely DIFFERENT release for the macOS rollback oracle (F19):
# using the same version twice would make "restored the old bytes" and
# "kept the new bytes" indistinguishable, since both would just happen to
# be identical content.
build_good_release "$WWW/good-v2" 1.2.4
build_good_release "$WWW/good-v3" 1.2.5
build_good_release "$WWW/good-v4" 1.2.6
# A release from before the side-by-side version layout: a valid release in
# every other respect, without the desktop marker.
build_good_release "$WWW/prelayout" 1.2.4
build_archive "$WWW/prelayout/farhelm-desktop-aarch64-apple-darwin.tar.gz" \
  farhelm-desktop aarch64-apple-darwin "farhelm-desktop 1.2.4" icns no-marker
(cd "$WWW/prelayout" && sha256sum -- *.tar.gz >SHA256SUMS)

start_server "$WWW"
BASE="http://127.0.0.1:$SERVER_PORT"
echo "fixture server: $BASE"

# ===========================================================================
# Unsupported platforms must refuse before even a download or mkdir. The
# fixture HOME does not exist, so its absence proves no installer path ran.
# ===========================================================================
LINUX_TOOLS="$WORKDIR/toolchain-linux"
mkdir -p "$LINUX_TOOLS"
cp -a "$TOOLCHAIN_FULL"/. "$LINUX_TOOLS/"
rm -f "$LINUX_TOOLS/uname" "$LINUX_TOOLS/curl"
cat >"$LINUX_TOOLS/uname" <<'UNAMEEOF'
#!/bin/sh
case "$1" in
  -s) echo Linux ;;
  -m) echo x86_64 ;;
esac
UNAMEEOF
cat >"$LINUX_TOOLS/curl" <<'CURLEOF'
#!/bin/sh
printf 'unexpected download\n' >"$HOME-download"
exit 1
CURLEOF
chmod 755 "$LINUX_TOOLS/uname" "$LINUX_TOOLS/curl"
HOME_LINUX="$WORKDIR/home-linux-refused"
run_install "$LINUX_TOOLS" "$HOME_LINUX" "$BASE/good" 1.2.3
check "Linux refuses with exit 1" [ "$RC" -eq 1 ]
check "Linux leaves HOME absent" [ ! -e "$HOME_LINUX" ]
check "Linux never downloads" [ ! -e "$HOME_LINUX-download" ]
check "Linux has no stdout report" [ -z "$OUT" ]
LINUX_REFUSAL="$(cat <<'MESSAGE'
❌ This installer only supports macOS for now.
   To run agents on Linux, install Farhelm on your Mac and choose Add host
   in Hosts to connect to the Linux machine. Farhelm handles setup over SSH.
   To request a Linux desktop release, please open an issue and it will be
   prioritized: https://github.com/scode/farhelm/issues
MESSAGE
)"
check "Linux refusal matches the approved text" [ "$ERR" = "$LINUX_REFUSAL" ]

# ===========================================================================
# Helpers for the side-by-side version layout (SHARED/mac-bundle-layout.md):
# the app bundle is the whole installation, ~/.local/bin/farhelm only a
# symlink to its forwarder.
# ===========================================================================
MAC_TOOLS="$TOOLCHAIN_FULL"

# macOS needs a nonempty string to show in the permission prompt. Parse
# the installed plist so a stray key or a value of the wrong type fails.
assert_microphone_description() {
  python3 - "$1/Contents/Info.plist" <<'PY'
import plistlib
import sys

with open(sys.argv[1], "rb") as source:
    description = plistlib.load(source).get("NSMicrophoneUsageDescription")
if not isinstance(description, str) or not description.strip():
    sys.exit(f"Missing or invalid microphone usage description in {sys.argv[1]}")
PY
}

# assert_current_record HOME -- the app's ownership record starts with what
# older installers read ("farhelm-app-v2", NUL, the canonical path of HOME's
# Terminal link, NUL) and then says the installation is complete: a 32-digit
# installation id, an even generation and "complete", each NUL-terminated.
# Python computes the expected bytes independently of the installer.
assert_current_record() {
  python3 - "$1" <<'PY'
import os
import sys

home = sys.argv[1]
link = os.fsencode(os.path.realpath(os.path.join(home, ".local", "bin"))) + b"/farhelm"
record = os.path.join(home, "Applications", "Farhelm.app", "Contents", ".farhelm-installation")
with open(record, "rb") as source:
    data = source.read()
# The first two fields are what older installers read; the installation id,
# an even generation and "complete" follow (an install that finished).
fields = data.split(b"\0")
ok = (
    data.endswith(b"\0")
    and len(fields) == 6
    and fields[0] == b"farhelm-app-v2"
    and fields[1] == link
    and len(fields[2]) == 32
    and all(c in b"0123456789abcdef" for c in fields[2])
    and fields[3].isdigit()
    and int(fields[3]) % 2 == 0
    and fields[4] == b"complete"
)
raise SystemExit(0 if ok else 1)
PY
}

# forward ARGS... -- run a program (normally a forwarder) under an empty,
# explicit environment, so nothing of this harness's own environment (a
# FARHELM_SUPERVISOR_SOCK from a session this suite might run in, say)
# reaches it. Extra VAR=VALUE assignments go before the program.
forward() {
  env -i PATH=/usr/bin:/bin "$@"
}

# app_launchable APP -- the app as macOS and Farhelm would start it works:
# Info.plist names the main program, which exists; the version folder that
# program starts its supervisor from (its compiled version, which the
# fixture prints) exists; and the Installed record names a version whose
# farhelm the forwarder runs.
app_launchable() {
  local app=$1 desktop_version installed
  [ -x "$app/Contents/MacOS/farhelm-desktop" ] || return 1
  grep -q '<string>farhelm-desktop</string>' "$app/Contents/Info.plist" || return 1
  desktop_version=$("$app/Contents/MacOS/farhelm-desktop") || return 1
  desktop_version=${desktop_version#farhelm-desktop }
  [ -x "$app/Contents/Versions/$desktop_version/farhelm" ] || return 1
  IFS= read -r installed <"$app/Contents/Versions/installed" || return 1
  [ -x "$app/Contents/Versions/$installed/farhelm" ] || return 1
  [ "$(forward "$app/Contents/MacOS/farhelm" --version)" = "farhelm $installed" ]
}

# versions_of APP -- the version folders in APP, sorted, space-separated.
versions_of() {
  local entry names=()
  for entry in "$1/Contents/Versions"/*/; do
    [ -d "$entry" ] || continue
    entry=${entry%/}
    names+=("${entry##*/}")
  done
  printf '%s\n' "${names[@]}" | sort | paste -sd' ' -
}

# seed_old_layout HOME VERSION [legacy] -- the installation the layout
# before this one produced: farhelm and farhelm-desktop copied into
# ~/.local/bin with a NUL-separated record of their checksums, and
# Farhelm.app holding copies of both in Contents/MacOS with its own record
# (or, with "legacy", the recordless bundle installers built before records
# existed). Written directly from the documented formats, since the
# installer that produced it is gone.
seed_old_layout() {
  python3 - "$1" "$2" "${3:-recorded}" <<'PY'
import hashlib
import os
import sys

home, version, kind = sys.argv[1:4]
bin_dir = os.path.join(home, ".local", "bin")
os.makedirs(bin_dir, exist_ok=True)
app = os.path.join(home, "Applications", "Farhelm.app")
contents = os.path.join(app, "Contents")
for sub in ("MacOS", "Resources"):
    os.makedirs(os.path.join(contents, sub), exist_ok=True)

def write(path, data, mode):
    with open(path, "wb") as target:
        target.write(data)
    os.chmod(path, mode)

def digest(path):
    with open(path, "rb") as source:
        return hashlib.sha256(source.read()).hexdigest().encode()

cli = f'#!/bin/sh\necho "farhelm {version}"\n'.encode()
desktop = f'#!/bin/sh\necho "farhelm-desktop {version}"\n'.encode()
for directory in (bin_dir, os.path.join(contents, "MacOS")):
    write(os.path.join(directory, "farhelm"), cli, 0o755)
    write(os.path.join(directory, "farhelm-desktop"), desktop, 0o755)
canonical = os.fsencode(os.path.realpath(bin_dir))
write(
    os.path.join(bin_dir, ".farhelm-installation"),
    b"\0".join([b"farhelm-standalone", canonical,
                digest(os.path.join(bin_dir, "farhelm")),
                digest(os.path.join(bin_dir, "farhelm-desktop"))]) + b"\0",
    0o600,
)
plist = os.path.join(contents, "Info.plist")
write(plist, (
    '<?xml version="1.0" encoding="UTF-8"?>\n<plist version="1.0">\n<dict>\n'
    '\t<key>CFBundleIdentifier</key>\n\t<string>org.scode.farhelm.desktop</string>\n'
    f'\t<key>CFBundleShortVersionString</key>\n\t<string>{version}</string>\n'
    '</dict>\n</plist>\n').encode(), 0o644)
icns = os.path.join(contents, "Resources", "Farhelm.icns")
write(icns, f"fake icns: farhelm-desktop {version}\n".encode(), 0o644)
if kind != "legacy":
    write(
        os.path.join(contents, ".farhelm-installation"),
        b"\0".join([b"farhelm-app", canonical,
                    digest(os.path.join(contents, "MacOS", "farhelm")),
                    digest(os.path.join(contents, "MacOS", "farhelm-desktop")),
                    digest(plist), digest(icns)]) + b"\0",
        0o600,
    )
PY
}

# ===========================================================================
# Scenario: fresh install builds the side-by-side layout. Why: the bundle is
# the whole installation now, and every later update and every running
# session depends on its exact shape (the forwarder's path above all, which
# sessions started by earlier desktop supervisors already hold).
# ===========================================================================
echo
echo "== fresh install: the side-by-side layout =="
HOME1="$WORKDIR/home1"
INSTALL1="$HOME1/.local/bin"
APP1="$HOME1/Applications/Farhelm.app"
mkdir -p "$HOME1"
run_install "$MAC_TOOLS" "$HOME1" "$BASE/good" 1.2.3
check "fresh install exits 0" [ "$RC" -eq 0 ]
check "fresh install reports Installed" contains "$OUT" "Farhelm 1.2.3 is installed."
check "fresh install: the version folder holds farhelm" [ -x "$APP1/Contents/Versions/1.2.3/farhelm" ]
check "fresh install: the versioned farhelm is the release's" \
  [ "$("$APP1/Contents/Versions/1.2.3/farhelm" --version)" = "farhelm 1.2.3" ]
check "fresh install: the versioned farhelm is mode 0755" [ "$(stat -c %a "$APP1/Contents/Versions/1.2.3/farhelm")" = 755 ]
check "fresh install: the Installed record names the version" [ "$(cat "$APP1/Contents/Versions/installed")" = 1.2.3 ]
check "fresh install: only the installed version is kept" [ "$(versions_of "$APP1")" = 1.2.3 ]
check "fresh install: the forwarder is a shell script at Contents/MacOS/farhelm" \
  [ "$(head -n 1 "$APP1/Contents/MacOS/farhelm")" = "#!/bin/sh" ]
check "fresh install: the forwarder is mode 0755" [ "$(stat -c %a "$APP1/Contents/MacOS/farhelm")" = 755 ]
check "fresh install: the main program is the release's farhelm-desktop" \
  [ "$("$APP1/Contents/MacOS/farhelm-desktop")" = "farhelm-desktop 1.2.3" ]
check "fresh install: Info.plist names the stable bundle identifier" \
  contains "$(cat "$APP1/Contents/Info.plist")" "<string>org.scode.farhelm.desktop</string>"
check "fresh install: Info.plist points CFBundleExecutable at farhelm-desktop" \
  contains "$(cat "$APP1/Contents/Info.plist")" "<key>CFBundleExecutable</key>
	<string>farhelm-desktop</string>"
check "fresh install: Info.plist carries the version" contains "$(cat "$APP1/Contents/Info.plist")" "<string>1.2.3</string>"
check "fresh install: Info.plist explains microphone use" assert_microphone_description "$APP1"
check "fresh install: the icon is the archive's" \
  [ "$(cat "$APP1/Contents/Resources/Farhelm.icns")" = "fake icns: farhelm-desktop 1.2.3" ]
check "fresh install: the ownership record names the Terminal link" assert_current_record "$HOME1"
check "fresh install: the ownership record is owner-only" [ "$(stat -c %a "$APP1/Contents/.farhelm-installation")" = 600 ]
check "fresh install: ~/.local/bin/farhelm is a symlink to the forwarder" \
  [ "$(readlink "$INSTALL1/farhelm")" = "$APP1/Contents/MacOS/farhelm" ]
check "fresh install: farhelm from the Terminal reaches the installed version" \
  [ "$(forward "$INSTALL1/farhelm" --version)" = "farhelm 1.2.3" ]
check "fresh install: no farhelm-desktop in the bin directory" [ ! -e "$INSTALL1/farhelm-desktop" ]
check "fresh install: no bin-directory record" [ ! -e "$INSTALL1/.farhelm-installation" ]
check "fresh install: nothing of the run is left in the bin directory" \
  [ -z "$(find "$INSTALL1" -mindepth 1 -maxdepth 1 -name '.*')" ]
check "fresh install: nothing of the run is left beside the app" \
  [ -z "$(find "$HOME1/Applications" -mindepth 1 -maxdepth 1 -name '.*')" ]
check "fresh install: the app is launchable" app_launchable "$APP1"

# ===========================================================================
# Scenario: re-running the same release changes nothing that matters. Why:
# a reinstall must be an ordinary update, never a rebuild that would drop a
# version a running Farhelm is using.
# ===========================================================================
echo
echo "== update: the same release again =="
FORWARDER_INODE=$(stat -c %i "$APP1/Contents/MacOS/farhelm")
VERSION_DIR_INODE=$(stat -c %i "$APP1/Contents/Versions/1.2.3")
run_install "$MAC_TOOLS" "$HOME1" "$BASE/good" 1.2.3 TEST_RESULT_LINE="$WORKDIR/same-result"
check "same-release preserves updated marker" [ "$(cat "$WORKDIR/same-result")" = updated ]
check "same-release update exits 0" [ "$RC" -eq 0 ]
check "same-release reports refresh" contains "$OUT" "Farhelm 1.2.3 was already installed. The installer refreshed its files."
check "same-release update gives restart advice" contains "$OUT" "If Farhelm is open and still shows an older version, quit and reopen it."
check "same-release update keeps the one version" [ "$(versions_of "$APP1")" = 1.2.3 ]
check "same-release update keeps the existing version folder itself" \
  [ "$(stat -c %i "$APP1/Contents/Versions/1.2.3")" = "$VERSION_DIR_INODE" ]
check "same-release update leaves an unchanged forwarder file alone" \
  [ "$(stat -c %i "$APP1/Contents/MacOS/farhelm")" = "$FORWARDER_INODE" ]
check "same-release update leaves the app launchable" app_launchable "$APP1"
check "same-release update leaves nothing of the run beside the app" \
  [ -z "$(find "$HOME1/Applications" -mindepth 1 -maxdepth 1 -name '.*')" ]

# ===========================================================================
# Scenario: re-running the same release over a damaged version folder
# repairs it. Why: a power loss can leave the version's farhelm empty or cut
# short while the folder looks installed, and a rerun is the documented way
# to finish or repair an installation; keeping the folder because a farhelm
# file exists would report success over a Farhelm that cannot start.
# ===========================================================================
echo
echo "== update: the same release over a truncated version file =="
: >"$APP1/Contents/Versions/1.2.3/farhelm"
check "truncated version file: the premise holds: the file is there" [ -f "$APP1/Contents/Versions/1.2.3/farhelm" ]
check "truncated version file: the premise holds: the file is empty" [ ! -s "$APP1/Contents/Versions/1.2.3/farhelm" ]
VERSION_DIR_INODE=$(stat -c %i "$APP1/Contents/Versions/1.2.3")
run_install "$MAC_TOOLS" "$HOME1" "$BASE/good" 1.2.3
check "truncated version file: the update exits 0" [ "$RC" -eq 0 ]
check "truncated version file: the update reports ready" contains "$OUT" "Farhelm 1.2.3 is ready."
check "truncated version file: the folder was replaced" \
  [ "$(stat -c %i "$APP1/Contents/Versions/1.2.3")" != "$VERSION_DIR_INODE" ]
check "truncated version file: farhelm from the Terminal runs again" \
  [ "$(forward "$INSTALL1/farhelm" --version)" = "farhelm 1.2.3" ]
check "truncated version file: still the one version" [ "$(versions_of "$APP1")" = 1.2.3 ]
check "truncated version file: nothing of the run is left beside the app" \
  [ -z "$(find "$HOME1/Applications" -mindepth 1 -maxdepth 1 -name '.*')" ]

# ===========================================================================
# Scenario: updating to a new release while an older Farhelm runs. Why: this
# is the point of the layout; the running version's folder must survive, the
# new version must be what starts next, and a session of the running
# Farhelm must keep reaching the running version.
# ===========================================================================
echo
echo "== update: a new release, side by side =="
APP1_DESKTOP_INODE=$(stat -c %i "$APP1/Contents/MacOS/farhelm-desktop")
APP1_INODES="$(stat -c %i "$APP1") $(stat -c %i "$APP1/Contents")"
# Model an upgrade from before voice prompts. Otherwise an update that
# preserved the old usage description could pass without writing one.
check "new-release update: start without a microphone key" python3 - "$APP1/Contents/Info.plist" <<'PY'
import plistlib
import sys

with open(sys.argv[1], "rb") as source:
    info = plistlib.load(source)
del info["NSMicrophoneUsageDescription"]
with open(sys.argv[1], "wb") as target:
    plistlib.dump(info, target)
with open(sys.argv[1], "rb") as source:
    if "NSMicrophoneUsageDescription" in plistlib.load(source):
        sys.exit("Fixture still has a microphone usage description")
PY
run_install "$MAC_TOOLS" "$HOME1" "$BASE/good-v2" 1.2.4 TEST_RESULT_LINE="$WORKDIR/new-result"
check "new-release preserves updated marker" [ "$(cat "$WORKDIR/new-result")" = updated ]
check "new-release update exits 0" [ "$RC" -eq 0 ]
check "new-release update reports ready" contains "$OUT" "Farhelm 1.2.4 is ready (was 1.2.3)."
check "new-release update keeps the old version beside the new" [ "$(versions_of "$APP1")" = "1.2.3 1.2.4" ]
check "new-release update: the old version folder is untouched" \
  [ "$("$APP1/Contents/Versions/1.2.3/farhelm" --version)" = "farhelm 1.2.3" ]
check "new-release update: Installed names the new version" [ "$(cat "$APP1/Contents/Versions/installed")" = 1.2.4 ]
check "new-release update: the main program is the new one" \
  [ "$("$APP1/Contents/MacOS/farhelm-desktop")" = "farhelm-desktop 1.2.4" ]
check "new-release update: the app folder itself is never replaced" \
  [ "$(stat -c %i "$APP1") $(stat -c %i "$APP1/Contents")" = "$APP1_INODES" ]
check "new-release update: the main program was renamed over, not rewritten" \
  [ "$(stat -c %i "$APP1/Contents/MacOS/farhelm-desktop")" != "$APP1_DESKTOP_INODE" ]
check "new-release update: Info.plist names the new version" contains "$(cat "$APP1/Contents/Info.plist")" "<string>1.2.4</string>"
check "new-release update: Info.plist explains microphone use" assert_microphone_description "$APP1"
check "new-release update: the icon is the new release's" \
  [ "$(cat "$APP1/Contents/Resources/Farhelm.icns")" = "fake icns: farhelm-desktop 1.2.4" ]
check "new-release update: the Terminal reaches the new version" \
  [ "$(forward "$INSTALL1/farhelm" --version)" = "farhelm 1.2.4" ]
SESSION_STATE="$WORKDIR/session-state-1"
mkdir -p "$SESSION_STATE"
printf '1.2.3\n' >"$SESSION_STATE/running-version"
check "new-release update: a session of the running 1.2.3 still reaches 1.2.3" \
  [ "$(forward FARHELM_SUPERVISOR_SOCK="$SESSION_STATE/supervisor.sock" "$INSTALL1/farhelm" --version)" = "farhelm 1.2.3" ]
check "new-release update leaves the app launchable" app_launchable "$APP1"
check "new-release update leaves nothing of the run beside the app" \
  [ -z "$(find "$HOME1/Applications" -mindepth 1 -maxdepth 1 -name '.*')" ]

# ===========================================================================
# Scenario: which old versions an update removes. Why: versions pile up
# otherwise, but removing the one a running Farhelm started from would break
# its sessions and its own later launches. Kept: the new version, the one it
# replaced, and the one named by the Running record in the default state
# directory (honoring an absolute XDG_STATE_HOME); anything not named like a
# version is not the installer's and stays.
# ===========================================================================
echo
echo "== update: keeping the running, replaced and new versions =="
mkdir -p "$HOME1/.local/state/farhelm"
printf '1.2.3\n' >"$HOME1/.local/state/farhelm/running-version"
mkdir -p "$APP1/Contents/Versions/notes"
printf 'mine\n' >"$APP1/Contents/Versions/notes/readme"
run_install "$MAC_TOOLS" "$HOME1" "$BASE/good-v3" 1.2.5
check "cleanup (running 1.2.3): update exits 0" [ "$RC" -eq 0 ]
check "cleanup (running 1.2.3): running, replaced and new versions are kept" \
  [ "$(versions_of "$APP1")" = "1.2.3 1.2.4 1.2.5 notes" ]
check "cleanup: a folder not named like a version is untouched" [ "$(cat "$APP1/Contents/Versions/notes/readme")" = mine ]
rm -f "$HOME1/.local/state/farhelm/running-version"
run_install "$MAC_TOOLS" "$HOME1" "$BASE/good-v4" 1.2.6
check "cleanup (nothing running): update exits 0" [ "$RC" -eq 0 ]
check "cleanup (nothing running): only the replaced and new versions remain" \
  [ "$(versions_of "$APP1")" = "1.2.5 1.2.6 notes" ]
XDG_HOME_STATE="$WORKDIR/xdg-state-1"
mkdir -p "$XDG_HOME_STATE/farhelm"
printf '1.2.5\n' >"$XDG_HOME_STATE/farhelm/running-version"
run_install "$MAC_TOOLS" "$HOME1" "$BASE/good-v2" 1.2.4 XDG_STATE_HOME="$XDG_HOME_STATE"
check "cleanup (XDG_STATE_HOME running 1.2.5): update exits 0" [ "$RC" -eq 0 ]
check "cleanup (XDG_STATE_HOME running 1.2.5): the running version is kept" \
  [ "$(versions_of "$APP1")" = "1.2.4 1.2.5 1.2.6 notes" ]
# A Farhelm opened from Finder uses the default state directory even when
# the shell running the installer names another one; its version must
# survive updates from that shell (two, so that "just replaced" alone
# cannot be what keeps it).
mkdir -p "$HOME1/.local/state/farhelm"
printf '1.2.4\n' >"$HOME1/.local/state/farhelm/running-version"
rm -f "$XDG_HOME_STATE/farhelm/running-version"
run_install "$MAC_TOOLS" "$HOME1" "$BASE/good-v3" 1.2.5 XDG_STATE_HOME="$XDG_HOME_STATE"
run_install "$MAC_TOOLS" "$HOME1" "$BASE/good-v4" 1.2.6 XDG_STATE_HOME="$XDG_HOME_STATE"
check "cleanup (default-dir Running under another XDG_STATE_HOME): updates exit 0" [ "$RC" -eq 0 ]
check "cleanup (default-dir Running under another XDG_STATE_HOME): the running version is kept" \
  [ "$(versions_of "$APP1")" = "1.2.4 1.2.5 1.2.6 notes" ]
check "cleanup leaves the app launchable" app_launchable "$APP1"

# Only names exactly like the folders the installer writes are pruned: not
# one with a leading "v", and not one whose name holds a version on one of
# its lines (grep matches line by line).
HOME_ODD="$WORKDIR/home-odd-versions"
mkdir -p "$HOME_ODD"
run_install "$MAC_TOOLS" "$HOME_ODD" "$BASE/good" 1.2.3
ODD_VERSIONS="$HOME_ODD/Applications/Farhelm.app/Contents/Versions"
mkdir -p "$ODD_VERSIONS/v1.2.3" "$ODD_VERSIONS/notes
1.2.3"
printf 'mine\n' >"$ODD_VERSIONS/v1.2.3/readme"
printf 'mine\n' >"$ODD_VERSIONS/notes
1.2.3/readme"
run_install "$MAC_TOOLS" "$HOME_ODD" "$BASE/good-v2" 1.2.4
run_install "$MAC_TOOLS" "$HOME_ODD" "$BASE/good-v3" 1.2.5
check "cleanup (odd names): the updates exit 0" [ "$RC" -eq 0 ]
check "cleanup (odd names): a v-prefixed folder is untouched" [ "$(cat "$ODD_VERSIONS/v1.2.3/readme")" = mine ]
check "cleanup (odd names): a folder with a version on one line of its name is untouched" \
  [ "$(cat "$ODD_VERSIONS/notes
1.2.3/readme")" = mine ]

# ===========================================================================
# Scenario: an update stopped part way is finished by the next run, from
# Terminal or from an older app's updater. Why: an update can be killed at
# any instant (SIGKILL, power loss). The locked work runs inside the real
# farhelm, whose write order is stopped after every step by its own module
# tests (crates/farhelm-supervisor/src/installation/install/tests.rs); what
# only the whole installer can show is that each state such a stop leaves
# is finished by install.sh again, including a run the way an older app's
# updater starts it (the release pinned and FARHELM_INSTALL_SUMS_FILE set),
# which must finish an interrupted install rather than refuse it, because
# an older app cannot tell its user to run the installer. Each state is
# seeded on disk: the record saying "installing", the new app program in
# place with the Installed record still old, and the Installed record
# already new.
# ===========================================================================
echo
echo "== update: an interrupted update is finished =="
# seed_installing APP: rewrite APP's ownership record as an interrupted
# install (the next odd generation, state "installing"), keeping its link
# and id. The record is NUL-separated, so it is read field by field.
seed_installing() {
  local record="$1/Contents/.farhelm-installation" link id generation
  link=$(tr '\000' '\n' <"$record" | sed -n 2p)
  id=$(tr '\000' '\n' <"$record" | sed -n 3p)
  generation=$(tr '\000' '\n' <"$record" | sed -n 4p)
  printf 'farhelm-app-v2\000%s\000%s\000%s\000installing\000' "$link" "$id" "$((generation + 1))" >"$record"
}
record_state() { tr '\000' '\n' <"$1/Contents/.farhelm-installation" | sed -n 5p; }
plist_version() {
  sed -n '/CFBundleVersion/{n;s/.*<string>\(.*\)<\/string>.*/\1/p;}' "$1/Contents/Info.plist"
}
cp "$WWW/good-v2/SHA256SUMS" "$WORKDIR/good-v2-sums"
for seeded in installing program-new installed-new; do
  for runner in terminal updater; do
    home="$WORKDIR/home-interrupted-$seeded-$runner"
    app="$home/Applications/Farhelm.app"
    mkdir -p "$home"
    run_install "$MAC_TOOLS" "$home" "$BASE/good" 1.2.3
    check "interrupted ($seeded, $runner): setup install exits 0" [ "$RC" -eq 0 ]
    case $seeded in
      program-new)
        mkdir -p "$app/Contents/Versions/1.2.4"
        tar -xzf "$WWW/good-v2/farhelm-aarch64-apple-darwin.tar.gz" -O >"$app/Contents/Versions/1.2.4/farhelm"
        chmod 755 "$app/Contents/Versions/1.2.4/farhelm"
        tar -xzf "$WWW/good-v2/farhelm-desktop-aarch64-apple-darwin.tar.gz" -O \
          farhelm-desktop-aarch64-apple-darwin/farhelm-desktop >"$app/Contents/MacOS/farhelm-desktop"
        ;;
      installed-new)
        mkdir -p "$app/Contents/Versions/1.2.4"
        tar -xzf "$WWW/good-v2/farhelm-aarch64-apple-darwin.tar.gz" -O >"$app/Contents/Versions/1.2.4/farhelm"
        chmod 755 "$app/Contents/Versions/1.2.4/farhelm"
        tar -xzf "$WWW/good-v2/farhelm-desktop-aarch64-apple-darwin.tar.gz" -O \
          farhelm-desktop-aarch64-apple-darwin/farhelm-desktop >"$app/Contents/MacOS/farhelm-desktop"
        printf '1.2.4\n' >"$app/Contents/Versions/installed"
        ;;
    esac
    seed_installing "$app"
    check "interrupted ($seeded, $runner): the seeded record says installing" [ "$(record_state "$app")" = installing ]
    if [ "$runner" = updater ]; then
      run_install "$MAC_TOOLS" "$home" "$BASE/good-v2" 1.2.4 FARHELM_INSTALL_SUMS_FILE="$WORKDIR/good-v2-sums"
    else
      run_install "$MAC_TOOLS" "$home" "$BASE/good-v2" 1.2.4
    fi
    check "interrupted ($seeded, $runner): the rerun exits 0" [ "$RC" -eq 0 ]
    check "interrupted ($seeded, $runner): the record says complete" [ "$(record_state "$app")" = complete ]
    check "interrupted ($seeded, $runner): 1.2.4 is Installed with its Info.plist" \
      [ "$(cat "$app/Contents/Versions/installed") $(plist_version "$app")" = "1.2.4 1.2.4" ]
    check "interrupted ($seeded, $runner): the app is launchable" app_launchable "$app"
    check "interrupted ($seeded, $runner): nothing is left beside the app" \
      [ "$(find "$home/Applications" -mindepth 1 -maxdepth 1 | wc -l)" -eq 1 ]
  done
done

# ===========================================================================
# Scenario: an update repairs what an interrupted uninstall or a killed
# installer left. Why: an uninstall stopped after removing the icon's
# folder, or an installer killed between copying a file beside its
# destination and renaming it, must not leave an app that no later update
# can fix and that uninstall refuses as foreign.
# ===========================================================================
echo
echo "== update: repairing leftovers =="
HOME_REPAIR="$WORKDIR/home-repair"
mkdir -p "$HOME_REPAIR"
run_install "$MAC_TOOLS" "$HOME_REPAIR" "$BASE/good" 1.2.3
REPAIR_APP="$HOME_REPAIR/Applications/Farhelm.app"
rm -rf "$REPAIR_APP/Contents/Resources" "$REPAIR_APP/Contents/MacOS/farhelm-desktop"
printf 'half copied\n' >"$REPAIR_APP/Contents/MacOS/.farhelm-new.4242.farhelm-desktop"
printf 'half copied\n' >"$REPAIR_APP/Contents/.farhelm-new.4242.Info.plist"
ln -s /nonexistent "$REPAIR_APP/Contents/MacOS/.farhelm-new.4243.link"
rm -f "$REPAIR_APP/Contents/Info.plist"
mkdir -p "$REPAIR_APP/Contents/Versions/1.2.4"
run_install "$MAC_TOOLS" "$HOME_REPAIR" "$BASE/good-v2" 1.2.4
check "repair: the update exits 0" [ "$RC" -eq 0 ]
check "repair: the app is launchable again" app_launchable "$REPAIR_APP"
check "repair: the icon is back" [ -f "$REPAIR_APP/Contents/Resources/Farhelm.icns" ]
check "repair: a killed run's half-copied files are gone" \
  [ -z "$(find "$REPAIR_APP" -name '.farhelm-new.4242.*')" ]
check "repair: a symlink with a staging-like name is not the installer's and stays" \
  [ -L "$REPAIR_APP/Contents/MacOS/.farhelm-new.4243.link" ]
check "repair: a version folder without its farhelm is completed" \
  [ "$(forward "$REPAIR_APP/Contents/Versions/1.2.4/farhelm" --version)" = "farhelm 1.2.4" ]
rm -f "$REPAIR_APP/Contents/MacOS/.farhelm-new.4243.link"

# ===========================================================================
# Scenario: an update refuses to write through a symlinked folder of the app.
# Why: creating a folder or renaming a file into one follows a symlink, so a
# linked Contents, MacOS, Resources, Versions or version folder (or a linked
# app) would send the update's writes somewhere else entirely. R-BEPD8
# forbids symlinks redirecting uninstall's removal, and the installer must
# not do the opposite. Each case links one folder to a copy elsewhere holding
# a sentinel; the update must refuse, name the link, and change nothing on
# either side of it.
# ===========================================================================
echo
echo "== update: refusing symlinked app folders =="
# content_snapshot DIR: every file under DIR with its checksum, and every
# symlink with its target, so a file whose bytes were rewritten in place (a
# replaced program or icon) shows up as a change, which a listing of names
# and types would miss.
content_snapshot() {
  find "$1" -type f -exec cksum {} + | sort
  find "$1" -type l -exec sh -c 'for l; do printf "%s -> %s\n" "$l" "$(readlink "$l")"; done' _ {} + | sort
}
# links_to_sentinel PATH: PATH is a symlink whose target holds the sentinel.
links_to_sentinel() { [ -L "$1" ] && [ -f "$1/sentinel" ]; }
for linked in app Contents MacOS Resources Versions version; do
  home="$WORKDIR/home-linked-$linked"
  mkdir -p "$home"
  run_install "$MAC_TOOLS" "$home" "$BASE/good" 1.2.3
  check "linked $linked: setup install exits 0" [ "$RC" -eq 0 ]
  app="$home/Applications/Farhelm.app"
  elsewhere="$WORKDIR/elsewhere-$linked"
  case "$linked" in
    app) path="$app" ;;
    Contents) path="$app/Contents" ;;
    version) path="$app/Contents/Versions/1.2.4" ;;
    *) path="$app/Contents/$linked" ;;
  esac
  if [ "$linked" = version ]; then
    mkdir -p "$elsewhere"
  else
    mv "$path" "$elsewhere"
  fi
  printf 'not the installer'"'"'s\n' >"$elsewhere/sentinel"
  ln -s "$elsewhere" "$path"
  before_elsewhere=$(content_snapshot "$elsewhere")
  before_apps=$(content_snapshot "$home/Applications")
  before_installed=$(cat "$app/Contents/Versions/installed")
  check "linked $linked: premise: the folder is a symlink to the sentinel's folder" \
    links_to_sentinel "$path"
  run_install "$MAC_TOOLS" "$home" "$BASE/good-v2" 1.2.4
  check "linked $linked: the update refuses" [ "$RC" -eq 1 ]
  check "linked $linked: the refusal names the link" contains "$ERR" "$path is a symbolic link"
  check "linked $linked: the sentinel survives" [ "$(cat "$elsewhere/sentinel")" = "not the installer's" ]
  check "linked $linked: nothing behind the link changed, bytes included" \
    [ "$(content_snapshot "$elsewhere")" = "$before_elsewhere" ]
  check "linked $linked: nothing on the app's side of the link changed either" \
    [ "$(content_snapshot "$home/Applications")" = "$before_apps" ]
  check "linked $linked: the link is still the same link" [ "$(readlink "$path")" = "$elsewhere" ]
  check "linked $linked: the Installed record is unchanged" \
    [ "$(cat "$app/Contents/Versions/installed")" = "$before_installed" ]
  check "linked $linked: the lock was released" [ ! -e "$home/Applications/.farhelm-app.lock" ]
done

# A directory at a file destination makes mv succeed by placing the new
# program inside it. Refusal must happen before any app bytes or version
# records change, including when the directory lives outside the app.
for shape in directory symlink; do
  home="$WORKDIR/home-program-$shape"
  mkdir -p "$home"
  run_install "$MAC_TOOLS" "$home" "$BASE/good" 1.2.3
  check "program $shape: setup install exits 0" [ "$RC" -eq 0 ]
  app="$home/Applications/Farhelm.app"
  path="$app/Contents/MacOS/farhelm-desktop"
  check "program $shape: premise: the installed program is a regular file" [ -f "$path" ]
  check "program $shape: premise: the Installed record names 1.2.3" \
    [ "$(cat "$app/Contents/Versions/installed")" = 1.2.3 ]
  rm -f "$path"
  if [ "$shape" = symlink ]; then
    elsewhere="$WORKDIR/elsewhere-program"
    mkdir -p "$elsewhere"
    ln -s "$elsewhere" "$path"
  else
    elsewhere="$path"
    mkdir -p "$path"
  fi
  printf 'keep this sentinel\n' >"$elsewhere/sentinel"
  check "program $shape: premise: the destination is a directory" [ -d "$path" ]
  if [ "$shape" = symlink ]; then
    check "program $shape: premise: the link points to the sentinel's folder" links_to_sentinel "$path"
  else
    check "program $shape: premise: the directory is not a link" [ ! -L "$path" ]
  fi
  before_elsewhere=$(content_snapshot "$elsewhere")
  before_apps=$(content_snapshot "$home/Applications")
  run_install "$MAC_TOOLS" "$home" "$BASE/good-v2" 1.2.4
  check "program $shape: the update refuses" [ "$RC" -eq 1 ]
  check "program $shape: the refusal names the destination" contains "$ERR" "$path is a folder"
  check "program $shape: the sentinel survives" [ "$(cat "$elsewhere/sentinel")" = "keep this sentinel" ]
  check "program $shape: destination contents are unchanged, bytes included" \
    [ "$(content_snapshot "$elsewhere")" = "$before_elsewhere" ]
  check "program $shape: nothing under Applications changed, bytes included" \
    [ "$(content_snapshot "$home/Applications")" = "$before_apps" ]
  check "program $shape: the Installed record still names 1.2.3" \
    [ "$(cat "$app/Contents/Versions/installed")" = 1.2.3 ]
  check "program $shape: the lock was released" [ ! -e "$home/Applications/.farhelm-app.lock" ]
done

# A regular file where the new version's folder belongs is refused the same
# way, and kept: an update used to move it aside and delete it as if it were
# an incomplete version.
home="$WORKDIR/home-file-version"
mkdir -p "$home"
run_install "$MAC_TOOLS" "$home" "$BASE/good" 1.2.3
check "file version: setup install exits 0" [ "$RC" -eq 0 ]
app="$home/Applications/Farhelm.app"
printf 'a file of the user'"'"'s\n' >"$app/Contents/Versions/1.2.4"
run_install "$MAC_TOOLS" "$home" "$BASE/good-v2" 1.2.4
check "file version: the update refuses" [ "$RC" -eq 1 ]
check "file version: the refusal names the file" contains "$ERR" "$app/Contents/Versions/1.2.4 is not a folder"
check "file version: the file keeps its bytes" [ "$(cat "$app/Contents/Versions/1.2.4")" = "a file of the user's" ]
check "file version: the Installed record is unchanged" [ "$(cat "$app/Contents/Versions/installed")" = 1.2.3 ]
check "file version: the lock was released" [ ! -e "$home/Applications/.farhelm-app.lock" ]

# ===========================================================================
# Scenario: the forwarder's contract. Why: every session Farhelm started
# holds the forwarder's path in its hook command lines, reporter variables
# and PATH, so what it runs, and that it passes everything through unchanged
# and replaces itself with the program, is relied on by sessions that
# outlive any one version (SHARED/mac-bundle-layout.md, R-JGSPR). A synthetic
# bundle holds the installed forwarder and versions whose farhelm reports
# its arguments, environment, stdin, pid and exit.
#
# The forwarder also claims a version before starting it, by running that
# version's farhelm once as `internal version-lock 8` (the real lock is the
# Rust side's, tested there; here only the shell protocol is). The probe
# answers that claim with $HELPER_EXIT (default 0, "held"), after trying to
# swallow stdin and printing noise on both streams, so the cases below can
# prove the claim never touches the caller's streams. In a normal run it
# reports whether it was handed descriptor 8 and FARHELM_VERSION_LOCK_FD.
# ===========================================================================
echo
echo "== the forwarder =="
FWD_APP="$WORKDIR/forwarder/Farhelm.app"
mkdir -p "$FWD_APP/Contents/MacOS"
cp "$APP1/Contents/MacOS/farhelm" "$FWD_APP/Contents/MacOS/farhelm"
for v in 7.0.0 8.0.0; do
  mkdir -p "$FWD_APP/Contents/Versions/$v"
  cat >"$FWD_APP/Contents/Versions/$v/farhelm" <<PROBEEOF
#!/bin/sh
if [ "\${1:-}" = internal ] && [ "\${2:-}" = version-lock ]; then
  cat >/dev/null
  echo "helper noise"
  echo "helper noise" >&2
  exit "\${HELPER_EXIT:-0}"
fi
if [ -n "\${PROBE_START_FILE:-}" ]; then printf '%s\n' "\$*" >"\$PROBE_START_FILE"; fi
echo "version $v"
echo "pid \$\$"
for arg in "\$@"; do printf 'arg [%s]\n' "\$arg"; done
printf 'lockfd [%s]\n' "\${FARHELM_VERSION_LOCK_FD-unset}"
if (exec 0<&8) 2>/dev/null; then echo "fd8 [open]"; else echo "fd8 [closed]"; fi
printf 'probe [%s]\n' "\${FORWARDER_PROBE-unset}"
env | grep -c '^farhelm_forwarder_' || true
if [ "\${1:-}" = stdin ]; then cat; fi
exit "\${PROBE_EXIT:-0}"
PROBEEOF
  chmod 755 "$FWD_APP/Contents/Versions/$v/farhelm"
done
printf '7.0.0\n' >"$FWD_APP/Contents/Versions/installed"
FWD="$FWD_APP/Contents/MacOS/farhelm"
FWD_STATE="$WORKDIR/forwarder/state"
mkdir -p "$FWD_STATE"

check "forwarder (no session): runs the Installed version" contains "$(forward "$FWD")" "version 7.0.0"
check "forwarder (session, no Running record): runs the Installed version" \
  contains "$(forward FARHELM_SUPERVISOR_SOCK="$FWD_STATE/supervisor.sock" "$FWD")" "version 7.0.0"
printf '8.0.0\n' >"$FWD_STATE/running-version"
check "forwarder (session with a Running record): runs the running version" \
  contains "$(forward FARHELM_SUPERVISOR_SOCK="$FWD_STATE/supervisor.sock" "$FWD")" "version 8.0.0"
# shellcheck disable=SC2016 # the literal $HOME is the point: it must reach the program unexpanded
FWD_ARGS=$(forward "$FWD" 'two words' "it's" '' '--flag=a "b"' '$HOME' '*')
check "forwarder: arguments pass through unchanged" [ "$(printf '%s\n' "$FWD_ARGS" | grep '^arg ')" = "arg [two words]
arg [it's]
arg []
arg [--flag=a \"b\"]
arg [\$HOME]
arg [*]" ]
check "forwarder: the environment passes through" \
  contains "$(forward FORWARDER_PROBE=kept "$FWD")" "probe [kept]"
check "forwarder: an unset variable stays unset" contains "$(forward "$FWD")" "probe [unset]"
check "forwarder: none of its own variables reach the program" \
  [ "$(forward "$FWD" | tail -n 1)" = 0 ]
check "forwarder: stdin passes through" [ "$(printf 'piped\n' | forward "$FWD" stdin | tail -n 1)" = piped ]
set +e
forward PROBE_EXIT=7 "$FWD" >/dev/null
FWD_RC=$?
set -e
check "forwarder: the program's exit status is the forwarder's" [ "$FWD_RC" -eq 7 ]
# Started directly, not through forward(): a backgrounded shell function is
# its own process, whose pid would not be the forwarder's.
env -i PATH=/usr/bin:/bin "$FWD" >"$WORKDIR/forwarder/pid.out" &
FWD_PID=$!
wait "$FWD_PID"
check "forwarder: replaces itself with the program (exec, same pid)" \
  [ "$(sed -n 's/^pid //p' "$WORKDIR/forwarder/pid.out")" = "$FWD_PID" ]
mkdir -p "$WORKDIR/forwarder/bin" "$WORKDIR/forwarder/links"
ln -s "$FWD" "$WORKDIR/forwarder/links/farhelm"
ln -s ../links/farhelm "$WORKDIR/forwarder/bin/farhelm"
check "forwarder: reached through a chain of symlinks, absolute and relative" \
  contains "$(forward "$WORKDIR/forwarder/bin/farhelm")" "version 7.0.0"
check "forwarder: reached by name on PATH" \
  contains "$(env -i PATH="$WORKDIR/forwarder/bin:/usr/bin:/bin" farhelm)" "version 7.0.0"
# The claim. A lock-aware farhelm is handed descriptor 8 and the variable
# naming it; one from before version locks (it rejects the claim with exit
# status 2) or on a filesystem that cannot lock (69) is started without
# either, as before; one that keeps asking to retry (75: its version is gone
# or being replaced) is not started at all after three tries. In every case
# the claim leaves the caller's streams alone.
FWD_CLAIMED=$(forward "$FWD")
check "forwarder (claim held): the program is handed the lock on descriptor 8" contains "$FWD_CLAIMED" "lockfd [8]"
check "forwarder (claim held): descriptor 8 is open in the program" contains "$FWD_CLAIMED" "fd8 [open]"
FWD_OLD=$(forward HELPER_EXIT=2 "$FWD")
check "forwarder (farhelm without version locks): still runs it" contains "$FWD_OLD" "version 7.0.0"
check "forwarder (farhelm without version locks): no lock variable" contains "$FWD_OLD" "lockfd [unset]"
check "forwarder (farhelm without version locks): descriptor 8 is closed" contains "$FWD_OLD" "fd8 [closed]"
check "forwarder (no lock support): runs it without a lock" \
  contains "$(forward HELPER_EXIT=69 "$FWD")" "lockfd [unset]"
check "forwarder: a lock variable from the caller never reaches an unlocked start" \
  contains "$(forward HELPER_EXIT=2 FARHELM_VERSION_LOCK_FD=5 "$FWD")" "lockfd [unset]"
FWD_ALL=$(printf 'piped\n' | forward "$FWD" stdin 2>&1)
check "forwarder: the claim prints nothing on either stream" not_contains "$FWD_ALL" "helper noise"
check "forwarder: the claim does not consume the caller's stdin" [ "$(printf '%s\n' "$FWD_ALL" | tail -n 1)" = piped ]
set +e
FWD_BUSY_ERR=$(forward HELPER_EXIT=75 "$FWD" 2>&1 >/dev/null)
FWD_RC=$?
set -e
check "forwarder (version stays busy): gives up with exit status 127" [ "$FWD_RC" -eq 127 ]
check "forwarder (version stays busy): says so in one line" \
  [ "$FWD_BUSY_ERR" = "farhelm: could not start version 7.0.0 of Farhelm; it is being updated or uninstalled. Run the command again." ]

# The real reporter can exit quietly under its own lock. The probe marks entry before any such check.
FWD_MARKER="$FWD_STATE/callback-started"
check "forwarder probe starts with no marker" [ ! -e "$FWD_MARKER" ]
set +e
FWD_REPORT=$(forward HELPER_EXIT=75 PROBE_START_FILE="$FWD_MARKER" "$FWD" custom-agent report-conversation --id conv 2>&1)
FWD_RC=$?
set -e
check "forwarder (busy custom reporter): succeeds quietly" [ "$FWD_RC:$FWD_REPORT" = "0:" ]
check "forwarder (busy custom reporter): never starts the callback" [ ! -e "$FWD_MARKER" ]
check "forwarder (claimed custom reporter): succeeds" \
  forward PROBE_START_FILE="$FWD_MARKER" "$FWD" custom-agent report-conversation --id conv
check "forwarder (claimed custom reporter): starts the callback with its arguments" \
  [ "$(cat "$FWD_MARKER" 2>/dev/null || true)" = "custom-agent report-conversation --id conv" ]

# A lone --help or -h is a person asking for the reporter's help, which farhelm prints, so the forwarder keeps its
# output; every other shape stays the quiet callback, however help-like.
for help in --help -h; do
  check "forwarder (report-conversation $help alone): keeps the program's output" \
    contains "$(forward "$FWD" custom-agent report-conversation "$help" 2>&1)" "arg [$help]"
done
check "forwarder (report-conversation --id --help): stays quiet" \
  [ -z "$(forward "$FWD" custom-agent report-conversation --id --help 2>&1)" ]
check "forwarder (report-conversation --help --id conv): stays quiet" \
  [ -z "$(forward "$FWD" custom-agent report-conversation --help --id conv 2>&1)" ]

# An agent hook runs on the agent's terminal, which would show the forwarder's line or its status as a hook error, so a
# hook for which no version can be chosen or claimed exits 0 without a word (R-YMYVG). Antigravity still gets the empty
# answer it expects from every hook. The record that cannot be opened stands for one that goes between the forwarder's
# test for it and its read: only the shell itself reports that, so an ordinary command must print the forwarder's line
# and nothing else.
FWD_INSTALLED="$FWD_APP/Contents/Versions/installed"
for state in busy missing unreadable; do
  FWD_HELPER_EXIT=0
  case $state in
    busy) FWD_HELPER_EXIT=75 ;;
    missing) mv "$FWD_INSTALLED" "$FWD_INSTALLED.away" ;;
    unreadable) chmod 000 "$FWD_INSTALLED" ;;
  esac
  if [ "$state" = unreadable ] && [ -r "$FWD_INSTALLED" ]; then
    # Root opens any file, so the case cannot be built. The harness normally runs as an ordinary user.
    echo "SKIPPED: forwarder hooks with an unreadable Installed record (running as root)"
    chmod 644 "$FWD_INSTALLED"
    continue
  fi
  set +e
  FWD_CLAUDE=$(forward HELPER_EXIT="$FWD_HELPER_EXIT" "$FWD" internal hook --vendor claude --announce 2>&1)
  FWD_CLAUDE_RC=$?
  FWD_GOOSE=$(forward HELPER_EXIT="$FWD_HELPER_EXIT" "$FWD" internal goose-hook 2>&1)
  FWD_GOOSE_RC=$?
  FWD_ANTIGRAVITY=$(forward HELPER_EXIT="$FWD_HELPER_EXIT" "$FWD" internal hook --vendor antigravity --announce 2>&1)
  FWD_ANTIGRAVITY_RC=$?
  FWD_OTHER=$(forward HELPER_EXIT="$FWD_HELPER_EXIT" "$FWD" internal stdio 2>&1 >/dev/null)
  FWD_OTHER_RC=$?
  set -e
  case $state in
    missing) mv "$FWD_INSTALLED.away" "$FWD_INSTALLED" ;;
    unreadable) chmod 644 "$FWD_INSTALLED" ;;
  esac
  check "forwarder ($state, Claude hook): exits 0 in silence" [ "$FWD_CLAUDE_RC:$FWD_CLAUDE" = "0:" ]
  check "forwarder ($state, Goose hook): exits 0 in silence" [ "$FWD_GOOSE_RC:$FWD_GOOSE" = "0:" ]
  check "forwarder ($state, Antigravity hook): exits 0 with only the empty answer" \
    [ "$FWD_ANTIGRAVITY_RC:$FWD_ANTIGRAVITY" = "0:{}" ]
  check "forwarder ($state, another command): still fails" [ "$FWD_OTHER_RC" -eq 127 ]
  check "forwarder ($state, another command): prints only its own line" \
    [ "$(printf '%s\n' "$FWD_OTHER" | grep -c '')" -eq 1 ]
  # Compared at the start of the line: the shell's own error has the forwarder's path before "farhelm: ".
  check "forwarder ($state, another command): the line is the forwarder's" \
    [ "${FWD_OTHER#farhelm: }" != "$FWD_OTHER" ]
done
check "forwarder (a hook that starts): keeps its output and arguments" \
  contains "$(forward "$FWD" internal hook --vendor antigravity)" "arg [antigravity]"

# A Running record that names a version which is gone means the supervisor
# that wrote it is not running any more, so the forwarder uses the Installed
# version rather than failing.
printf '9.9.9\n' >"$FWD_STATE/running-version"
check "forwarder (Running names a missing version): falls back to the Installed version" \
  contains "$(forward FARHELM_SUPERVISOR_SOCK="$FWD_STATE/supervisor.sock" "$FWD")" "version 7.0.0"
printf '9.9.9\n' >"$FWD_APP/Contents/Versions/installed"
set +e
FWD_MISSING_ERR=$(forward "$FWD" 2>&1 >/dev/null)
FWD_RC=$?
set -e
printf '7.0.0\n' >"$FWD_APP/Contents/Versions/installed"
check "forwarder (Installed names a missing version): exits non-zero" [ "$FWD_RC" -ne 0 ]
check "forwarder (Installed names a missing version): says so in one line" \
  [ "$FWD_MISSING_ERR" = "farhelm: version 9.9.9 is not installed in $(cd -P "$FWD_APP/Contents/Versions" && pwd -P); reinstall Farhelm" ]
printf '../7.0.0\n' >"$FWD_STATE/running-version"
set +e
forward FARHELM_SUPERVISOR_SOCK="$FWD_STATE/supervisor.sock" "$FWD" >/dev/null 2>&1
FWD_RC=$?
set -e
check "forwarder: a version naming another path is refused" [ "$FWD_RC" -ne 0 ]
if command -v shellcheck >/dev/null 2>&1; then
  check "forwarder: the installed script passes shellcheck" shellcheck -s sh "$FWD"
fi

# ===========================================================================
# Scenario: layouts from before versioned apps cannot meet the upgrade floor.
# The real binary's distinct refusal must survive the shell handoff, with the
# old app and command copies intact so the user can remove them deliberately.
# ===========================================================================
echo
echo "== refusing layouts below the upgrade floor =="
HOME_OLD="$WORKDIR/home-old-layout"
seed_old_layout "$HOME_OLD" 1.2.3
OLD_BEFORE=$(find "$HOME_OLD" -type f -exec sha256sum {} \; | sort)
run_install "$MAC_TOOLS" "$HOME_OLD" "$BASE/good-v2" 1.2.4
check "old layout: the shell preserves the dedicated floor status" [ "$RC" -eq 76 ]
check "old layout: the refusal explains its age" contains "$ERR" "too old to update"
check "old layout: the remedy uninstalls first" contains "$ERR" "farhelm uninstall"
check "old layout: the remedy keeps data" contains "$ERR" "data stays on disk"
check "old layout: app and command copies are untouched" \
  [ "$(find "$HOME_OLD" -type f -exec sha256sum {} \; | sort)" = "$OLD_BEFORE" ]

HOME_LEGACY="$WORKDIR/home-legacy-bundle"
seed_old_layout "$HOME_LEGACY" 1.2.3 legacy
LEGACY_BEFORE=$(find "$HOME_LEGACY" -type f -exec sha256sum {} \; | sort)
run_install "$MAC_TOOLS" "$HOME_LEGACY" "$BASE/good-v2" 1.2.4
check "recordless legacy bundle: dedicated floor refusal" [ "$RC" -eq 76 ]
check "recordless legacy bundle: manual fallback when uninstall cannot run" contains "$ERR" "uninstall is unavailable"
check "recordless legacy bundle: all files are preserved" \
  [ "$(find "$HOME_LEGACY" -type f -exec sha256sum {} \; | sort)" = "$LEGACY_BEFORE" ]

HOME_LEGACY_EXTRA="$WORKDIR/home-legacy-extra"
seed_old_layout "$HOME_LEGACY_EXTRA" 1.2.3 legacy
printf 'mine\n' >"$HOME_LEGACY_EXTRA/Applications/Farhelm.app/Contents/notes"
LEGACY_EXTRA_BEFORE=$(find "$HOME_LEGACY_EXTRA" -type f -exec sha256sum {} \; | sort)
run_install "$MAC_TOOLS" "$HOME_LEGACY_EXTRA" "$BASE/good-v2" 1.2.4
check "legacy shape plus a user file: refused" [ "$RC" -eq 1 ]
check "legacy shape plus a user file: the refusal says why" contains "$ERR" "is not an app bundle this installer built"
check "legacy shape plus a user file: nothing changed" \
  [ "$(find "$HOME_LEGACY_EXTRA" -type f -exec sha256sum {} \; | sort)" = "$LEGACY_EXTRA_BEFORE" ]

HOME_OTHER_DIR="$WORKDIR/home-other-dir"
seed_old_layout "$HOME_OTHER_DIR" 1.2.3
python3 - "$HOME_OTHER_DIR/Applications/Farhelm.app/Contents/.farhelm-installation" <<'PY'
import sys
path = sys.argv[1]
fields = open(path, "rb").read().split(b"\0")
fields[1] = b"/elsewhere/bin"
open(path, "wb").write(b"\0".join(fields))
PY
OTHER_DIR_BEFORE=$(find "$HOME_OTHER_DIR" -type f -exec sha256sum {} \; | sort)
run_install "$MAC_TOOLS" "$HOME_OTHER_DIR" "$BASE/good-v2" 1.2.4
check "old bundle recorded for another directory: refused" [ "$RC" -eq 1 ]
check "old bundle recorded for another directory: nothing changed" \
  [ "$(find "$HOME_OTHER_DIR" -type f -exec sha256sum {} \; | sort)" = "$OTHER_DIR_BEFORE" ]

# ===========================================================================
# Scenario: an app bundle this installer did not build is the user's, and
# a refusal changes nothing at all. Why: R-S8460 (a file
# is not destroyed because its name matches), and since the app is the
# whole installation there is nothing else to install first.
# ===========================================================================
echo
echo "== a foreign Farhelm.app =="
HOME_FOREIGN="$WORKDIR/home-foreign"
mkdir -p "$HOME_FOREIGN/Applications/Farhelm.app/Contents"
cat >"$HOME_FOREIGN/Applications/Farhelm.app/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
	<key>CFBundleIdentifier</key><string>com.example.unrelated</string>
</dict></plist>
EOF
run_install "$MAC_TOOLS" "$HOME_FOREIGN" "$BASE/good" 1.2.3
check "foreign Farhelm.app: refused" [ "$RC" -eq 1 ]
check "foreign Farhelm.app: the refusal names the bundle" contains "$ERR" "Farhelm.app exists and is not an app bundle this installer built"
check "foreign Farhelm.app: the user's bundle is untouched" \
  contains "$(cat "$HOME_FOREIGN/Applications/Farhelm.app/Contents/Info.plist")" "com.example.unrelated"
check "foreign Farhelm.app: no Terminal link was created" [ ! -e "$HOME_FOREIGN/.local/bin/farhelm" ]
check "foreign Farhelm.app: the lock was released" [ ! -e "$HOME_FOREIGN/Applications/.farhelm-app.lock" ]

# A current-layout record that names another link folder (one that exists
# elsewhere, say ~/dotfiles/bin when ~/.local/bin was a symlink to it) is
# still this installation's: the app's location is fixed, and the installer
# only ever records this home's link.
HOME_OTHER_LINK="$WORKDIR/home-other-link"
mkdir -p "$HOME_OTHER_LINK"
run_install "$MAC_TOOLS" "$HOME_OTHER_LINK" "$BASE/good" 1.2.3
check "other-link record setup: install exits 0" [ "$RC" -eq 0 ]
mkdir -p "$WORKDIR/other-link-bin"
printf 'farhelm-app-v2\000%s/farhelm\000' "$(cd -P "$WORKDIR/other-link-bin" && pwd -P)" \
  >"$HOME_OTHER_LINK/Applications/Farhelm.app/Contents/.farhelm-installation"
run_install "$MAC_TOOLS" "$HOME_OTHER_LINK" "$BASE/good-v2" 1.2.4
check "other-link record: accepted, since the fixed app can only be this home's" [ "$RC" -eq 0 ]
check "other-link record: rewritten to name this home's link" assert_current_record "$HOME_OTHER_LINK"

# The bin directory moved under the installation: ~/.local/bin is now a
# symlink to where it went, so the recorded link's folder resolves here.
# Why: without this, every later update refused the app as foreign and
# only deleting it by hand recovered.
HOME_MOVED_BIN="$WORKDIR/home-moved-bin"
mkdir -p "$HOME_MOVED_BIN"
run_install "$MAC_TOOLS" "$HOME_MOVED_BIN" "$BASE/good" 1.2.3
check "moved bin directory setup: install exits 0" [ "$RC" -eq 0 ]
mv "$HOME_MOVED_BIN/.local/bin" "$HOME_MOVED_BIN/bin-moved"
ln -s ../bin-moved "$HOME_MOVED_BIN/.local/bin"
run_install "$MAC_TOOLS" "$HOME_MOVED_BIN" "$BASE/good-v2" 1.2.4
check "moved bin directory: the update exits 0" [ "$RC" -eq 0 ]
check "moved bin directory: the record now names the resolved link" assert_current_record "$HOME_MOVED_BIN"

# The recorded link's folder no longer exists at all (a renamed home).
HOME_RENAMED="$WORKDIR/home-renamed"
mkdir -p "$HOME_RENAMED"
run_install "$MAC_TOOLS" "$HOME_RENAMED" "$BASE/good" 1.2.3
printf 'farhelm-app-v2\000/nonexistent/old-home/.local/bin/farhelm\000' \
  >"$HOME_RENAMED/Applications/Farhelm.app/Contents/.farhelm-installation"
run_install "$MAC_TOOLS" "$HOME_RENAMED" "$BASE/good-v2" 1.2.4
check "renamed home: the update exits 0" [ "$RC" -eq 0 ]
check "renamed home: the record now names this home's link" assert_current_record "$HOME_RENAMED"

# ===========================================================================
# Scenario: a release from before the side-by-side layout is refused before
# anything changes. Why: its desktop app would start its supervisor from its
# sibling, which in this layout is the forwarder.
# ===========================================================================
echo
echo "== a release from before the layout =="
HOME_PRELAYOUT="$WORKDIR/home-prelayout"
mkdir -p "$HOME_PRELAYOUT"
run_install "$MAC_TOOLS" "$HOME_PRELAYOUT" "$BASE/prelayout" 1.2.4
check "pre-layout release: refused" [ "$RC" -eq 1 ]
check "pre-layout release: the refusal names it" \
  contains "$ERR" "❌ Farhelm 1.2.4 is too old for this installer: it cannot be updated while it runs."
check "pre-layout release: no app" [ ! -e "$HOME_PRELAYOUT/Applications/Farhelm.app" ]
check "pre-layout release: no Terminal link" [ ! -e "$HOME_PRELAYOUT/.local/bin/farhelm" ]
check "pre-layout release: no staging left" [ -z "$(find "$HOME_PRELAYOUT" -name '.farhelm*')" ]
PRELAYOUT_BEFORE=$(find "$HOME1" -type f -exec sha256sum {} \; | sort)
run_install "$MAC_TOOLS" "$HOME1" "$BASE/prelayout" 1.2.4
check "pre-layout release over an installation: refused" [ "$RC" -eq 1 ]
check "pre-layout release over an installation: every file is unchanged" \
  [ "$(find "$HOME1" -type f -exec sha256sum {} \; | sort)" = "$PRELAYOUT_BEFORE" ]

# A release whose desktop archive predates the icon cannot satisfy the app
# contract either, and is refused the same way.
build_good_release "$WWW/good-preicon" 1.2.3
build_archive "$WWW/good-preicon/farhelm-desktop-aarch64-apple-darwin.tar.gz" \
  farhelm-desktop aarch64-apple-darwin "farhelm-desktop 1.2.3" no-icns
(cd "$WWW/good-preicon" && sha256sum -- *.tar.gz >SHA256SUMS)
HOME_PREICON="$WORKDIR/home-preicon"
mkdir -p "$HOME_PREICON"
run_install "$MAC_TOOLS" "$HOME_PREICON" "$BASE/good-preicon" 1.2.3
check "pre-icon release is refused" [ "$RC" -eq 1 ]
check "pre-icon release names the too-old release" \
  contains "$ERR" "❌ Farhelm 1.2.3 is too old for this installer: it has no Mac app."
check "pre-icon release creates no bundle" [ ! -e "$HOME_PREICON/Applications/Farhelm.app" ]

# ===========================================================================
# Scenario: the bin directory. Why: ~/.local/bin/farhelm is only a link
# now, but a file of the user's own at that name must survive under a
# visible name, a directory there must not be touched, and a farhelm-desktop
# of the user's own is not the installer's to remove.
# ===========================================================================
echo
echo "== the bin directory =="
kept_files() { find "$1" -maxdepth 1 -name 'farhelm.replaced-*' | sort; }

HOME_K1="$WORKDIR/home-k1"
INSTALL_K1="$HOME_K1/.local/bin"
mkdir -p "$INSTALL_K1"
printf '#!/bin/sh\necho my own wrapper\n' >"$INSTALL_K1/farhelm"
K1_OWN=$(cat "$INSTALL_K1/farhelm")
# Pin a supported shell for the exact text, including basename's treatment of trailing slashes.
run_install "$TOOLCHAIN_FULL" "$HOME_K1" "$BASE/good" 1.2.3 SHELL=/bin/bash/
check "K1 (the user's own farhelm): the install exits 0" [ "$RC" -eq 0 ]
K1_KEPT=$(kept_files "$INSTALL_K1")
check "K1: exactly one kept copy exists" [ "$(printf '%s\n' "$K1_KEPT" | grep -c .)" -eq 1 ]
check "K1: the kept copy is the user's file byte-for-byte" [ "$(cat "$K1_KEPT")" = "$K1_OWN" ]
check "K1: farhelm is now the Terminal link" [ -L "$INSTALL_K1/farhelm" ]
K1_EXPECTED="✅ Farhelm 1.2.3 is installed.

   Open Farhelm from Spotlight or ~/Applications.
   Keep Farhelm in Applications in your home folder for updates.

💬 I'd love to hear what you think, even a quick throwaway
   comment. In Farhelm, click ? at the foot of the navigation
   rail and choose Send feedback; it comes privately to me, the
   maintainer. If you'd rather discuss it in the open, file a
   GitHub issue at https://github.com/scode/farhelm/issues instead.

ℹ️  ~/.local/bin/farhelm was not installed by this installer, so it was renamed
   to ~/.local/bin/${K1_KEPT##*/} - farhelm installation still
   proceeded.

   To uninstall later, run: ~/.local/bin/farhelm uninstall"
check "K1: exact fresh-install report and kept-file placement" [ "$OUT" = "$K1_EXPECTED" ]
run_install "$TOOLCHAIN_FULL" "$HOME_K1" "$BASE/good" 1.2.3
check "K2 (an update over the link): exits 0" [ "$RC" -eq 0 ]
check "K2: no new kept copy" [ "$(kept_files "$INSTALL_K1")" = "$K1_KEPT" ]
check "K2: the closing message mentions no kept copy" not_contains "$OUT" "was not installed by this installer"

HOME_K3="$WORKDIR/home-k3"
seed_old_layout "$HOME_K3" 1.2.3
# Keep the old command receipts but remove the app, as manual recovery does.
# A fresh install still has to preserve a command edited since that receipt;
# keeping the legacy app here would exercise only the earlier floor refusal.
rm -rf "$HOME_K3/Applications/Farhelm.app"
check "K3 premise: no old app remains" [ ! -e "$HOME_K3/Applications/Farhelm.app" ]
printf '#!/bin/sh\necho edited since\n' >"$HOME_K3/.local/bin/farhelm"
run_install "$TOOLCHAIN_FULL" "$HOME_K3" "$BASE/good-v2" 1.2.4
check "K3 (an old-layout command edited since): the fresh install exits 0" [ "$RC" -eq 0 ]
check "K3: the edited file is kept" [ "$(cat "$(kept_files "$HOME_K3/.local/bin")")" = "#!/bin/sh
echo edited since" ]

HOME_K4="$WORKDIR/home-k4"
mkdir -p "$HOME_K4/.local/bin"
printf 'my own desktop\n' >"$HOME_K4/.local/bin/farhelm-desktop"
run_install "$TOOLCHAIN_FULL" "$HOME_K4" "$BASE/good" 1.2.3
check "K4 (the user's own farhelm-desktop): the install exits 0" [ "$RC" -eq 0 ]
check "K4: the user's farhelm-desktop is untouched" [ "$(cat "$HOME_K4/.local/bin/farhelm-desktop")" = "my own desktop" ]

# An unreadable file proves nothing about ownership, so it is kept too; it
# must not abort the install. Root reads mode-000 files anyway, so the
# premise only holds for an ordinary user.
if [ "$(id -u)" -ne 0 ]; then
  HOME_K5="$WORKDIR/home-k5"
  INSTALL_K5="$HOME_K5/.local/bin"
  mkdir -p "$INSTALL_K5"
  printf 'unreadable\n' >"$INSTALL_K5/farhelm"
  chmod 000 "$INSTALL_K5/farhelm"
  check "K5 premise: the existing farhelm cannot be read" [ ! -r "$INSTALL_K5/farhelm" ]
  run_install "$TOOLCHAIN_FULL" "$HOME_K5" "$BASE/good" 1.2.3
  check "K5 (unreadable file): the install exits 0" [ "$RC" -eq 0 ]
  K5_KEPT=$(kept_files "$INSTALL_K5")
  check "K5: a kept copy exists" [ -n "$K5_KEPT" ]
  chmod 600 "$K5_KEPT"
  check "K5: the kept copy keeps its bytes" [ "$(cat "$K5_KEPT")" = "unreadable" ]
fi

HOMEDIRDEST="$WORKDIR/homedirdest"
INSTALLDIRDEST="$HOMEDIRDEST/.local/bin"
mkdir -p "$INSTALLDIRDEST/farhelm"
echo "sentinel" >"$INSTALLDIRDEST/farhelm/keepme"
run_install "$TOOLCHAIN_FULL" "$HOMEDIRDEST" "$BASE/good" 1.2.3
check "a directory at ~/.local/bin/farhelm: exits 1" [ "$RC" -ne 0 ]
check "a directory at ~/.local/bin/farhelm: names the problem" contains "$ERR" "is a directory"
check "a directory at ~/.local/bin/farhelm: its contents are untouched" \
  [ "$(cat "$INSTALLDIRDEST/farhelm/keepme")" = "sentinel" ]
check "a directory at ~/.local/bin/farhelm: the app itself is installed" \
  app_launchable "$HOMEDIRDEST/Applications/Farhelm.app"

# ===========================================================================
# Scenario: the bundle lock. Why: two installers must not change the same
# bundle at once, and a lock found held (or left by an interrupted run,
# which nothing can tell apart) refuses with nothing changed.
# ===========================================================================
echo
echo "== the bundle lock =="
HOME_LOCKED="$WORKDIR/home-locked"
mkdir -p "$HOME_LOCKED"
run_install "$MAC_TOOLS" "$HOME_LOCKED" "$BASE/good" 1.2.3
check "bundle lock setup: install exits 0" [ "$RC" -eq 0 ]
mkdir "$HOME_LOCKED/Applications/.farhelm-app.lock"
LOCKED_BEFORE=$(find "$HOME_LOCKED" -type f -exec sha256sum {} \; | sort)
run_install "$MAC_TOOLS" "$HOME_LOCKED" "$BASE/good-v2" 1.2.4
check "a held bundle lock: refused" [ "$RC" -eq 1 ]
check "a held bundle lock: the refusal names the lock" contains "$ERR" "$HOME_LOCKED/Applications/.farhelm-app.lock"
check "a held bundle lock: nothing changed" \
  [ "$(find "$HOME_LOCKED" -type f -exec sha256sum {} \; | sort)" = "$LOCKED_BEFORE" ]
check "a held bundle lock: the lock is left in place" [ -d "$HOME_LOCKED/Applications/.farhelm-app.lock" ]


# ===========================================================================
# Scenario: redirect chain (F1) -- the SAME fresh-install assertions, but
# every request answers 302 first. If SHA256SUMS's download does not follow
# redirects, this fails exactly the way F1 described: a generic download
# error before anything is verified.
# ===========================================================================
echo
echo "== fresh install through a 302 redirect chain (F1) =="
HOME_REDIRECT="$WORKDIR/home-redirect"
INSTALL_REDIRECT="$HOME_REDIRECT/.local/bin"
mkdir -p "$HOME_REDIRECT"
run_install "$TOOLCHAIN_FULL" "$HOME_REDIRECT" "$BASE/redirect" 1.2.3
check "redirect-chain install exits 0" [ "$RC" -eq 0 ]
check "redirect-chain install produced a working farhelm" contains "$(forward "$INSTALL_REDIRECT/farhelm" --version 2>/dev/null || true)" "farhelm 1.2.3"

# ===========================================================================
# Scenario: Apple silicon under Rosetta (F12) -- `uname -m` reports
# `x86_64` (the CURRENT process is translated) while `sysctl -n
# hw.optional.arm64` confirms the underlying hardware is Apple silicon;
# the arm64 assets must be installed. A genuine Intel Mac (the sysctl
# absent or not "1") must still be rejected.
# ===========================================================================
echo
echo "== F12: Apple silicon under Rosetta =="
ROSETTA_TOOLS="$WORKDIR/toolchain-rosetta"
mkdir -p "$ROSETTA_TOOLS"
cp -a "$TOOLCHAIN_FULL"/. "$ROSETTA_TOOLS/"
rm -f "$ROSETTA_TOOLS/uname" "$ROSETTA_TOOLS/sysctl"
cat >"$ROSETTA_TOOLS/uname" <<'EOF'
#!/bin/sh
case "$1" in
  -s) echo Darwin ;;
  -m) echo x86_64 ;;
esac
EOF
chmod 755 "$ROSETTA_TOOLS/uname"
cat >"$ROSETTA_TOOLS/sysctl" <<'EOF'
#!/bin/sh
case "$*" in
  "-n hw.optional.arm64") echo 1 ;;
esac
EOF
chmod 755 "$ROSETTA_TOOLS/sysctl"

HOMEROSETTA="$WORKDIR/homerosetta"
mkdir -p "$HOMEROSETTA"
run_install "$ROSETTA_TOOLS" "$HOMEROSETTA" "$BASE/good" 1.2.3
check "F12: Rosetta-shaped Darwin/x86_64 with arm64 hardware installs" [ "$RC" -eq 0 ]
check "F12: Rosetta-shaped install fetches the aarch64-apple-darwin assets (farhelm-desktop too)" \
  [ -x "$HOMEROSETTA/Applications/Farhelm.app/Contents/MacOS/farhelm-desktop" ]

INTEL_TOOLS="$WORKDIR/toolchain-intel"
mkdir -p "$INTEL_TOOLS"
cp -a "$ROSETTA_TOOLS"/. "$INTEL_TOOLS/"
rm -f "$INTEL_TOOLS/sysctl"
HOMEINTEL="$WORKDIR/homeintel"
mkdir -p "$HOMEINTEL"
run_install "$INTEL_TOOLS" "$HOMEINTEL" "$BASE/good" 1.2.3
check "F12: a genuine Intel Mac (no arm64 hardware sysctl) is still rejected" [ "$RC" -ne 0 ]
check "F12: genuine Intel Mac rejection explains the requirement" contains "$ERR" "Farhelm requires a Mac with Apple silicon. Intel Macs are not supported."

# ===========================================================================
# Scenario: 404 (no SHA256SUMS at all).
# ===========================================================================
echo
echo "== 404 (no SHA256SUMS) =="
HOME404="$WORKDIR/home404"
mkdir -p "$HOME404"
run_install "$TOOLCHAIN_FULL" "$HOME404" "$BASE/norelease" 1.2.3
check "404 exits 1" [ "$RC" -ne 0 ]
check "404 says the release is not published on the origin" \
  contains "$ERR" "v1.2.3 is not published on $BASE/norelease"
# The test origin's own "using FARHELM_INSTALL_TEST_BASE_URL" banner aside.
check "404 is one line" \
  [ "$(printf '%s\n' "$ERR" | grep -v '^using FARHELM_INSTALL_TEST_BASE_URL=' | grep -c .)" -eq 1 ]
check "404 downloaded nothing but the checksum request" \
  [ -z "$(grep 'norelease/' "$SERVER_LOG" | grep -v 'SHA256SUMS' || true)" ]
check "404 created nothing under HOME, not even the install directory" \
  [ -z "$(find "$HOME404" -mindepth 1 2>/dev/null)" ]
check "404 leaves the install dir with no leftover staging/lock dot-files" \
  [ -z "$(find "$HOME404/.local/bin" -maxdepth 1 -name '.farhelm-install.*' 2>/dev/null || true)" ]

# ===========================================================================
# Scenario: checksum mismatch.
# ===========================================================================
echo
echo "== checksum mismatch =="
HOMEBADSUM="$WORKDIR/homebadsum"
mkdir -p "$HOMEBADSUM"
run_install "$TOOLCHAIN_FULL" "$HOMEBADSUM" "$BASE/badchecksum" 1.2.3
check "checksum mismatch exits 1" [ "$RC" -ne 0 ]
check "checksum mismatch names the failure" contains "$ERR" "checksum mismatch"
check "checksum mismatch has the error prefix" contains "$ERR" "❌ farhelm-aarch64-apple-darwin.tar.gz: checksum mismatch"

# ===========================================================================
# Scenario: malformed archive -- two members named farhelm.
# ===========================================================================
echo
echo "== malformed archive: two members named farhelm =="
HOMETWO="$WORKDIR/hometwo"
mkdir -p "$HOMETWO"
run_install "$TOOLCHAIN_FULL" "$HOMETWO" "$BASE/twomember" 1.2.3
check "two-member archive exits 1" [ "$RC" -ne 0 ]
check "two-member archive names the count" contains "$ERR" "expected exactly 1"

# ===========================================================================
# Scenario: malformed archive -- a non-regular (symlink) member.
# ===========================================================================
echo
echo "== malformed archive: non-regular member =="
HOMENONREG="$WORKDIR/homenonreg"
mkdir -p "$HOMENONREG"
run_install "$TOOLCHAIN_FULL" "$HOMENONREG" "$BASE/nonregular" 1.2.3
check "non-regular member exits 1" [ "$RC" -ne 0 ]
check "non-regular member names the problem" contains "$ERR" "is not a regular file"

# ===========================================================================
# Scenario: tar lists the member by name but cannot produce its verbose
# (type) listing. The installer runs under `set -e`, and that listing's
# failure used to end the run right at the assignment, silently (tar's error
# is discarded), before the extraction step's named refusals could print. A
# `tar` shim fails only the verbose listing; every other use goes to the real
# one.
# ===========================================================================
echo
echo "== tar cannot list the member's type =="
TVFAIL_TOOLS="$WORKDIR/toolchain-tvfail"
mkdir -p "$TVFAIL_TOOLS"
cp -a "$TOOLCHAIN_FULL"/. "$TVFAIL_TOOLS/"
REAL_TAR=$(command -v tar)
rm -f "$TVFAIL_TOOLS/tar"
# shellcheck disable=SC2016 # $1 and $@ belong to the generated shim, not here
printf '#!/bin/sh\ncase "$1" in\n  tvzf) exit 2 ;;\nesac\nexec %s "$@"\n' "$REAL_TAR" \
  >"$TVFAIL_TOOLS/tar"
chmod 755 "$TVFAIL_TOOLS/tar"
HOMETVFAIL="$WORKDIR/hometvfail"
mkdir -p "$HOMETVFAIL"
run_install "$TVFAIL_TOOLS" "$HOMETVFAIL" "$BASE/good" 1.2.3
check "tv-listing failure exits 1" [ "$RC" -ne 0 ]
check "tv-listing failure is explained, not silent" contains "$ERR" "could not list"

# ===========================================================================
# Scenario: version normalization, including the -rc.N and -dev.N prereleases
# (D15). Both suffixes go through the same pattern, so both are driven here:
# a pattern edit that kept one and dropped the other would otherwise only
# show up when someone pinned a dev build for real.
# ===========================================================================
echo
echo "== version normalization =="
for spec in "1.2.3-rc.1" "v1.2.3-rc.1"; do
  HOMEV="$WORKDIR/homev-${spec//./-}"
  mkdir -p "$HOMEV"
  run_install "$TOOLCHAIN_FULL" "$HOMEV" "$BASE/prerelease" "$spec"
  check "FARHELM_VERSION=$spec exits 0" [ "$RC" -eq 0 ]
  check "FARHELM_VERSION=$spec normalizes to farhelm 1.2.3-rc.1" \
    contains "$(forward "$HOMEV/.local/bin/farhelm" --version 2>/dev/null || true)" "farhelm 1.2.3-rc.1"
done
for spec in "1.2.3-dev.1" "v1.2.3-dev.1"; do
  HOMEV="$WORKDIR/homev-${spec//./-}"
  mkdir -p "$HOMEV"
  run_install "$TOOLCHAIN_FULL" "$HOMEV" "$BASE/prerelease-dev" "$spec"
  check "FARHELM_VERSION=$spec exits 0" [ "$RC" -eq 0 ]
  check "FARHELM_VERSION=$spec normalizes to farhelm 1.2.3-dev.1" \
    contains "$(forward "$HOMEV/.local/bin/farhelm" --version 2>/dev/null || true)" "farhelm 1.2.3-dev.1"
done

# The 0.0.0-unreleased sentinel every build of main carries installs ONLY
# through the test-only base URL: test-uninstall.py depends on the first
# half, and the second half keeps the sentinel from ever being requested from
# GitHub, where no such release exists. Driven in both spellings because the
# acceptance is an exact string match rather than the pattern above.
for spec in "0.0.0-unreleased" "v0.0.0-unreleased"; do
  HOMEV="$WORKDIR/homev-${spec//./-}"
  mkdir -p "$HOMEV"
  run_install "$TOOLCHAIN_FULL" "$HOMEV" "$BASE/unreleased" "$spec"
  check "FARHELM_VERSION=$spec installs from the test base URL" [ "$RC" -eq 0 ]
  check "FARHELM_VERSION=$spec installs farhelm 0.0.0-unreleased" \
    contains "$(forward "$HOMEV/.local/bin/farhelm" --version 2>/dev/null || true)" "farhelm 0.0.0-unreleased"
done
HOMEUNREL="$WORKDIR/homeunreleased-nobase"
mkdir -p "$HOMEUNREL"
run_install "$TOOLCHAIN_FULL" "$HOMEUNREL" "" "0.0.0-unreleased"
check "FARHELM_VERSION=0.0.0-unreleased without the test base URL exits 1" [ "$RC" -ne 0 ]
check "FARHELM_VERSION=0.0.0-unreleased without the test base URL is a version error" \
  contains "$ERR" "is not X.Y.Z"

HOMEPLAIN="$WORKDIR/homeplain"
mkdir -p "$HOMEPLAIN"
run_install "$TOOLCHAIN_FULL" "$HOMEPLAIN" "$BASE/good" "1.2.3"
check "bare X.Y.Z (no leading v) installs" [ "$RC" -eq 0 ]
HOMEVPLAIN="$WORKDIR/homevplain"
mkdir -p "$HOMEVPLAIN"
run_install "$TOOLCHAIN_FULL" "$HOMEVPLAIN" "$BASE/good" "v1.2.3"
check "vX.Y.Z installs" [ "$RC" -eq 0 ]

# ===========================================================================
# Scenario: invalid FARHELM_VERSION values -- every one of these must fail
# WITHOUT making any network request (checked against the fixture server's
# request log, which must not grow).
# ===========================================================================
echo
echo "== invalid FARHELM_VERSION values =="
REQUESTS_BEFORE_INVALID=$(server_request_count)
INVALID_VERSIONS=(
  "abc"
  "1.2"
  "01.2.3"
  "1.2.3.4"
  "1.2.3-beta.1"
  $'1.2.3\nrm -rf /tmp/should-not-run'
)
i=0
for v in "${INVALID_VERSIONS[@]}"; do
  i=$((i + 1))
  HOMEINV="$WORKDIR/homeinv$i"
  mkdir -p "$HOMEINV"
  run_install "$TOOLCHAIN_FULL" "$HOMEINV" "$BASE/good" "$v"
  check "invalid FARHELM_VERSION #$i exits 1" [ "$RC" -ne 0 ]
  check "invalid FARHELM_VERSION #$i names the problem" contains "$ERR" "is not X.Y.Z"
  check "invalid FARHELM_VERSION #$i created no staging directory" \
    [ -z "$(find "$HOMEINV/.local/bin" -mindepth 1 -maxdepth 1 2>/dev/null || true)" ]
done
REQUESTS_AFTER_INVALID=$(server_request_count)
check "invalid FARHELM_VERSION values made zero network requests" \
  [ "$REQUESTS_BEFORE_INVALID" -eq "$REQUESTS_AFTER_INVALID" ]

# ===========================================================================
# Scenario: missing prerequisites, one tool at a time, via a PATH shim --
# each must fail by name, before any network request, and without creating
# a staging directory.
# ===========================================================================
echo
echo "== missing prerequisites =="
for missing in curl tar; do
  TOOLS_MISSING="$WORKDIR/toolchain-missing-$missing"
  make_toolchain "$TOOLS_MISSING" "$missing"
  HOMEM="$WORKDIR/homemissing-$missing"
  mkdir -p "$HOMEM"
  before=$(server_request_count)
  run_install "$TOOLS_MISSING" "$HOMEM" "$BASE/good" 1.2.3
  after=$(server_request_count)
  check "missing $missing exits 1" [ "$RC" -ne 0 ]
  check "missing $missing is named in the message" contains "$ERR" "$missing"
  check "missing $missing made no network request" [ "$before" -eq "$after" ]
  check "missing $missing created no staging directory" \
    [ -z "$(find "$HOMEM/.local/bin" -mindepth 1 -maxdepth 1 2>/dev/null || true)" ]
done

TOOLS_NO_CHECKSUM="$WORKDIR/toolchain-no-checksum"
make_toolchain "$TOOLS_NO_CHECKSUM" sha256sum shasum openssl
HOMENOSUM="$WORKDIR/homenosum"
mkdir -p "$HOMENOSUM"
# F21: prove this is refused BEFORE any network access or staging-directory
# creation, not merely that it fails eventually -- if checksum-tool
# detection ever moved after a download, this is what would catch it.
before_nosum=$(server_request_count)
run_install "$TOOLS_NO_CHECKSUM" "$HOMENOSUM" "$BASE/good" 1.2.3
after_nosum=$(server_request_count)
check "no checksum tool at all exits 1" [ "$RC" -ne 0 ]
check "no checksum tool names the requirement" contains "$ERR" "sha256sum-or-shasum-or-openssl"
check "no checksum tool made no network request" [ "$before_nosum" -eq "$after_nosum" ]
check "no checksum tool created no staging/lock/journal entry" \
  [ -z "$(find "$HOMENOSUM/.local/bin" -mindepth 1 -maxdepth 1 2>/dev/null || true)" ]

# Each supported checksum-tool fallback completes a real install on its own.
for only in sha256sum shasum openssl; do
  omit=()
  for t in sha256sum shasum openssl; do
    if [ "$t" != "$only" ]; then
      omit+=("$t")
    fi
  done
  TOOLS_ONLY="$WORKDIR/toolchain-only-$only"
  make_toolchain "$TOOLS_ONLY" "${omit[@]}"
  HOMEONLY="$WORKDIR/homeonly-$only"
  mkdir -p "$HOMEONLY"
  run_install "$TOOLS_ONLY" "$HOMEONLY" "$BASE/good" 1.2.3
  check "checksum fallback via only $only succeeds" [ "$RC" -eq 0 ]
  check "checksum fallback via only $only produces a working farhelm" \
    contains "$(forward "$HOMEONLY/.local/bin/farhelm" --version 2>/dev/null || true)" "farhelm 1.2.3"
done

# ===========================================================================
# Approved report text, including blank lines and order. Real updates start
# from a verified installer-owned pair, so kept-file notices cannot hide a
# wrong update classification. The exact update report also rules out the
# fresh-install feedback invitation, which unattended updates inside the app
# must not print. Pin SHELL even in the empty case. Bash as /bin/sh can
# fill in an unset SHELL from the test runner's account.
# ===========================================================================
echo
echo "== closing-message contract =="
assert_closing_message_contract() {
  local label=$1 is_update=$2 login_shell=$3
  local home="$WORKDIR/home-report-$label"
  if [ "$is_update" = yes ]; then
    run_install "$TOOLCHAIN_FULL" "$home" "$BASE/good" 1.2.3
    check "report ($label): update premise succeeds" [ "$RC" -eq 0 ]
    check "report ($label): update premise is the current layout" assert_current_record "$home"
  fi
  run_install "$TOOLCHAIN_FULL" "$home" "$BASE/good-v2" 1.2.4 SHELL="$login_shell"
  check "report ($label): install succeeds" [ "$RC" -eq 0 ]
  local expected
  if [ "$is_update" = yes ]; then
    expected='✅ Farhelm 1.2.4 is ready (was 1.2.3).

   If Farhelm is open, quit and reopen it to finish updating. Your sessions keep running.'
  else
    expected='✅ Farhelm 1.2.4 is installed.

   Open Farhelm from Spotlight or ~/Applications.'
  fi
  expected+='
   Keep Farhelm in Applications in your home folder for updates.'
  if [ "$login_shell" = /opt/homebrew/bin/fish ]; then
    expected+='

   Farhelm supports only bash and zsh as login shells.
   With your current shell, agents, terminal tabs or Farhelm itself may fail to start.'
  fi
  if [ "$is_update" = no ]; then
    expected+="

💬 I'd love to hear what you think, even a quick throwaway
   comment. In Farhelm, click ? at the foot of the navigation
   rail and choose Send feedback; it comes privately to me, the
   maintainer. If you'd rather discuss it in the open, file a
   GitHub issue at https://github.com/scode/farhelm/issues instead."
  fi
  expected+='

   To uninstall later, run: ~/.local/bin/farhelm uninstall'
  check "report ($label): exact approved plain text" [ "$OUT" = "$expected" ]
  check "report ($label): redirected stdout has no escapes" not_contains "$OUT" $'\033'
  check "report ($label): redirected stderr has no escapes" not_contains "$ERR" $'\033'
  check "report ($label): no progress on redirected stderr" not_contains "$ERR" 'Downloading Farhelm'
}
assert_closing_message_contract fresh no /bin/zsh
assert_closing_message_contract update yes ""
assert_closing_message_contract fish no /opt/homebrew/bin/fish

# A new script can install a release predating install-previous. Neither
# missing nor malformed metadata should turn an update into a fresh install.
for mode in absent multiline; do
  compat_home=$(mktemp -d "$WORKDIR/compat.XXXXXX")
  run_install "$MAC_TOOLS" "$compat_home" "$BASE/good" 1.2.3
  check "previous version ($mode): installed premise" [ "$RC" -eq 0 ]
  # Start with a known version so only the handoff can lose it.
  check "previous version ($mode): complete installation" assert_current_record "$compat_home"
  check "previous version ($mode): known starting version" \
    [ "$(cat "$compat_home/Applications/Farhelm.app/Contents/Versions/installed")" = 1.2.3 ]
  run_install "$MAC_TOOLS" "$compat_home" "$BASE/good-v2" 1.2.4 TEST_RESULT_LINE="$WORKDIR/result-$mode" TEST_PREVIOUS="$mode"
  check "previous version ($mode): successful update" [ "$RC" -eq 0 ]
  check "previous version ($mode): real update" [ "$(cat "$WORKDIR/result-$mode")" = updated ]
  check "unknown previous version reports plain update" contains "$OUT" "Farhelm 1.2.4 is ready."
  check "previous version ($mode): conditional restart" contains "$OUT" "If Farhelm is open, quit and reopen it"
done

# NO_COLOR must not be needed to make redirected output safe to consume.
# Both unset and set cases are covered; the exact-report cases above use unset.
run_install "$TOOLCHAIN_FULL" "$WORKDIR/home-no-color" "$BASE/good" 1.2.3 NO_COLOR=1
check "NO_COLOR redirected install succeeds" [ "$RC" -eq 0 ]
check "NO_COLOR redirected stdout has no escapes" not_contains "$OUT" $'\033'
check "NO_COLOR redirected stderr has no escapes" not_contains "$ERR" $'\033'

# Drive stdout and stderr through separate pseudo-terminals. Checking all four
# combinations catches a report that accidentally uses stderr's TTY decision.
# Read the terminals while the child runs: waiting first could fill a PTY buffer
# and deadlock a failure diagnostic or curl's progress output.
check "terminal output and independent stream gating" python3 - "$INSTALL_SH" "$TOOLCHAIN_FULL" "$LINUX_TOOLS" "$WORKDIR" "$BASE" <<'PYTTY'
import errno
import os
from pathlib import Path
import pty
import re
import selectors
import subprocess
import sys
import tempfile
import time

installer, tools, linux_tools, work, base = sys.argv[1:]


def capture(label, stdout_tty, stderr_tty, no_color=None, linux=False):
    """Capture bounded child output without inheriting the harness environment.

    A PTY supplies isatty, not shell interactivity. Each stream owns its own
    terminal, so styling and progress decisions can be checked independently.
    """
    env = dict(PATH=linux_tools if linux else tools,
               HOME=str(Path(work) / ("tty-home-" + label)),
               FARHELM_INSTALL_TEST_BASE_URL=base + "/good",
               FARHELM_VERSION="1.2.3", TERM="xterm", SHELL="/bin/bash")
    if no_color is not None:
        env["NO_COLOR"] = no_color
    buffers = [bytearray(), bytearray()]
    terminals = []
    outputs = []
    with selectors.DefaultSelector() as selector:
        for index, terminal in enumerate((stdout_tty, stderr_tty)):
            if terminal:
                master, slave = pty.openpty()
                terminals.append((master, slave))
                outputs.append(slave)
                selector.register(master, selectors.EVENT_READ, index)
            else:
                outputs.append(tempfile.TemporaryFile())
        child = subprocess.Popen(["/bin/sh", installer], env=env,
                                 stdin=subprocess.DEVNULL,
                                 stdout=outputs[0], stderr=outputs[1])
        for _, slave in terminals:
            os.close(slave)
        deadline = time.monotonic() + 45
        try:
            while selector.get_map() or child.poll() is None:
                if time.monotonic() >= deadline:
                    raise AssertionError(f"{label}: installer exceeded terminal-test deadline")
                for key, _ in selector.select(0.2):
                    try:
                        data = os.read(key.fd, 8192)
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
                        data = b""
                    if not data:
                        selector.unregister(key.fd)
                    buffers[key.data].extend(data)
                    assert len(buffers[key.data]) <= 65536, f"{label}: excessive output"
            rc = child.wait(timeout=1)
        finally:
            if child.poll() is None:
                child.kill()
            child.wait()
            for master, _ in terminals:
                os.close(master)
            for index, output in enumerate(outputs):
                if not isinstance(output, int):
                    output.seek(0)
                    buffers[index].extend(output.read(65537))
                    output.close()
                    assert len(buffers[index]) <= 65536, f"{label}: excessive redirected output"
    out, err = (bytes(data).replace(b"\r\n", b"\n") for data in buffers)
    assert rc == (1 if linux else 0), (label, rc, out, err)
    return out, err


for out_tty, err_tty in ((True, True), (True, False), (False, True), (False, False)):
    label = f"{int(out_tty)}-{int(err_tty)}"
    out, err = capture(label, out_tty, err_tty)
    assert (b"\x1b[1;32m" in out) == out_tty, (label, out)
    assert (b"Downloading Farhelm 1.2.3" in err) == err_tty, (label, err)
    assert (b"[1/2]" in err and b"[2/2]" in err) == err_tty, (label, err)
    assert (b"100.0%" in err) == err_tty, (label, err)
    if err_tty:
        assert err.count(b"100.0%") == 2, ("only the two archive transfers get bars", err)
        assert b"\x1b[1m" in err, err
    if not out_tty:
        assert b"\x1b" not in out, out
    if not err_tty:
        assert b"\x1b" not in err, err
    if out_tty and err_tty:
        # Only color codes come out: any other escape (a hyperlink, say)
        # survives this stripping and fails the exact comparison.
        plain = re.sub(rb"\x1b\[[0-9;]*m", b"", out)
        expected = ("✅ Farhelm 1.2.3 is installed.\n\n"
                    "   Open Farhelm from Spotlight or ~/Applications.\n"
                    "   Keep Farhelm in Applications in your home folder for updates.\n\n"
                    "💬 I'd love to hear what you think, even a quick throwaway\n"
                    "   comment. In Farhelm, click ? at the foot of the navigation\n"
                    "   rail and choose Send feedback; it comes privately to me, the\n"
                    "   maintainer. If you'd rather discuss it in the open, file a\n"
                    "   GitHub issue at https://github.com/scode/farhelm/issues instead.\n\n"
                    "   To uninstall later, run: ~/.local/bin/farhelm uninstall\n").encode()
        assert plain == expected, (plain, expected)
        print("Observed terminal report:\n" + out.decode())
        print("Observed terminal progress:\n" + err.decode())

out, err = capture("no-color", True, True, no_color="1")
assert b"\x1b" not in out and b"\x1b[" not in err, (out, err)
assert b"Downloading Farhelm" in err and b"100.0%" in err, err
out, err = capture("empty-no-color", True, True, no_color="")
assert b"\x1b[1;32m" in out and b"\x1b[1m" in err, (out, err)
for terminal in (False, True):
    out, err = capture("linux-" + str(terminal), False, terminal, linux=True)
    assert not out, out
    assert "❌ ".encode() in err, err
    assert (b"\x1b[1;31m" in err) == terminal, err
    assert b"Downloading" not in err, err
PYTTY

# ===========================================================================
# Scenario: no side effects outside the bin directory and bundle (F27).
# Neither systemctl nor launchctl may run.
# ===========================================================================
echo
echo "== no side effects outside the installation and bundle =="
SENTINEL_TOOLS="$WORKDIR/toolchain-sentinel"
mkdir -p "$SENTINEL_TOOLS"
cp -a "$TOOLCHAIN_FULL"/. "$SENTINEL_TOOLS/"
SENTINEL_LOG="$WORKDIR/sentinel.log"
: >"$SENTINEL_LOG"
for svc in systemctl launchctl; do
  cat >"$SENTINEL_TOOLS/$svc" <<EOF
#!/bin/sh
echo "$svc called: \$*" >>"$SENTINEL_LOG"
EOF
  chmod 755 "$SENTINEL_TOOLS/$svc"
done

HOMESIDE="$WORKDIR/homeside"
INSTALLSIDE="$HOMESIDE/.local/bin"
mkdir -p "$HOMESIDE"
# Seed a few ordinary files elsewhere under $HOME to prove they survive, and
# pre-create the two installation parents so the snapshot compares only
# unrelated entries. The flat bin directory and Farhelm.app are the only
# subtrees excluded from that comparison.
mkdir -p "$HOMESIDE/.local" "$HOMESIDE/Applications" "$HOMESIDE/.config" "$HOMESIDE/Documents"
echo "untouched" >"$HOMESIDE/.bashrc"
echo "untouched" >"$HOMESIDE/Documents/notes.txt"

BEFORE_SNAPSHOT=$(find_snapshot "$HOMESIDE")
run_install "$SENTINEL_TOOLS" "$HOMESIDE" "$BASE/good" 1.2.3
check "sentinel-guarded install exits 0" [ "$RC" -eq 0 ]
check "systemctl/launchctl were never invoked" [ ! -s "$SENTINEL_LOG" ]
check ".bashrc is untouched" [ "$(cat "$HOMESIDE/.bashrc")" = "untouched" ]
check "Documents/notes.txt is untouched" [ "$(cat "$HOMESIDE/Documents/notes.txt")" = "untouched" ]

AFTER_SNAPSHOT=$(find_snapshot "$HOMESIDE")
DIFF_OUTSIDE_INSTALL=$(diff <(printf '%s\n' "$BEFORE_SNAPSHOT" | grep -Fv -e "$INSTALLSIDE" -e "$HOMESIDE/Applications/Farhelm.app") \
  <(printf '%s\n' "$AFTER_SNAPSHOT" | grep -Fv -e "$INSTALLSIDE" -e "$HOMESIDE/Applications/Farhelm.app") || true)
check "nothing outside the installation and bundle changed under \$HOME" [ -z "$DIFF_OUTSIDE_INSTALL" ]

# ===========================================================================
# Scenario: SIGTERM mid-run cleans up (F29) -- proves the INT/TERM/HUP
# traps actually run cleanup, not just the EXIT trap on an ordinary
# success or failure. Uses the /slow/ fixture prefix (a deliberate 2s
# server-side delay on every response) to get a reliable window in which
# to signal install.sh while it is blocked inside a download, well after
# it has created its staging directory.
# ===========================================================================
echo
echo "== F29: SIGTERM mid-run cleans up (signal traps, not just EXIT) =="
HOMETERM="$WORKDIR/hometerm"
INSTALLTERM="$HOMETERM/.local/bin"
mkdir -p "$HOMETERM"
run_install_bg "$TOOLCHAIN_FULL" "$HOMETERM" "$BASE/slow" 1.2.3
# The checksum download precedes staging. SHA256SUMS inside staging is
# written only after the traps are installed, so its presence proves this
# interruption exercises cleanup while the later archive download is slow.
STAGINGTERM=""
for ((attempt = 0; attempt < 200; attempt++)); do
  STAGINGTERM=$(find "$INSTALLTERM" -maxdepth 1 -type d -name '.farhelm-install.*' 2>/dev/null || true)
  if [ -n "$STAGINGTERM" ] && [ -s "$STAGINGTERM/SHA256SUMS" ]; then
    break
  fi
  kill -0 "$BG_PID" 2>/dev/null || break
  sleep 0.05
done
check "SIGTERM mid-run: staging and cleanup traps exist before signalling" \
  [ -n "$STAGINGTERM" ]
check "SIGTERM mid-run: staging holds verified checksums" \
  [ -s "$STAGINGTERM/SHA256SUMS" ]
check "SIGTERM mid-run: the installer is still live" kill -0 "$BG_PID"
if kill -0 "$BG_PID" 2>/dev/null; then
  kill -TERM "$BG_PID"
fi
TERM_RC=0
wait "$BG_PID" 2>/dev/null || TERM_RC=$?
check "SIGTERM mid-run: the process exited (non-zero, interrupted)" [ "$TERM_RC" -ne 0 ]
check "SIGTERM mid-run: no leftover staging directory" \
  [ -z "$(find "$INSTALLTERM" -maxdepth 1 -name '.farhelm-install.*' 2>/dev/null || true)" ]

# ===========================================================================
# Scenario: remaining integrity-gate branches (F18) -- each seeds a
# distinct sentinel farhelm at the destination first, so the assertions
# prove not just "refused" but "refused, and the existing installation is
# byte-for-byte untouched, with no staging/lock/journal/backup residue".
# ===========================================================================
echo
echo "== F18: remaining integrity-gate branches =="
check_integrity_gate() {
  local label=$1 fixture=$2 version=$3 expect_err=$4
  local home="$WORKDIR/gate-$label"
  local install="$home/.local/bin"
  mkdir -p "$install"
  printf '#!/bin/sh\necho "SENTINEL-%s"\n' "$label" >"$install/farhelm"
  chmod 755 "$install/farhelm"
  local sentinel
  sentinel=$(cat "$install/farhelm")
  run_install "$TOOLCHAIN_FULL" "$home" "$BASE/$fixture" "$version"
  check "F18 ($label): exits 1" [ "$RC" -ne 0 ]
  check "F18 ($label): names the problem" contains "$ERR" "$expect_err"
  check "F18 ($label): sentinel farhelm preserved byte-for-byte" [ "$(cat "$install/farhelm")" = "$sentinel" ]
  check "F18 ($label): no leftover staging/lock/journal/backup entries" \
    [ -z "$(find "$install" -maxdepth 1 -name '.farhelm*' 2>/dev/null || true)" ]
}
check_integrity_gate "zerorows" zerorows 1.2.3 "expected exactly 1"
check_integrity_gate "duprows" duprows 1.2.3 "expected exactly 1"
check_integrity_gate "zeromembers" zeromembers 1.2.3 "expected exactly 1"
check_integrity_gate "wrongversion" wrongversion 1.2.3 "expected 'farhelm 1.2.3'"
check_integrity_gate "decoybypass" decoybypass 1.2.3 "is not a regular file"

# ===========================================================================
# Scenario: SHA256SUMS answers a non-404 HTTP error (F25) -- the generic
# "download failed" branch, previously exercised only by the 404 path.
# ===========================================================================
echo
echo "== F25: SHA256SUMS returns 503 =="
HOME503="$WORKDIR/home503"
INSTALL503="$HOME503/.local/bin"
mkdir -p "$INSTALL503"
printf '#!/bin/sh\necho "SENTINEL-503"\n' >"$INSTALL503/farhelm"
chmod 755 "$INSTALL503/farhelm"
SENTINEL_503=$(cat "$INSTALL503/farhelm")
run_install "$TOOLCHAIN_FULL" "$HOME503" "$BASE/sums503" 1.2.3
check "F25: 503 exits 1" [ "$RC" -ne 0 ]
check "F25: 503 uses the generic diagnostic naming the code and URL" \
  contains "$ERR" "download failed (HTTP 503): $BASE/sums503/v1.2.3/SHA256SUMS"
check "F25: 503 preserves the existing sentinel farhelm" [ "$(cat "$INSTALL503/farhelm")" = "$SENTINEL_503" ]
check "F25: 503 leaves no staging/lock/journal residue" \
  [ -z "$(find "$INSTALL503" -maxdepth 1 -name '.farhelm*' 2>/dev/null || true)" ]

# ===========================================================================
# Scenario: fixed installation layout (F26), including the always-built app.
# ===========================================================================
echo
echo "== F26: fixed install directory and app =="
HOMEDEFAULT="$WORKDIR/homedefault"
mkdir -p "$HOMEDEFAULT"
DEFAULT_OUT=$(mktemp "$WORKDIR/out.XXXXXX")
DEFAULT_ERR=$(mktemp "$WORKDIR/err.XXXXXX")
set +e
env -i PATH="$TOOLCHAIN_FULL" HOME="$HOMEDEFAULT" FARHELM_INSTALL_TEST_BASE_URL="$BASE/good" FARHELM_VERSION=1.2.3 \
  /bin/sh "$INSTALL_SH" >"$DEFAULT_OUT" 2>"$DEFAULT_ERR"
DEFAULT_RC=$?
set -e
check "F26: default install dir exits 0" [ "$DEFAULT_RC" -eq 0 ]
check "F26: farhelm lands at \$HOME/.local/bin/farhelm" [ -x "$HOMEDEFAULT/.local/bin/farhelm" ]
check "F26: nothing else under \$HOME was created" \
  [ "$(find "$HOMEDEFAULT" -type f 2>/dev/null | wc -l)" -eq 7 ]

# ===========================================================================
# Scenario: the real production URLs, with no test origin (F27) -- every
# OTHER successful scenario in this file bypasses actual construction of
# https://get.farhelm.io/vX.Y.Z/<asset> and https://get.farhelm.io/latest;
# this is the one that proves those URL shapes themselves, via a curl double
# that refuses anything not shaped exactly like them (a host, tag-prefix, or
# path regression would show up as a hard failure here, not a
# silently-passing test). Run once pinned and once asking for the latest.
# ===========================================================================
echo
echo "== F27: production download URL shape (no base-URL override) =="
F27_VERSION=1.2.3
F27_FIXTURE_DIR="$WWW/good"
CURL_DOUBLE_F27="$WORKDIR/curl-double-f27.sh"
cat >"$CURL_DOUBLE_F27" <<CURLDOUBLE
#!/bin/sh
expected_prefix="https://get.farhelm.io/v${F27_VERSION}/"
fixture_dir="${F27_FIXTURE_DIR}"
out=""
prev=""
last=""
proto=0
proto_redir=0
proto_value=""
proto_redir_value=""
want_code=0
code_format=""
for arg in "\$@"; do
  if [ "\$prev" = "-o" ]; then
    out="\$arg"
  fi
  if [ "\$prev" = "-w" ]; then
    # The installer asks for the status on a line of its own after the body;
    # answer the format it gave, with the status filled in.
    want_code=1
    code_format="\$arg"
  fi
  if [ "\$arg" = "--proto" ]; then
    proto=1
  fi
  if [ "\$arg" = "--proto-redir" ]; then
    proto_redir=1
  fi
  if [ "\$prev" = "--proto" ]; then
    proto_value="\$arg"
  fi
  if [ "\$prev" = "--proto-redir" ]; then
    proto_redir_value="\$arg"
  fi
  prev="\$arg"
  last="\$arg"
done
if [ "\$proto" -ne 1 ] || [ "\$proto_redir" -ne 1 ] || \
   [ "\$proto_value" != "=https" ] || [ "\$proto_redir_value" != "=https" ]; then
  echo "curl double: default request omitted HTTPS protocol pins" >&2
  exit 1
fi
reply_code() {
  if [ "\$want_code" -eq 1 ]; then
    printf '%s' "\$code_format" | sed 's/%{http_code}/200/'
  fi
}
case "\$last" in
  "https://get.farhelm.io/latest")
    printf 'v%s\n' "${F27_VERSION}"
    reply_code
    exit 0
    ;;
  "\${expected_prefix}"*)
    asset=\${last#"\$expected_prefix"}
    if [ -f "\$fixture_dir/\$asset" ]; then
      if [ -n "\$out" ]; then
        cp "\$fixture_dir/\$asset" "\$out"
      else
        cat "\$fixture_dir/\$asset"
      fi
      reply_code
      exit 0
    fi
    echo "curl double: no fixture for \$asset" >&2
    exit 22
    ;;
  *)
    echo "curl double: refusing unexpected URL: \$last" >&2
    exit 1
    ;;
esac
CURLDOUBLE
chmod +x "$CURL_DOUBLE_F27"

TOOLS_F27="$WORKDIR/toolchain-f27"
mkdir -p "$TOOLS_F27"
cp -a "$TOOLCHAIN_FULL"/. "$TOOLS_F27/"
rm -f "$TOOLS_F27/curl"
cp "$CURL_DOUBLE_F27" "$TOOLS_F27/curl"
chmod +x "$TOOLS_F27/curl"

HOMEF27="$WORKDIR/homef27"
INSTALLF27="$HOMEF27/.local/bin"
mkdir -p "$INSTALLF27"
set +e
env -i PATH="$TOOLS_F27" HOME="$HOMEF27" FARHELM_VERSION="$F27_VERSION" \
  /bin/sh "$INSTALL_SH" >"$WORKDIR/f27-out" 2>"$WORKDIR/f27-err"
F27_RC=$?
set -e
check "F27: install against the real production URL shape exits 0" [ "$F27_RC" -eq 0 ]
check "F27: installed farhelm reports the requested version" \
  contains "$(forward "$INSTALLF27/farhelm" --version 2>/dev/null || true)" "farhelm $F27_VERSION"

HOMEF27L="$WORKDIR/homef27-latest"
mkdir -p "$HOMEF27L/.local/bin"
set +e
env -i PATH="$TOOLS_F27" HOME="$HOMEF27L" \
  /bin/sh "$INSTALL_SH" >"$WORKDIR/f27l-out" 2>"$WORKDIR/f27l-err"
F27L_RC=$?
set -e
check "F27: install of the latest release via the production /latest exits 0" [ "$F27L_RC" -eq 0 ]
check "F27: the latest install is the version /latest named" \
  contains "$(forward "$HOMEF27L/.local/bin/farhelm" --version 2>/dev/null || true)" "farhelm $F27_VERSION"

# ===========================================================================
# Scenario: the curl|sh truncation invariant (F1, F22) -- every byte
# prefix of install.sh, at every 4 KiB boundary across the whole file and
# then one byte at a time across the last 64 bytes, must fail closed: a
# non-zero exit, zero curl invocations, and zero files created in the
# fixture home. This is what actually exercises the `{ ... }`
# wrapper's fail-closed property end to end, rather than trusting it by
# inspection.
# ===========================================================================
echo
echo "== F22/F1: curl|sh truncation invariant =="
CURL_RECORDER="$WORKDIR/toolchain-f22"
mkdir -p "$CURL_RECORDER"
cp -a "$TOOLCHAIN_FULL"/. "$CURL_RECORDER/"
rm -f "$CURL_RECORDER/curl"
CURL_CALL_LOG="$WORKDIR/f22-curl-calls.log"
cat >"$CURL_RECORDER/curl" <<CURLEOF
#!/bin/sh
echo "curl called: \$*" >>"$CURL_CALL_LOG"
exit 1
CURLEOF
chmod +x "$CURL_RECORDER/curl"

FULL_SCRIPT_SIZE=$(wc -c <"$INSTALL_SH")
F22_FAILURES=0
F22_CHECKED=0

f22_check_prefix() {
  local off=$1
  local prefix_file="$WORKDIR/f22-prefix.sh"
  head -c "$off" "$INSTALL_SH" >"$prefix_file"
  local home="$WORKDIR/f22-home"
  rm -rf "$home"
  mkdir -p "$home"
  : >"$CURL_CALL_LOG"
  set +e
  env -i PATH="$CURL_RECORDER" HOME="$home" FARHELM_VERSION=1.2.3 \
    /bin/sh "$prefix_file" >/dev/null 2>/dev/null
  local rc=$?
  set -e
  F22_CHECKED=$((F22_CHECKED + 1))
  local created
  created=$(find "$home" -mindepth 1 2>/dev/null | wc -l)
  if [ "$rc" -eq 0 ] || [ -s "$CURL_CALL_LOG" ] || [ "$created" -ne 0 ]; then
    F22_FAILURES=$((F22_FAILURES + 1))
    printf 'NOT OK - F22: prefix at byte %s did not fail closed (rc=%s, curl_called=%s, files_created=%s)\n' \
      "$off" "$rc" "$([ -s "$CURL_CALL_LOG" ] && echo yes || echo no)" "$created" >&2
  fi
}

off=4096
while [ "$off" -lt "$FULL_SCRIPT_SIZE" ]; do
  f22_check_prefix "$off"
  off=$((off + 4096))
done
# Stops one byte short of the full size: the very last byte is the file's
# own trailing newline, and a "prefix" missing only that newline is not a
# meaningful truncation at all -- everything through the closing `}` has
# already arrived, so the shell legitimately parses and runs the complete
# script (which then makes its normal, real curl calls, exactly as
# intended). Every OTHER byte in this range is missing real content and
# must still fail closed.
start=$((FULL_SCRIPT_SIZE - 64))
[ "$start" -lt 1 ] && start=1
off=$start
while [ "$off" -lt "$((FULL_SCRIPT_SIZE - 1))" ]; do
  f22_check_prefix "$off"
  off=$((off + 1))
done
check "F22: all $F22_CHECKED truncated byte prefixes failed closed (no success, no curl call, no file created)" \
  [ "$F22_FAILURES" -eq 0 ]

# ===========================================================================
# Scenario: new install-directory components are not group/world-writable
# even under a permissive umask (F9).
# ===========================================================================
echo
echo "== F9: new install directory is not group/world-writable under umask 000 =="
HOMEUMASK="$WORKDIR/homeumask"
INSTALLUMASK="$HOMEUMASK/.local/bin"
mkdir -p "$HOMEUMASK"
set +e
# shellcheck disable=SC2016 # the single quotes are deliberate: "$1" must reach the INNER sh, not expand in this one
env -i PATH="$TOOLCHAIN_FULL" HOME="$HOMEUMASK" \
  FARHELM_INSTALL_TEST_BASE_URL="$BASE/good" FARHELM_VERSION=1.2.3 \
  /bin/sh -c 'umask 000; exec /bin/sh "$1"' _ "$INSTALL_SH" >"$WORKDIR/f9-out" 2>"$WORKDIR/f9-err"
F9_RC=$?
set -e
check "F9: umask-000 install exits 0" [ "$F9_RC" -eq 0 ]
check "F9: the installed farhelm is mode 0755" \
  [ "$(stat -c %a "$HOMEUMASK/Applications/Farhelm.app/Contents/Versions/1.2.3/farhelm")" = "755" ]
for f9_dir in Applications Applications/Farhelm.app Applications/Farhelm.app/Contents \
  Applications/Farhelm.app/Contents/MacOS Applications/Farhelm.app/Contents/Versions \
  Applications/Farhelm.app/Contents/Versions/1.2.3; do
  check "F9: $f9_dir is not group/world-writable" [ "$(stat -c %a "$HOMEUMASK/$f9_dir")" = "755" ]
done
check "F9: the newly-created install directory is not group/world-writable" \
  [ "$(stat -c %a "$INSTALLUMASK")" = "755" ]
check "F9: the newly-created HOME .local directory is not group/world-writable" \
  [ "$(stat -c %a "$HOMEUMASK/.local")" = "755" ]

check "F9: Applications directory is not group/world-writable" \
  [ "$(stat -c %a "$HOMEUMASK/Applications")" = "755" ]
check "F9: bundle Contents directory is not group/world-writable" \
  [ "$(stat -c %a "$HOMEUMASK/Applications/Farhelm.app/Contents")" = "755" ]

# ===========================================================================
# Scenario: a colon-containing HOME still installs without PATH advice.
# The fixed full-path uninstall command replaces PATH repair instructions,
# including for directory names that cannot form a single PATH entry.
# ===========================================================================
echo
echo "== F15: colon-containing install directory =="
HOMECOLON="$WORKDIR/home:colon"
INSTALLCOLON="$HOMECOLON/.local/bin"
mkdir -p "$INSTALLCOLON"
DECEPTIVE_PATH="$TOOLCHAIN_FULL:$HOMECOLON/.local/bin:extra:/usr/bin"
set +e
env -i PATH="$DECEPTIVE_PATH" HOME="$HOMECOLON" \
  FARHELM_INSTALL_TEST_BASE_URL="$BASE/good" FARHELM_VERSION=1.2.3 \
  /bin/sh "$INSTALL_SH" >"$WORKDIR/f15-out" 2>"$WORKDIR/f15-err"
F15_RC=$?
set -e
check "F15: colon-containing install dir still installs successfully" [ "$F15_RC" -eq 0 ]
check "F15: no PATH repair advice" not_contains "$(cat "$WORKDIR/f15-out")" "PATH"
# shellcheck disable=SC2088 # The approved output uses a literal home-relative command.
check "F15: full-path uninstall command is printed" contains "$(cat "$WORKDIR/f15-out")" '~/.local/bin/farhelm uninstall'

# ===========================================================================
# Scenario: the installer's download source (triage:
# installer-mirror-var-drops-https-no-signature).
#
# Why this matters: the installer used to honour FARHELM_RELEASE_BASE_URL,
# the standalone helm's documented mirror setting, dropping its HTTPS-only
# pinning and checking no signature. An operator who exported it for the
# helm got an unauthenticated install. The helm and its setting are gone,
# but the variable can still be exported in someone's shell. Spec: only the
# test-only FARHELM_INSTALL_TEST_BASE_URL redirects the installer; plain
# HTTP is accepted there only for a loopback fixture; the old helm variable
# has no effect on the installer at all.
# ===========================================================================
echo
echo "== M1-M2: installer download source =="

HOME_M1="$WORKDIR/home-m1"
INSTALL_M1="$HOME_M1/.local/bin"
run_install "$TOOLCHAIN_FULL" "$HOME_M1" "http://mirror.example.invalid/good" 1.2.3
check "M1 (non-loopback http test URL): refused with exit 1" [ "$RC" -eq 1 ]
check "M1 (non-loopback http test URL): the refusal names the variable" \
  contains "$ERR" "FARHELM_INSTALL_TEST_BASE_URL must be an https URL"
check "M1 (non-loopback http test URL): no install state is created" [ ! -e "$INSTALL_M1" ]

# A curl double records the URL it was asked for and fails, so the check
# needs no network and proves where the installer would have downloaded
# from with only the old helm variable set.
TOOLS_M2="$WORKDIR/toolchain-m2"
mkdir -p "$TOOLS_M2"
cp -a "$TOOLCHAIN_FULL"/. "$TOOLS_M2/"
rm -f "$TOOLS_M2/curl"
M2_LOG="$WORKDIR/m2-curl.log"
: >"$M2_LOG"
cat >"$TOOLS_M2/curl" <<CURLEOF
#!/bin/sh
for arg in "\$@"; do
  case "\$arg" in
    http://* | https://*) printf '%s\n' "\$arg" >>"$M2_LOG" ;;
  esac
done
exit 22
CURLEOF
chmod 755 "$TOOLS_M2/curl"
HOME_M2="$WORKDIR/home-m2"
run_install "$TOOLS_M2" "$HOME_M2" "" 1.2.3 FARHELM_RELEASE_BASE_URL="$BASE/good"
check "M2 premise: the curl double was asked for at least one URL" [ -s "$M2_LOG" ]
check "M2 (helm mirror variable set): no request goes to that mirror" not_contains "$(cat "$M2_LOG")" "$BASE"
check "M2 (helm mirror variable set): the download goes to get.farhelm.io over HTTPS" \
  contains "$(head -n 1 "$M2_LOG")" "https://get.farhelm.io/"
check "M2 (helm mirror variable set): the installer does not mention it" not_contains "$ERR" "FARHELM_RELEASE_BASE_URL"

# The double exits before writing even a status or a curl diagnostic.
# Each fetch gets just one more attempt to recover that diagnostic and
# still gives the user a next step if curl stays silent.
connection_advice='Check your internet connection or proxy settings and try again.'
assert_missing_status() {
  local url="https://get.farhelm.io/$1"
  check "$1: one diagnostic retry at the same URL" [ "$(cat "$M2_LOG")" = "$url
$url" ]
  check "$1: missing status still reports a connection failure" [ "$RC:$ERR" = "1:❌ could not reach $url
$connection_advice" ]
}
assert_missing_status v1.2.3/SHA256SUMS
: >"$M2_LOG"
run_install "$TOOLS_M2" "$HOME_M2" "" ""
assert_missing_status latest

# A loopback test URL that redirects to another host must still only talk
# to this machine: the redirect names remote.invalid, which cannot resolve,
# so the install only succeeds if every connection was pinned to loopback.
HOME_M3="$WORKDIR/home-m3"
mkdir -p "$HOME_M3"
M3_BEFORE=$(grep -c 'redirect-real' "$SERVER_LOG" || true)
run_install "$TOOLCHAIN_FULL" "$HOME_M3" "$BASE/redirect-remote" 1.2.3
check "M3 (loopback URL redirecting to another host): install exits 0" [ "$RC" -eq 0 ]
check "M3 (loopback URL redirecting to another host): the redirected requests reached this machine" \
  [ "$(grep -c 'redirect-real' "$SERVER_LOG")" -gt "$M3_BEFORE" ]

# Pinning a version skips /latest but still needs the site's checksums.
# Neither failure should suggest a version pin or leave anything in HOME.
# Match the whole diagnostic so even an error from an EXIT trap fails.
refused_origin="http://127.0.0.1:$(cat "$WORKDIR/refused-port")"
refused_rc=0
curl -q -fsS --noproxy '*' --connect-timeout 5 -o /dev/null "$refused_origin/latest" 2>/dev/null || refused_rc=$?
check "unreachable origin: curl cannot connect" [ "$refused_rc" -eq 7 ]
for endpoint in latest SHA256SUMS; do
  version=""
  url="$refused_origin/latest"
  if [ "$endpoint" = SHA256SUMS ]; then
    version=1.2.3
    url="$refused_origin/v$version/SHA256SUMS"
  fi
  for config in absent present; do
    home="$WORKDIR/home-refused-$endpoint-$config"
    mkdir "$home"
    advice=$connection_advice
    if [ "$config" = present ]; then
      # If curl ever reads this file, its diagnostic won't reach us.
      printf 'stderr = "/dev/null"\n' >"$home/.curlrc"
      advice+='
The installer ignores ~/.curlrc. Export https_proxy or CURL_CA_BUNDLE, or set it on the sh side of the pipe.'
    fi
    before=$(find_snapshot "$home")
    run_install "$MAC_TOOLS" "$home" "$refused_origin" "$version"
    label="unreachable $endpoint (.curlrc $config)"
    check "$label: exits 1 without a report" [ "$RC:$OUT" = "1:" ]
    # The wording and elapsed time after curl's error code vary by release.
    diagnostic=$(printf '%s\n' "$ERR" | grep -m 1 -E '^curl: \(7\) .+' || true)
    check "$label: includes curl's connection error" [ -n "$diagnostic" ]
    check "$label: only the cause and applicable advice" [ "$ERR" = "using FARHELM_INSTALL_TEST_BASE_URL=$refused_origin
❌ could not reach $url
$diagnostic
$advice" ]
    check "$label: HOME unchanged" [ "$(find_snapshot "$home")" = "$before" ]
  done
done

# ===========================================================================
# Scenario: the latest release comes from the origin's /latest (G1-G4).
#
# Why this matters: /latest is the only thing that decides which release an
# unpinned install gets, and it is served over TLS alone. It must name the
# latest STABLE tag; a prerelease or anything malformed there is a broken or
# tampered answer and must be refused before any download, never installed.
# Spec: an unpinned install reads <origin>/latest, installs the tag it
# names, and refuses a prerelease or a malformed value with nothing
# downloaded or changed.
# ===========================================================================
echo
echo "== G1-G4: latest from the origin =="
for name in latest-good latest-pre latest-bad latest-twolines latest-none; do
  build_good_release "$WWW/$name" 1.2.3
done
printf 'v1.2.3\n' >"$WWW/latest-good/latest"
printf 'v1.2.4-rc.1\n' >"$WWW/latest-pre/latest"
printf 'v1.2.3 extra\n' >"$WWW/latest-bad/latest"
printf 'v1.2.3\nv1.2.4\n' >"$WWW/latest-twolines/latest"
# latest-none has no `latest` file: the origin before any release.

# The shortened tag has a compatible release, so accepting the failed
# transfer would install successfully rather than fail for a different reason.
build_good_release "$WWW/latest-short" 1.2.1
short_rc=0
short_status=$(curl -sS -o "$WORKDIR/latest-short-body" -w '%{http_code}' "$BASE/latest-short/latest" 2>/dev/null) || short_rc=$?
check "short /latest: premise: the HTTP status is 200" [ "$short_status" = 200 ]
check "short /latest: premise: curl detects the incomplete transfer" [ "$short_rc" -eq 18 ]
check "short /latest: premise: the partial body is a valid version prefix" \
  [ "$(cat "$WORKDIR/latest-short-body")" = v1.2.1 ]

HOME_G1="$WORKDIR/home-g1"
mkdir -p "$HOME_G1"
# A warning on stderr must never become part of the version we parse.
# Leave the response and exit code entirely up to the real curl.
TOOLS_G1="$WORKDIR/toolchain-g1"
make_toolchain "$TOOLS_G1" curl
cat >"$TOOLS_G1/curl" <<'CURLEOF'
#!/bin/sh
for arg do
  case "$arg" in
    */latest)
      echo 'harmless warning on stderr' >&2
      touch "$NOISE_MARKER"
      ;;
  esac
done
exec "$REAL_CURL" "$@"
CURLEOF
chmod 755 "$TOOLS_G1/curl"
run_install "$TOOLS_G1" "$HOME_G1" "$BASE/latest-good" "" REAL_CURL="$MAC_TOOLS/curl" NOISE_MARKER="$WORKDIR/noise"
check "G1: curl printed a warning fetching /latest" [ -f "$WORKDIR/noise" ]
check "G1: an unpinned install exits 0" [ "$RC" -eq 0 ]
check "G1: it asked the origin for /latest" contains "$(cat "$SERVER_LOG")" "GET /latest-good/latest "
check "G1: it fetched the checksums of the tag /latest named" \
  contains "$(cat "$SERVER_LOG")" "GET /latest-good/v1.2.3/SHA256SUMS "
check "G1: the installed version is the one /latest named" \
  contains "$(forward "$HOME_G1/.local/bin/farhelm" --version 2>/dev/null || true)" "farhelm 1.2.3"

# Each refused /latest: the request reached /latest, nothing else was
# requested, nothing was created under HOME, and the refusal says why.
for spec in "pre|a prerelease" "bad|could not determine the latest release" \
  "twolines|could not determine the latest release" "none|no release is published" \
  "short|did not complete (HTTP 200)"; do
  case_name=${spec%%|*}
  says=${spec#*|}
  home="$WORKDIR/home-g-$case_name"
  mkdir -p "$home"
  before=$(server_request_count)
  run_install "$MAC_TOOLS" "$home" "$BASE/latest-$case_name" ""
  requests=$(tail -n "+$((before + 1))" "$SERVER_LOG")
  check "G2-G4 ($case_name /latest): refused" [ "$RC" -ne 0 ]
  check "G2-G4 ($case_name /latest): /latest was requested" contains "$requests" "GET /latest-$case_name/latest "
  # Every installer URL derives from this scenario's origin path. The
  # shared threaded server can finish an earlier interrupted request during
  # this window, so attribute GETs by that path rather than by log position
  # alone. A retry or an extra asset request from THIS install still fails.
  # Error lines accompanying a 404 are not requests.
  own_requests=$(printf '%s\n' "$requests" | grep -F "\"GET /latest-$case_name/" || true)
  other_requests=$(printf '%s\n' "$requests" | grep '"GET ' | grep -vF "\"GET /latest-$case_name/" || true)
  if [ -n "$other_requests" ]; then
    printf 'note: G2-G4 (%s /latest): requests from other fixture scenarios:\n%s\n' "$case_name" "$other_requests"
  fi
  own_count=$(printf '%s\n' "$own_requests" | grep -c '"GET ' || true)
  if [ "$own_count" -eq 1 ]; then
    pass "G2-G4 ($case_name /latest): nothing but /latest was requested"
  else
    fail "G2-G4 ($case_name /latest): nothing but /latest was requested" \
      "expected one scenario GET, found $own_count; complete observation window follows"
    printf '%s\n' "$requests" >&2
  fi
  check "G2-G4 ($case_name /latest): nothing was created under HOME" \
    [ -z "$(find "$home" -mindepth 1 2>/dev/null)" ]
  check "G2-G4 ($case_name /latest): the refusal says why" contains "$ERR" "$says"
done

# ===========================================================================
# Scenario: FARHELM_INSTALL_SUMS_FILE replaces the checksum fetch (G5).
#
# Why this matters: the desktop app's updater verifies a release's SIGNED
# checksums and hands them to this script, so the archives are checked
# against signed hashes. If the script fetched SHA256SUMS anyway, an
# attacker on the origin could swap both the archive and that second copy.
# Spec: with FARHELM_INSTALL_SUMS_FILE set, the install uses that file and
# makes no SHA256SUMS request at all; a file listing more entries than the
# installer needs is accepted; a missing file is refused before anything
# is downloaded.
# ===========================================================================
echo
echo "== G5: FARHELM_INSTALL_SUMS_FILE =="
build_good_release "$WWW/sums-file" 1.2.3
cp "$WWW/sums-file/SHA256SUMS" "$WORKDIR/given-sums"
printf '%s  install.sh\n' "$(printf 'x' | sha256sum | awk '{print $1}')" >>"$WORKDIR/given-sums"
# The origin's own copy is wrong for every archive: an install that read it
# would fail, so success proves the given file was the one used.
corrupt_checksum "$WWW/sums-file" farhelm-aarch64-apple-darwin.tar.gz
corrupt_checksum "$WWW/sums-file" farhelm-desktop-aarch64-apple-darwin.tar.gz
# A checksum file is what an older app's updater passes, so such a run only
# updates (design, section 7): it never creates a missing app.
HOME_G5="$WORKDIR/home-g5"
mkdir -p "$HOME_G5"
run_install "$MAC_TOOLS" "$HOME_G5" "$BASE/sums-file" 1.2.3 FARHELM_INSTALL_SUMS_FILE="$WORKDIR/given-sums"
check "G5: an update with a checksum file does not create a missing app" [ "$RC" -ne 0 ]
check "G5: the refusal says Farhelm is not installed" contains "$ERR" "not installed"
check "G5: no app was created" [ ! -e "$HOME_G5/Applications/Farhelm.app" ]
run_install "$MAC_TOOLS" "$HOME_G5" "$BASE/good" 1.2.3
check "G5 premise: an ordinary install exits 0" [ "$RC" -eq 0 ]
before=$(server_request_count)
run_install "$MAC_TOOLS" "$HOME_G5" "$BASE/sums-file" 1.2.3 FARHELM_INSTALL_SUMS_FILE="$WORKDIR/given-sums"
check "G5: an update with a given checksum file exits 0" [ "$RC" -eq 0 ]
check "G5: no SHA256SUMS request was made" \
  [ "$(tail -n "+$((before + 1))" "$SERVER_LOG" | grep -c SHA256SUMS)" -eq 0 ]
check "G5 premise: the archives were downloaded from the origin" \
  [ "$(tail -n "+$((before + 1))" "$SERVER_LOG" | grep -c '/sums-file/v1.2.3/.*tar.gz')" -ge 1 ]
HOME_G5B="$WORKDIR/home-g5b"
mkdir -p "$HOME_G5B"
before=$(server_request_count)
run_install "$MAC_TOOLS" "$HOME_G5B" "$BASE/sums-file" 1.2.3 FARHELM_INSTALL_SUMS_FILE="$WORKDIR/no-such-sums"
check "G5: a missing checksum file is refused" [ "$RC" -ne 0 ]
check "G5: the refusal names the variable" contains "$ERR" "FARHELM_INSTALL_SUMS_FILE"
check "G5: nothing was requested after a missing checksum file" \
  [ "$(server_request_count)" -eq "$before" ]

# ===========================================================================
# Scenario: the app bundle's Info.plist mode does not follow the caller's
# umask (triage: app-info-plist-uses-caller-umask).
#
# Why this matters: Info.plist's LSEnvironment can inject code into the app,
# and under a permissive umask such as 002 the heredoc that writes it left it
# group-writable, where every other local account in `staff` could edit it.
# Spec: the plist is 0644 whatever the umask, like the rest of the bundle.
# ===========================================================================
echo
echo "== P1: Info.plist mode under umask 002 =="
HOME_P1="$WORKDIR/home-p1"
mkdir -p "$HOME_P1"
P1_OLD_UMASK=$(umask)
umask 002
check "P1 premise: the installer runs under umask 002" [ "$(umask)" = 0002 ]
run_install "$MAC_TOOLS" "$HOME_P1" "$BASE/good" 1.2.3
umask "$P1_OLD_UMASK"
check "P1: macOS-shaped install exits 0" [ "$RC" -eq 0 ]
check "P1: Info.plist is 0644 despite the umask" \
  [ "$(stat -c %a "$HOME_P1/Applications/Farhelm.app/Contents/Info.plist")" = 644 ]

# ===========================================================================
# Scenario: an update this release's app decided carries what the app read
# under the installation lock (FARHELM_INSTALL_EXPECT: id, generation,
# Installed version). Why: between the app's check and its installer taking
# the lock, another install or an uninstall can change the installation; the
# installer must then change nothing beyond clearing an interrupted run's
# leftovers (none here) and exit 75, which the app treats as "look again
# later" rather than a failure, and must go ahead when nothing changed. The
# record is read field by field because it is NUL-separated.
# ===========================================================================
echo
echo "== the app's updater: the expectation =="
expectation_of() {
  local record="$1/Applications/Farhelm.app/Contents/.farhelm-installation" id generation installed
  id=$(tr '\000' '\n' <"$record" | sed -n 3p)
  generation=$(tr '\000' '\n' <"$record" | sed -n 4p)
  installed=$(cat "$1/Applications/Farhelm.app/Contents/Versions/installed")
  printf '%s:%s:%s' "$id" "$generation" "$installed"
}
HOME_EXPECT="$WORKDIR/home-expect"
mkdir -p "$HOME_EXPECT"
run_install "$MAC_TOOLS" "$HOME_EXPECT" "$BASE/good" 1.2.3
check "expectation premise: installed" [ "$RC" -eq 0 ]
stale=$(expectation_of "$HOME_EXPECT")
run_install "$MAC_TOOLS" "$HOME_EXPECT" "$BASE/good-v2" 1.2.4
check "expectation premise: a Terminal update moved the generation on" [ "$RC" -eq 0 ]
cp "$WWW/good-v3/SHA256SUMS" "$WORKDIR/good-v3-sums"
run_install "$MAC_TOOLS" "$HOME_EXPECT" "$BASE/good-v3" 1.2.5 \
  FARHELM_INSTALL_SUMS_FILE="$WORKDIR/good-v3-sums" FARHELM_INSTALL_EXPECT="$stale"
check "expectation (changed): the updater's installer exits 75" [ "$RC" -eq 75 ]
check "expectation (changed): nothing was changed" \
  [ "$(cat "$HOME_EXPECT/Applications/Farhelm.app/Contents/Versions/installed")" = 1.2.4 ]
run_install "$MAC_TOOLS" "$HOME_EXPECT" "$BASE/good-v3" 1.2.5 \
  FARHELM_INSTALL_SUMS_FILE="$WORKDIR/good-v3-sums" FARHELM_INSTALL_EXPECT="$(expectation_of "$HOME_EXPECT")"
check "expectation (unchanged): the update exits 0" [ "$RC" -eq 0 ]
check "expectation (unchanged): the update installed 1.2.5" \
  [ "$(cat "$HOME_EXPECT/Applications/Farhelm.app/Contents/Versions/installed")" = 1.2.5 ]

# ===========================================================================
# Scenario: a release older than this installer installs itself (design,
# section 7, "Installing an older release with L's script hands off to that
# release's own installer"). Why: the documented way back to an older
# release is FARHELM_VERSION=... with the newest /install.sh, and /latest
# can be rolled back below this release; in both cases the target's farhelm
# cannot do this installer's locked work, so the target's own installer must
# run instead, checked against the target's SHA256SUMS, before anything on
# the machine changes. Releases at or above the first build with this
# installer (its dev builds and release candidates included) are never
# handed off, so a candidate cannot hand off to itself.
#
# The older release's installer is v0.27.0's own install.sh, vendored as
# scripts/fixtures/install-v0.27.0.sh because CI checkouts have no tags to
# read it from. Its fake release's farhelm is a plain stand-in that, like a
# real farhelm from before this installer, rejects every internal command
# it does not know with exit status 2.
# ===========================================================================
echo
echo "== older releases install themselves =="
OLD_INSTALL_SH="$REPO_ROOT/scripts/fixtures/install-v0.27.0.sh"
# build_old_release DIR VERSION -- a release whose farhelm predates this
# installer, published with OLD_INSTALL_SH as its install.sh (listed in its
# SHA256SUMS, as every release's is).
build_old_release() {
  local dir=$1 version=$2
  build_good_release "$dir" "$version"
  local stage
  stage=$(mktemp -d "$WORKDIR/old-stage.XXXXXX")
  mkdir -p "$stage/farhelm-aarch64-apple-darwin"
  # shellcheck disable=SC2016 # The stand-in's own $1 is meant literally.
  printf '#!/bin/sh\ncase "${1:-}" in\n  --version) echo "farhelm %s"; exit 0 ;;\nesac\nexit 2\n' "$version" \
    >"$stage/farhelm-aarch64-apple-darwin/farhelm"
  chmod 755 "$stage/farhelm-aarch64-apple-darwin/farhelm"
  tar -czf "$dir/farhelm-aarch64-apple-darwin.tar.gz" -C "$stage" farhelm-aarch64-apple-darwin/farhelm
  rm -rf "$stage"
  cp "$OLD_INSTALL_SH" "$dir/install.sh"
  (cd "$dir" && sha256sum -- *.tar.gz install.sh >SHA256SUMS)
}
record_fields() { tr '\000' '\n' <"$1/Applications/Farhelm.app/Contents/.farhelm-installation" | grep -c .; }
HANDOFF_BANNER="older than this installer, so its own installer installs it"
build_old_release "$WWW/old" 0.27.0
printf 'v0.27.0\n' >"$WWW/old/latest"
build_good_release "$WWW/floor" 0.31.1-dev.0
build_good_release "$WWW/candidate" 0.31.1-rc.1
# The last release published with the installer before this one.
build_old_release "$WWW/last-old" 0.31.0

HOME_OLD="$WORKDIR/home-handoff-pinned"
mkdir -p "$HOME_OLD"
run_install "$MAC_TOOLS" "$HOME_OLD" "$BASE/old" 0.27.0
check "hand-off (pinned): exits 0" [ "$RC" -eq 0 ]
check "hand-off (pinned): says the older release's own installer runs" contains "$ERR" "$HANDOFF_BANNER"
check "hand-off (pinned): qualifies the location advice" contains "$OUT" \
  'Keep Farhelm in Applications in your home folder.
   Automatic updates work only there and only on versions that support them.'
check "hand-off (pinned): the older release is Installed" \
  [ "$(cat "$HOME_OLD/Applications/Farhelm.app/Contents/Versions/installed")" = 0.27.0 ]
check "hand-off (pinned): the older installer wrote its own two-field record" [ "$(record_fields "$HOME_OLD")" -eq 2 ]
check "hand-off (pinned): the older installer fetched itself from its release folder" \
  [ "$(grep -c '/old/v0.27.0/install.sh' "$SERVER_LOG")" -ge 1 ]

# An installer silent on stdout gives us control over the status and makes the
# wrapper's advice the only write to stdout. Check the pin and marker in
# the child so a refusal before the hand-off cannot pass for its failure.
mkdir -p "$WWW/silent" "$WORKDIR/home-silent"
cat >"$WWW/silent/install.sh" <<'OLD'
test "$FARHELM_VERSION" = v0.27.0 && test "$FARHELM_INSTALL_HANDED_OFF" = 1 || exit 2
echo "delegated status $RESULT" >&2
exit "$RESULT"
OLD
(cd "$WWW/silent" && sha256sum install.sh >SHA256SUMS)
run_install "$MAC_TOOLS" "$WORKDIR/home-silent" "$BASE/silent" 0.27.0 RESULT=47
check "hand-off failure: the child ran" contains "$ERR" "delegated status 47"
check "hand-off failure: preserves the exit status" [ "$RC" -eq 47 ]
check "hand-off failure: no success report" [ -z "$OUT" ]

# Close the reader before spawning the installer. Piping to a command
# that immediately exits would race the write we're trying to break.
check "hand-off (broken pipe): preserves the exit status" \
    python3 - "$MAC_TOOLS" "$WORKDIR/home-silent" "$BASE/silent" "$INSTALL_SH" <<'PY'
import os
import subprocess
import sys

path, home, base, script = sys.argv[1:]
reader, writer = os.pipe()
os.close(reader)
result = subprocess.run(
    ["env", "-i", f"PATH={path}", f"HOME={home}", f"FARHELM_INSTALL_TEST_BASE_URL={base}",
     "FARHELM_VERSION=0.27.0", "RESULT=0", "/bin/sh", script],
    stdout=writer, stderr=subprocess.PIPE,
)
os.close(writer)
if result.returncode != 0 or b"delegated status 0" not in result.stderr:
    sys.exit(f"hand-off with broken pipe: status {result.returncode}, stderr {result.stderr!r}")
PY

HOME_LATEST="$WORKDIR/home-handoff-latest"
mkdir -p "$HOME_LATEST"
before=$(server_request_count)
run_install "$MAC_TOOLS" "$HOME_LATEST" "$BASE/old" ""
check "hand-off (/latest rolled back): exits 0" [ "$RC" -eq 0 ]
# The older installer gets the release resolved here, pinned, so a /latest
# that moves meanwhile cannot make it install a newer release the old way.
check "hand-off (/latest rolled back): /latest is read once, by this installer" \
  [ "$(tail -n "+$((before + 1))" "$SERVER_LOG" | grep -c '/old/latest')" -eq 1 ]
check "hand-off (/latest rolled back): hands off" contains "$ERR" "$HANDOFF_BANNER"
check "hand-off (/latest rolled back): the older release is Installed" \
  [ "$(cat "$HOME_LATEST/Applications/Farhelm.app/Contents/Versions/installed")" = 0.27.0 ]

HOME_DOWN="$WORKDIR/home-handoff-downgrade"
mkdir -p "$HOME_DOWN"
run_install "$MAC_TOOLS" "$HOME_DOWN" "$BASE/good" 1.2.3
check "downgrade premise: this installer's own install exits 0" [ "$RC" -eq 0 ]
check "downgrade premise: the record is the extended one" [ "$(record_fields "$HOME_DOWN")" -eq 5 ]
run_install "$MAC_TOOLS" "$HOME_DOWN" "$BASE/old" 0.27.0
check "downgrade: the older installer accepts the extended record and exits 0" [ "$RC" -eq 0 ]
check "downgrade: the older release is Installed" \
  [ "$(cat "$HOME_DOWN/Applications/Farhelm.app/Contents/Versions/installed")" = 0.27.0 ]
check "downgrade: the older installer leaves its own two-field record" [ "$(record_fields "$HOME_DOWN")" -eq 2 ]
check "downgrade: the app is launchable on the older release" app_launchable "$HOME_DOWN/Applications/Farhelm.app"
# 0.27.0 is below the upgrade floor, so updating it again is refused with the
# dedicated floor status, leaving the older installer's work as it was.
run_install "$MAC_TOOLS" "$HOME_DOWN" "$BASE/good-v2" 1.2.4
check "upgrade again from below the floor: the dedicated floor status" [ "$RC" -eq 76 ]
check "upgrade again from below the floor: the older release stays Installed" \
  [ "$(cat "$HOME_DOWN/Applications/Farhelm.app/Contents/Versions/installed")" = 0.27.0 ]
check "upgrade again from below the floor: the older two-field record is intact" \
  [ "$(record_fields "$HOME_DOWN")" -eq 2 ]

HOME_LAST_OLD="$WORKDIR/home-handoff-last-old"
mkdir -p "$HOME_LAST_OLD"
run_install "$MAC_TOOLS" "$HOME_LAST_OLD" "$BASE/last-old" 0.31.0
check "hand-off (0.31.0, the last release before this installer): exits 0" [ "$RC" -eq 0 ]
check "hand-off (0.31.0): hands off" contains "$ERR" "$HANDOFF_BANNER"
check "hand-off (0.31.0): the older installer wrote its own two-field record" [ "$(record_fields "$HOME_LAST_OLD")" -eq 2 ]

for boundary in floor:0.31.1-dev.0 candidate:0.31.1-rc.1; do
  fixture=${boundary%%:*}
  version=${boundary#*:}
  home="$WORKDIR/home-no-handoff-$fixture"
  mkdir -p "$home"
  run_install "$MAC_TOOLS" "$home" "$BASE/$fixture" "$version"
  check "no hand-off at $version: exits 0" [ "$RC" -eq 0 ]
  check "no hand-off at $version: this installer did the work" not_contains "$ERR" "$HANDOFF_BANNER"
  check "no hand-off at $version: the record is the extended one" [ "$(record_fields "$home")" -eq 5 ]
done

# Version numbers of any length order correctly on both sides of the floor:
# shell arithmetic overflows at 2^63, so the comparison must not use it.
build_good_release "$WWW/huge-major" 18446744073709551616.0.0
HOME_HUGE="$WORKDIR/home-huge-major"
mkdir -p "$HOME_HUGE"
run_install "$MAC_TOOLS" "$HOME_HUGE" "$BASE/huge-major" 18446744073709551616.0.0
check "huge major version: not handed off" not_contains "$ERR" "$HANDOFF_BANNER"
check "huge major version: exits 0" [ "$RC" -eq 0 ]
check "huge major version: this installer did the work" [ "$(record_fields "$HOME_HUGE")" -eq 5 ]
build_old_release "$WWW/huge-prerelease" 0.28.0-rc.18446744073709551616
HOME_HUGE_PRE="$WORKDIR/home-huge-prerelease"
mkdir -p "$HOME_HUGE_PRE"
run_install "$MAC_TOOLS" "$HOME_HUGE_PRE" "$BASE/huge-prerelease" 0.28.0-rc.18446744073709551616
check "huge prerelease number below the floor: handed off" contains "$ERR" "$HANDOFF_BANNER"
check "huge prerelease number below the floor: exits 0" [ "$RC" -eq 0 ]

# A release below the floor published with this installer (a floor set
# above the release's own version) would hand off to itself forever; the
# hand-off's marker makes the second hand-off a refusal instead.
build_old_release "$WWW/self-handoff" 0.28.9
cp "$REPO_ROOT/scripts/install.sh" "$WWW/self-handoff/install.sh"
(cd "$WWW/self-handoff" && sha256sum -- *.tar.gz install.sh >SHA256SUMS)
HOME_SELF="$WORKDIR/home-self-handoff"
mkdir -p "$HOME_SELF"
run_install "$MAC_TOOLS" "$HOME_SELF" "$BASE/self-handoff" 0.28.9
check "self hand-off: refuses" [ "$RC" -ne 0 ]
check "self hand-off: hands off exactly once" [ "$(grep -c "$HANDOFF_BANNER" <<<"$ERR")" -eq 1 ]
check "self hand-off: names the loop" contains "$ERR" "handed off to itself"
check "self hand-off: nothing installed" [ ! -e "$HOME_SELF/Applications/Farhelm.app" ]

build_old_release "$WWW/old-tampered" 0.27.0
printf '# tampered\n' >>"$WWW/old-tampered/install.sh"
HOME_TAMPERED="$WORKDIR/home-handoff-tampered"
mkdir -p "$HOME_TAMPERED"
run_install "$MAC_TOOLS" "$HOME_TAMPERED" "$BASE/old-tampered" 0.27.0
check "hand-off (tampered installer): refuses" [ "$RC" -ne 0 ]
check "hand-off (tampered installer): says it does not match" contains "$ERR" "does not match its SHA256SUMS"
check "hand-off (tampered installer): nothing in HOME changed" [ -z "$(find "$HOME_TAMPERED" -mindepth 1)" ]

build_old_release "$WWW/old-no-installer" 0.27.0
rm -f "$WWW/old-no-installer/install.sh"
HOME_NOINSTALLER="$WORKDIR/home-handoff-missing"
mkdir -p "$HOME_NOINSTALLER"
run_install "$MAC_TOOLS" "$HOME_NOINSTALLER" "$BASE/old-no-installer" 0.27.0
check "hand-off (no installer published): refuses" [ "$RC" -ne 0 ]
check "hand-off (no installer published): names the URL" contains "$ERR" "/v0.27.0/install.sh"
check "hand-off (no installer published): nothing in HOME changed" [ -z "$(find "$HOME_NOINSTALLER" -mindepth 1)" ]

# ===========================================================================
echo
echo "== summary =="
echo "$CHECKS checks, $FAILURES failed"
if [ "$FAILURES" -ne 0 ]; then
  exit 1
fi
