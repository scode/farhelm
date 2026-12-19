### What this was about

On a Mac with no `tailscale` command-line tool on its `PATH`, the helm falls back to the Tailscale app's own executable.
Until now it looked only in `/Applications`. A Mac where the Tailscale app sits in the user's own `~/Applications`
folder still could not connect to Tailscale hosts. You asked for `~/Applications` to be checked too, in the order macOS
itself uses.

The helm now tries the `tailscale` tool on `PATH` first, then the app in `~/Applications`, then the app in
`/Applications`. That is Apple's standard order for application folders: the user's own folder before the machine-wide
one. Tailscale still always runs in its command-line mode, whichever copy is found.

### Things you should know

- If the helm's home directory is unset, empty or a relative path, it skips the `~/Applications` check and goes straight
  to `/Applications`. A relative path would otherwise be resolved against whatever directory the helm runs in.
- One change goes beyond the plan, prompted by the review gate. To decide whether a copy can run, the helm now asks the
  operating system whether it may run that file. Before, any execute permission bit was enough, even one granted only to
  other users. With the new fallback, an app in `~/Applications` that its owner cannot run would have stopped the search
  and hidden a working copy in `/Applications`. The same check now applies to `tailscale` on `PATH`. The terminal host
  already searches `PATH` the same way.
- The change has not run on a Mac. Every test ran on Linux. The new tests feed the helm a home directory and app
  locations directly, so they do not depend on the test machine's own Tailscale install or settings. The code that reads
  the real home directory on a Mac is one line and has no test.
- The unreleased changelog entry for the earlier app-only fix now has a paragraph about this follow-up, so the release
  curation can cite both PRs as one entry. Its user-facing first paragraph is unchanged.

### Open questions and possible follow-ups

- Try it on a Mac with Tailscale installed only in `~/Applications`, and with Tailscale in both folders.
- The spec-compliance review noted an older gap that this change does not touch. A spec rule says a path that is not
  valid UTF-8 is refused with a message naming the path. When the Tailscale executable's path is not valid UTF-8, the
  helm's refusal does not name the path. This is hard to hit on a Mac, whose file systems do not allow such names.
  Adding the path to that message would close it.

### The PR

- PR 1 (#5714): the `~/Applications` fallback, the operating-system check of whether a file can run, tests, the two spec
  rules about finding Tailscale on a Mac, the TODO entry removed, and the changelog entry extended.

### Checks run, reused and skipped

All checks ran on Linux:

- The helm's Tailscale tests, through the test recorder:
  `cargo nextest run -p farhelm-helm --lib -E 'test(ssh::tailscale::tests::)'`. Run b36b6213 passed 14 of 14 before the
  review fixes, run 538a3f88 passed 14 of 14 after them. After run 538a3f88 only a test's doc comment changed.
- `cargo fmt --all -- --check` and `cargo clippy -p farhelm-helm --all-targets -- -D warnings`, both clean on the final
  code.
- The test-sleep check (every delay in the tests has a stated reason), `dprint check` on every changed Markdown file,
  `python3 releasing/check-changelog.py format` and `python3 -B scripts/spec-for check` (no errors).

Skipped: the rest of the workspace's tests, because nothing outside the helm's Tailscale discovery changed. The CI
workflow was not dispatched, so the change has not run on macOS.

### The review gate's outcome

The review gate (a fresh reviewer at the model and effort the plan names, with the test-authoring checklist) found one
problem: the permission check described above. It was fixed. A narrow second round confirmed the fix. Its one small
finding was fixed as well. That finding was a test that assumed the root account can always run any file with an execute
bit, which is not true in some containers.

The spec-compliance review covered the PR and the whole plan in one pass, since this plan has a single PR. It was clean.
Both spec edits the plan called for are in the PR as planned. Every rule the plan said to keep still holds. It found no
other rule that needs a change. Its only other note is the older gap listed above.

The user-facing text review was skipped: no in-app wording changed.
