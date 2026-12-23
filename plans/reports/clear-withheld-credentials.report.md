# Keep naming the agent whose old settings block a host

## What this was about

On sandbox and container hosts, older versions of Farhelm wrote settings into Claude's and Codex's own files. Farhelm
clears those once before it writes new launch credentials to the host. If the clearing fails, because the settings file
is malformed for example, the host shows a warning that names the agent, so the user knows which settings to repair.

If writing the launch credentials then failed too, the host showed only the failed write. The user could no longer tell
which agent's settings needed repair. An earlier plan (`recipe-claude-legacy-credential-cleanup`) made that more likely,
because Farhelm now rewrites the credentials file on every pass while the clearing keeps failing.

You decided on 2026-12-22 to narrow this plan to that warning, since the earlier plan already does the clearing.

Now, when both fail in one pass, Host details shows both problems. Replacing a credential that such an agent uses
reports both too.

## Things you should know

- What Farhelm writes to the host, removes from it or records about it is unchanged.
- A pass that runs out of time still shows only the timeout, as before. The next connection retries.
- Replacing a GitHub token on such a host reports only the failed write, not the agent's settings problem, because a
  save reports only what affects its own choices. Host details shows both.
- The rule for failed clearing (R-5QXB1) now says that the warning names the agent even when the write fails, except on
  a timeout. It also now spells out existing behavior: Farhelm rewrites or removes the credentials file even when it
  doesn't know what the file holds. The wording is the plan's. The history file records your decision.
- One edit the plan didn't list: adding a test reference put the credentials part of the product spec slightly over its
  size limit. To make room, the detail sentence for gateways that need extra headers (R-WFWGH) was removed. It only
  repeated that rule's summary, which stays.

## Open questions and possible follow-ups

None.

## The PRs

- #6003 `fix: name the agent when its host's credentials can't be written`: the fix, one new test, one changed test
  expectation, the rule edits, a changelog fragment and the removed TODO entry.

## Checks

Run now:

- `cargo nextest run -p farhelm-helm --lib -E 'test(credential_delivery)'`: 72 of 72 passed (recorder run
  7c0ec939-71f2-4633-af56-993ab292bbe0). An earlier run failed because the new test expected the wrong wording for the
  JSON error (cc863952-2b8a-4500-8f0f-7f4fce1bd25f). The test was corrected, not the code.
- With the fix taken out, the new test and the changed one both fail, as they should
  (2b5afc05-b7ed-4f9b-9a94-9122807b0ca1).
- Clippy for `farhelm-helm`, formatting, the test-sleep check, the spec check, the TODO check and the changelog check:
  clean.

Reused: none.

Skipped: end-to-end, desktop, installer and provisioning container tests, because nothing here reaches them.

## Review gate

- Code review (Opus, high effort): no problems found; three overlong comment lines were rewrapped.
- Spec-compliance review of the whole change: reviewed clean at the delivered revision.
- User-facing text review: skipped. No text the user sees was added or reworded. Two existing messages now appear
  together, joined the way Farhelm already joins them for GitHub failures.
