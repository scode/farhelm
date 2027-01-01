# Cutting an RC release

The RC procedure: settling base, version (with the version default) and announcements, the bump, the pre-tag checks, the
tag, the signing handoff for the maintainer, and closing the bump PR. It is the main file of the RC release reading list
in `releasing/AGENTS.md`, and the dev release reading list includes it, because a dev release follows it with `dev` in
place of `rc`, except for the announcement steps.

> NOTE: In an unattended run (plan executor, landing monitor, delegate), an instruction here to ask, confirm with, or
> propose to the maintainer follows `AGENTS.md`, "Unattended runs".
>
> NOTE: When the release stops to wait on the maintainer at a point where this procedure already waits (a question it
> says to ask, a line or task only they can do, an approval or verdict, a problem you cannot get past), send an urgent
> notification first, per `releasing/AGENTS.md`, "Notifying the maintainer". That adds no stops: what runs without
> asking also runs without a notification.

An RC exists so the maintainer can `curl | sh` a candidate onto a real machine before the work being tried merges.
Selected announcement text lands separately on main before the tag. The TAG, not any merge, is what triggers the release
workflow, so an RC can be cut from the tip of an unmerged PR stack — that is a normal move here, not a trick
(v0.2.1-rc.1 and rc.2 shipped this way on 2026-09-01, trialing the Farhelm.app bundle and the clipboard fix before
either landed).

An RC carries no curated notes. Its tag finds no `## vX.Y.Z` section (the section is written when the stable release is
cut), so the workflow publishes the download tables alone. The one exception is an RC cut after the stable section for
the same version has already landed on main: the workflow then falls back to that section and titles it with the RC
version. Preflight prints that title and the borrowed notes.

When asked for an RC, settle the base and version first, along with the announcement selection below. Use the request
and the defaults below to choose the source and version.

- The base is current `origin/main` by default. "Cut an RC with this stack" selects the stack tip. Ask about the base
  only if the maintainer specifies a source that cannot be resolved unambiguously.
- Use an explicit version as given. If its tag is taken, ask for another version. Never reuse a tag.

When the request omits the version, use the most recently published release to pick the target `X.Y.Z`. Check published
releases including prereleases, ordered by publication time; GitHub's `releases/latest` endpoint excludes prereleases
and cannot answer this question.

- If the most recent release is `X.Y.Z-rc.N`, continue `X.Y.Z`.
- Otherwise take the next minor after the most recent stable `vA.B.C`, i.e. `A.B+1.0`. If there is no published stable
  to bump from, ask for the version.

For that target, check local and origin tags. Use one more than the highest numeric RC number already tagged or
published for `X.Y.Z`, starting at `rc.1` if there are none. A build may still be running, have failed, or have been
left unfinished when fixes landed. Its number is spent either way. If `v0.48.0-rc.14` is the latest published release
and `v0.48.0-rc.15` is already tagged, proceed with `v0.48.0-rc.16` without asking or waiting for the earlier build.

Check that the tag is available and announce the exact version and base.

In that same request-settling reply, ask about in-app announcements per `releasing/AGENTS.md`, "In-app announcements".
The first candidate asks which to include; later candidates show main's selected list for `X.Y.Z` and its prereleases
and ask whether to add or change any. This question still needs an answer when the base and version are explicit,
including "cut an rc with this stack". A request that already answers it ("no announcements") needs no further answer.
Do no other release work until it is answered. Fix-forward attempts carry over the settled list without asking again,
and dev releases follow their exemption in `releasing/.agents/dev.md`.

With the base, version and announcements settled, the process is:

- Start the risk report (`releasing/.agents/risk-report.md`, "The release risk report") and let it run while the rest of
  this list proceeds; it does not hold up the tag.
- If the maintainer selected announcement additions or changes, edit the table, validate it and merge the small PR on
  main per `releasing/AGENTS.md`, "In-app announcements", before making the release bump. For an RC based on main, use
  main after that merge as the base.
- For an RC based on an unmerged stack, carry main's current table onto that stack tip in a separate announcements
  commit when it differs, then put the unchanged two-file bump commit above it. This includes a candidate with no new
  selection: earlier selected announcements must reach it too. Give the temporary announcements commit its own stable
  bookmark and draft PR per the `jjstack` skill, based on the original stack tip; give the bump its own bookmark and
  draft PR based on that announcements bookmark. Each PR still holds exactly one commit. These two temporary PRs are
  closed without merging after verifying signed publication or on permanent abandonment. The announcements PR on main
  has already landed the text. Do not rewrite the stack's original PRs or merge them for the release. Dev releases skip
  this step and keep their selected base's table unchanged.
- Check the source workflow first per `releasing/.agents/workflow.md`, "Before a tag". For current sources bump
  `[workspace.package]` in `Cargo.toml` to `X.Y.Z-rc.N` and refresh `Cargo.lock` with `cargo metadata`. Commit only
  those two files as `chore: release X.Y.Z-rc.N`. Increment N per attempt. Never reuse a tag.
- Before tagging, run `python3 releasing/candidate.py preflight vX.Y.Z-rc.N` and check the four filenames and title.
- Run `cargo clean` (see `releasing/.agents/build-outputs.md`, "Build outputs"), then start the local version-parity
  tests (`cargo nextest run -p farhelm-helm --lib -E 'test(provisioning::assets)'`, through the recorder). At an RC or
  dev release, proceed to the PR and tag below without waiting for this run: it runs alongside GitHub's builds, whose
  gate includes the same tests. A clean local build can take minutes before these small tests execute; preserving a
  prerelease number is not a reason to delay the GitHub build. Retain and report the local result too, and fix a failure
  forward under the existing procedure.
- Give the bump its own PR (above the announcements commit when needed, otherwise on the stack tip or main). The small
  announcements PR is the only RC-specific merge this procedure authorizes; the bump and the in-flight stack never merge
  for the release's sake. Push the tag `vX.Y.Z-rc.N` at the bump commit and the workflow runs from the tag. Its build
  gate runs the retained Rust targets, including the full farhelm integration suite, JS, CentOS, and native desktop
  checks (see `AGENTS.md`, "Tests and validation", and the inventory in `.agents/validation.md`); that gate is the
  release's validation, so local slow-battery reruns are not a prerequisite for tagging.
- Watch the workflow run to completion rather than fire-and-forgetting it, then verify the GitHub release: every asset
  the release contract names present, no signed site files and the release marked prerelease.
- Follow `releasing/.agents/workflow.md`, "Signing handoff". Ask the maintainer to sign and publish in their separate
  environment at the version path, leaving `/latest` alone. The signed inventory includes the four archives and tagged
  installer. Ask them to confirm once signed. For an optional trial after publication, they can quit the desktop app,
  run the following pinned install and relaunch.

  ```
  curl -fsSL https://get.farhelm.io/vX.Y.Z-rc.N/install.sh | FARHELM_VERSION=vX.Y.Z-rc.N sh
  ```
- Once the maintainer confirms signing ("signed" is enough), fetch `SHA256SUMS`, `SHA256SUMS.minisig` and `install.sh`
  from `https://get.farhelm.io/vX.Y.Z-rc.N/`. Verify the signature with a key in the tagged release's key ring and
  require the exact trusted comment `farhelm vX.Y.Z-rc.N`. Compare the checksums byte for byte with the validated
  handoff and check the installer's SHA-256 against its signed entry. Check that `https://get.farhelm.io/latest` still
  names the last promoted stable release. If any check fails, report it and keep the PRs open until resolved.
- As soon as those checks pass, close the version-bump PR and then any temporary announcements PR without merging
  either. Keep the tag and published release intact. Run `cargo clean` again (see `releasing/.agents/build-outputs.md`,
  "Build outputs"). The tag preserves the release commits. Installation, brick testing and the decision to ship to users
  are separate. Don't ask for or wait for any of them before cleanup.
- A failed tag build publishes nothing; fix forward (`releasing/.agents/fixing-forward.md`, "Fixing forward") and cut
  `rc.N+1`. The stale tag stays (tags are never deleted; the incomplete-release recovery in
  `releasing/.agents/workflow.md`, "The release workflow", deletes only a GitHub release, and keeps the tag).
- Close the version-bump PR without merging when its release attempt is permanently abandoned, including when a fix
  requires another RC and a new version-bump PR will supersede it. A temporary pause or a recoverable workflow rerun is
  not permanent abandonment; keep the PR open while that same release attempt remains active. Close its temporary
  announcements PR too when abandoning the attempt, after closing the bump PR; leave the original stack's PRs alone.
- One jj side effect to expect: once the rc tag is fetched, jj treats every commit under it as immutable, so a later
  mid-stack rewrite of those commits (a fixup round after the trial, say) needs `--ignore-immutable`. That is safe —
  rewriting creates new commits and the tag keeps pointing at what it tagged — but it will otherwise refuse with
  "immutable commits are used to protect shared history" at exactly the moment a trial's feedback wants applying.
