### What this was about

A remote agent might ask you to open a preview at `localhost:8123`. On Linux, opening that link would reach whatever is
listening on port 8123 on your own computer. The old card offered to allow all local-network links from the host without
explaining where this one would go.

### Things you should know

As agreed, the card names the remote host and port, keeps the full link visible and warns that opening it reaches this
computer. Open waits for the usual pause and opens the original link once. Deny opens nothing. Neither choice saves
permission.

This applies to remote loopback links with a nonzero port, including the default HTTP and HTTPS ports. Port zero and
local sessions keep their usual cards. Public-link permission alone doesn't cover local-network links. You can still
grant local-network access in host settings, and existing grants still work without a card. Linux gains no tunnel.
Clicking links in a terminal or transcript works as before.

### Open questions and possible follow-ups

The Mac tunnel card explains where Open goes but omits why allowing public links alone still leaves a prompt. That
omission predates this change. The plan explicitly preserves the Mac warning, so I left it for separate review.

### PRs

- [#7109](https://github.com/scode/farhelm/pull/7109/changes) limits Linux approval of remote localhost links to Open
  and Deny.

### Checks run, reused and skipped

- Ran `cargo nextest run --locked -p farhelm-gui --lib -E 'test(approvals::)'` on Linux. All 150 tests passed at
  `2cb48152` (`6f4e48e9-f7ca-4b31-a90f-176877f9d2d9`). With the added check of visible and accessible text, all 151
  passed at `1944a5b5` (`08a835ad-6b5c-4f42-8973-691d16804f7f`). These cover the pause and both platforms' answer sets
  using injected platform choices. After the wording edit, all 151 passed again (`657080be-1710-446e-b2b7-c01a87c81f60`,
  `5c3d728e`, identical tree to `4cba0175`).
- Checked existing helm tests for one-time opening, denial and saved permissions by inspection. The helm didn't change.
  No native Mac run or broader GUI suite because the change is confined to the approval card and no screenshot fixture
  shows this request. No earlier runtime results needed for the final run.
- Spec, instruction, changelog, Rust and Markdown formatting and test delay checks passed. Reused the delay, Markdown
  and changelog checks from `1944a5b5` because only a Rust string and its expected value changed. The spec checker
  reported 370 warnings. Those on touched files concern existing wording and links.

### Review gate

Independent code review led to clearer names and test diagnostics and a test of how the card displays and reads out a
host name containing a direction control. Full spec review passed at `1944a5b5`. The wording review led to “Allowing
public links doesn't cover local-network links.” I verified the correction and its test locally. No review finding
remains open for this change.
