## What this was about

In an Antigravity (ACP) session, Farhelm keeps track of at most 256 of the agent's tool calls. With more than 256
running at once, it forgot the oldest one without saying so. If the agent then asked permission for that call, Farhelm
took it for a new one. The request could show only a short title such as "Run command", without the command or diff the
agent had reported earlier, and you could still click Allow.

At triage you chose one protection for the ways Farhelm can lose track of what a tool would do: it cancels permission
requests it can't vouch for and shows a warning. It already covered lost agent output (#6002) and messages too long to
read (#6022). This plan extends it to forgotten tools. Once Farhelm has forgotten a running tool, it cancels any request
it can't match to a tool it still tracks. The warning reads: "the agent asked for permission after running more tools at
once than Farhelm keeps track of, and Farhelm cannot tell exactly what the request would allow; the request was
cancelled".

## Things you should know

- Tools Farhelm still tracks can be approved as before, because nothing about them was lost. So can a tool the agent
  starts afterwards, including the forgotten one if the agent reports it from the start again.
- Every other request is cancelled, even a harmless one about a tool the agent has not started yet, since Farhelm can't
  tell it from a request about the forgotten one. That lasts until the agent finishes a turn or you use `/clear`. It
  also lasts through a new prompt sent mid-turn and a supervisor restart.
- Farhelm says nothing at the moment it forgets a tool. The warning appears only if a request is cancelled because of
  it.
- Tools replayed when a conversation is reloaded on Restart don't count, however many there are. Counting them would
  have cancelled the first requests after every Restart of a conversation whose history holds more than 256 tools
  without an ending.
- The release notes draft has an entry, although the plan called for no release note, because this is a fix users can
  see. It suggests merging it with the entries for the two earlier causes.

## Open questions and possible follow-ups

- One known way to lose track of a tool isn't covered yet: a damaged message that may have been about a tool. A later
  request can then show old or missing details and still offer Allow. I left it because it has its own plan in the queue
  (`lost-tool-details`), which runs after this one.
- A tool forgotten while `/clear` is still running isn't covered. A later request about it can still be approved from
  its short title. That can happen in the old conversation, if the clear fails, or in the new one, if the tool is
  forgotten while Farhelm is still setting its mode, model and effort. I left this because the rule you approved covers
  only a session that is ready and not running a `/clear`, and widening a rule about permissions is your decision. The
  product rule now states the gap for the old conversation (R-2G0T3). You can accept it or have it covered, which is a
  small change. On its own I wouldn't do it, because it takes more than 256 running tools during the short time a clear
  takes. But messages too long to read have the same gap, and the report on `acp-overlong-tool-call-guard` recommends
  covering that one. If you agree to that, cover both together.
- A forgotten tool's row in the conversation keeps saying "running", even after the tool or the turn ends, until you
  Restart the session. If the agent reports the tool from the start again, it gets a second row. The second row departs
  from the rule on tool rows, which says a running tool that is reported again keeps its row, except after lost output
  (R-5B6V2). Both were so before this plan. I left them because this plan is only about permission requests, and
  changing the rows or the rule is a separate decision. I don't recommend a follow-up, because a session has to run more
  than 256 tools at once to get there.

## The PRs

- [#6030](https://github.com/scode/farhelm/pull/6030/changes): the protection, its tests, the updated product rule, and
  this problem's entry moved from the review queue to the triage archive.

## Checks

Run now, on Linux, and passed:

- The supervisor's direct agent tests:
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^direct_agent::/)'`, 336 passed (run
  `df86b002-510d-45e0-8a1b-af205b730d44`). An earlier run had one failure, a mistake in one of the new tests, which I
  fixed (run `8c29918f-5794-4bec-ba8b-ff0fbc3da43d`). Only comments, documents and this problem's entry in the triage
  archive changed after the passing run.
- To check that the four new tests catch the defect, I ran them against two deliberately broken versions. With the
  protection taken out, the two tests that expect a cancelled request failed (run
  `265767da-a8d3-4d36-8ad3-095e6cfca09d`). With it applied to every forgotten tool, ended and replayed ones included,
  three failed (run `a656be4f-9b62-49ba-9171-9334ab6e4aad`). Both are as expected.
- `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `scripts/check-test-sleeps.py`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  `releasing/check-changelog.py format`.

Run now, and did not pass: `dprint check` on the edited Markdown files. It complains about the triage archive, but only
about entries that were there before. It has no complaint about the entry this plan added or about the other files. I
left the old entries alone because archived records are not reformatted.

Reused: nothing.

Skipped: the app, helm, installer and end-to-end tests, because the change is inside the supervisor's handling of one
agent's messages and changes no message or saved format. No test ran against the real Antigravity agent, since getting
it to run more than 256 tools at once isn't practical.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found no bugs. Its four small points were all fixed: the
  `/clear` limit is now stated in the rule and the release notes draft, a test comment claimed more than the test
  checks, and a PR number was still to be filled in. It also offered an optional test for the `/clear` case. I left that
  out because it would only hold in place a gap nobody wants kept.
- The spec-compliance review: reviewed clean. Only the PR number in this problem's entry in the triage archive was
  filled in afterwards.
- The user-facing text review was skipped because this change adds no text in the app. The warning's wording landed with
  the plan for lost output (#6002), whose text review ran on that change, though nothing could show this warning until
  now.
