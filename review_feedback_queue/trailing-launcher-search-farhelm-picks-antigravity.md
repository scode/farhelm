# Launcher searches for "farhelm" or "helm" preselect the Antigravity agent over folders

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

Someone types part of a folder name such as `helm` or `farhelm` in the launcher's command field and presses Enter. That
used to pick the matching folder. It now picks the experimental Antigravity agent, because its new name contains
Farhelm's own name. If another agent was already chosen, that switch also drops choices made for it, such as its model.
If the word was meant as a session name, the offer to set the name is gone too.

## Details

Bucket: `other`. The wrong row is visible before Enter and that Enter launches nothing; what is lost is form input.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `launch-options/f1`

Launcher search for "farhelm", "helm" or "far" now preselects the experimental agent ahead of matching folders and
recent setups, and suppresses the session-name row

Location: `crates/gui/farhelm-gui/src/launcher/search.rs:510` (findings log line 5).

Commit: f548c7dfd3500d76e289257b1a295f895ab43b73.

Details: harness_word (search.rs:509-511) lowercases harness_label, now `antigravity (farhelm)`. An unlabelled query
offers every harness whose word contains the query (Scope::Harness block in search()), with no filter on the chosen
agent. The Group enum (search.rs:269-283) puts Harnesses before Folders and RecentSetups, and default_index falls back
to row 0 when no exact word matches. The agent is therefore preselected over a saved folder such as ~/work/helm-charts.
The name fallback needs rows.is_empty(), so it no longer appears for these words. Accepting Row::Harness
(view/search.rs:594) calls choose_harness (draft.rs:776), a full agent switch, which clears incompatible choices
(R-8RFZD) and loads the new agent's remembered wrapper prefix over the old one (R-KQFHG). The commit met the effect in
its own tests: search_tests.rs changed the query `ar` to `uard` because `ar` now adds this agent's row. No test covers
`farhelm`, `helm` or folder ordering against it; every_agent_type_is_discoverable only checks `antigravity`. Verify by
source, or with a search() unit test holding a history folder /home/me/helm-charts and the query `helm`. A fix could
rank a match that falls only in the parenthesised qualifier below folders, or give this agent type explicit search
words.

Suggested bucket: other. The highlighted row is visible before Enter, that Enter launches nothing (R-17G3N), and what is
lost is form input that can be re-entered.

Confidence: confirmed by source; not executed.

possible_cover: R-EYQVX and R-T7A0N describe ordinary matching but do not accept this.
releasing/changelog.d/antigravity-farhelm-name.md says `farhelm` finds the agent, so finding it is intended; the
displacement of folders and names is not mentioned.

proposed_drop: none.
