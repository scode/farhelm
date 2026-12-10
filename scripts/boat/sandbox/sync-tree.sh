#!/bin/bash
# Make a warm `exec` tree match a freshly uploaded pack of the working copy, keeping its build output, so the next
# build there is incremental (`boat-tests.ts exec`).
#
# Usage: sync-tree.sh <stage> <tree> <source id>. Reads <stage>/src.tar.gz; writes <stage>/source.txt.
#
# Here's the TLDR of what the tree ends up as, and why each part is shaped that way:
#
# - The pack is extracted into a fresh <stage>/src, never over an earlier extraction, so a file the working copy no
#   longer has cannot ride along from a previous sync.
# - rsync then mirrors it into the tree comparing content (`--checksum`) and setting no file times (`--no-times`): a
#   changed file gets the time of this sync, newer than any earlier build, whatever time it had locally, so Cargo
#   rebuilds what changed; an unchanged file is not touched and keeps its time, so Cargo rebuilds nothing for it. A
#   size-and-time comparison would get both wrong, since local times say nothing about the tree's last build.
# - `--delete` removes everything else, ignored files included, except the protected build directories: every
#   `target/` and `node_modules/`, and the pinned nextest in `/.ci-nextest/`. The list is explicit rather than taken
#   from `.gitignore`, because nested `.gitignore` files ignore things like `Cargo.lock` and `debug` that are tracked
#   source elsewhere, and a filter built from them would keep stale copies of those.
# - `.git` is replaced by a one-commit repository of exactly the shipped files, for the scripts that read git
#   metadata (a tree with no repository fails them in confusing ways). It is built from <stage>/src, so it never
#   picks up build output, whatever the tree's ignore rules say. Its index carries <stage>/src's file times, so the
#   first `git status` in the tree rehashes the files once.
set -u
stage=$1 tree=$2 source=$3
rm -rf "$stage/src" || exit 1
mkdir -p "$stage/src" || exit 1
tar -xzf "$stage/src.tar.gz" -C "$stage/src" || exit 1
rsync -a --checksum --no-times --delete \
  --filter='P target/' --filter='P node_modules/' --filter='P /.ci-nextest/' --exclude=/.git \
  "$stage/src/" "$tree/" || exit 1
rm -rf "$tree/.git" || exit 1
git init -q "$tree" || exit 1
# `--force`: every file in <stage>/src was shipped as source, including the ones a nested `.gitignore` names.
git --git-dir="$tree/.git" --work-tree="$stage/src" add --all --force || exit 1
git --git-dir="$tree/.git" -c user.name=boat-exec -c user.email=boat-exec@localhost -c commit.gpgsign=false \
  commit -q --no-verify -m "boat exec sync of $source" || exit 1
printf '%s\n' "$source" >"$stage/source.txt" || exit 1
echo "synced $source into $tree"
