# Multiple prompts in flight before /clear drop all but the first from the uncertainty note and prompt history

Reviewed commit: e763e73314dfed3b34be1545661db6afd67e1127

## TLDR

If you submit more than one prompt and run `/clear` before the host acknowledges them, and the connection drops before
confirmation, Farhelm warns about only the first prompt in the singular and drops the rest from both the warning note
and prompt history without mentioning or counting them.

## Details

Bucket: `highest` (raised from `other` 2026-12-23; see the last section). From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### settle_cut_off drops before_clear[1..] and tests.rs asserts that omission

Reviewer record `gui-direct-agent-tests/f2` (finding, log line 2), corroborated with `self.cleared` omission by
`gui-direct-agent-view` Turn 2 synthesis; location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:2015-2024` and
`crates/gui/farhelm-gui/src/direct_agent/tests.rs:9441,9457-9460`.

- Reviewed commit: `e763e73314dfed3b34be1545661db6afd67e1127` (present at `fd420b4433d26e7b688db05d842c1979532731c4`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

Before `#5607`, only one prompt could be in flight (`sending`), while subsequent prompts waited in the local queue and
were accounted for by `/clear`'s local discard count (`DISCARD_ID`). Now that `#5607` sends every prompt immediately
(`view.rs:2548-2574`), multiple prompts can be in flight when `/clear` marks all of `self.in_flight` with
`before_clear = true` (`view.rs:3412-3414`).

When a reconnect settles them in `DirectAgentView::settle_cut_off`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:2015-2024`), `if let Some(first) = before_clear.first()` emits a
singular `UNCERTAIN_ID` note naming only `first` and discards `before_clear[1..]` without adding a remaining count
(unlike `more_unsent_text` for ordinary cut-off prompts in `view.rs:1812-1832`) and without pushing them to
`self.cleared` so they cannot be recalled from prompt history either.

In `crates/gui/farhelm-gui/src/direct_agent/tests.rs:9429-9460`
(`an_uncertain_send_stays_visible_beside_an_upload_failure`), the test was updated from queueing `"discard"` to sending
a second in-flight prompt `"second"` (`tests.rs:9441`) before `/clear` (`tests.rs:9446`), and asserts
`test_support::label(h.cx, UNCERTAIN_ID).as_deref() == Some("Delivery uncertain for the prompt before /clear — /evil<U+202E>cmd")`
(`tests.rs:9457-9460`), directly enshrining the silent omission of `"second"`.

How to verify: inspect `crates/gui/farhelm-gui/src/direct_agent/view.rs:2015-2024` and
`crates/gui/farhelm-gui/src/direct_agent/tests.rs:9438-9460`.

Fix: account for `before_clear[1..]` in `UNCERTAIN_ID` when `before_clear.len() > 1` (e.g., remaining count matching
`more_unsent_text`, keeping `self.cleared` / prompt history behavior consistent with `R-A70GF`) and update
`an_uncertain_send_stays_visible_beside_an_upload_failure` to assert that the second uncertain prompt is counted.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-direct-agent-tests/f2` (finding), group `gui-direct-agent-tests`, findings log line 2

### Extended by the trailing review through e734645f

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only; line numbers are at `e734645f07093eba5de0e895f525f62ace42e65b`.

Reviewer record `gui-prompts/l6`: still present in `settle_cut_off` (`direct_agent/view.rs:3009-3021`), with nothing
pushed to `cleared`. `bind_run` keeps `before_clear` prompts for the same path (`view.rs:3058-3065`), so a replacement
run behaves alike. The dropped prompts' files are not counted either. The module docs added by c7807bec1 (#6028) say a
closed run's note is the only case where a returned prompt goes uncounted (`view.rs:99-101`), which this contradicts.
`R-A70GF` names one such send, in the singular, and accepts no gap for several.

Fix: push every `before_clear` prompt's text to `cleared`, and count the others and their files in the uncertainty note.

Moved from `other` to `highest`. The bucket rests on a submitted prompt's text being lost with no copy. If the exemption
for something the user can recreate in a moment covers prompts, it is `high`. It loses several prompts silently, like
`trailing-closed-run-discards-later-in-flight-prompts.md`, and the two should share a bucket.

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-tests-1/f6`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`. Source and contract analysis only; line
numbers are at that commit.

The next send removes even the named prompt's last trace: `send_prompt` sets `uncertain_before_clear` to `None`
(`direct_agent/view.rs:3969`), and `settle_cut_off` (`view.rs:3300-3326`) never pushed that prompt to `cleared`. Until
then the note is one line cut at the pane's edge (`clear_notes`, `view.rs:8606-8628`), so the text of a long prompt is
never shown whole. `clear_leaves_a_missing_send_out_of_an_empty_editor` (`tests.rs:16738-16773`) asserts that the note
is gone after the next send and a reconnect.

Possible cover for the note's removal only: `R-CZFGC` says that a note on a run that can take prompts "stays until the
user's next send". It gives no reason, and it does not say that the text goes with the note.

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-view-1/f1`, `gui-direct-view-3/l3`, `gui-direct-tests-1/f4`,
`gui-direct-tests-4/f1`, `gui-direct-tests-6/f1`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`. Source and contract analysis only; line
numbers are at that commit.

Still present in `settle_cut_off` (`direct_agent/view.rs:3300-3326`). Five reviewers recorded it independently. New
points:

- A single prompt is lost too. The first prompt is not pushed to `cleared` either. The note holds only its first
  non-blank line (`with_prompt`), drawn cut to one row (`clear_notes`, `view.rs:8604-8628`). `drafts::note_sent` keeps
  the text, but only the command-name lookup reads it; no control offers it.
- `uncertain_before_clear` is one `Option`, so a later reattach that finds another such prompt overwrites a note still
  up.
- A closed run loses them the same way, since `settle_stale` calls `settle_cut_off` before its closed-run branch.
- The doc of `names_unsent_work` (`view.rs:2517-2530`) says that the surface stays parked so that such a prompt is
  "still named, and still in the prompt history". For these prompts the second half is untrue, so `R-CZFGC` parks the
  surface for a copy it does not hold.
- The host does not name them. `DiscardCounts::notice` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:1386-1398`)
  gives only a count, and only for prompts it had queued. If the inputs never reached the host, `/clear` did not run
  either, so the user's command did not discard them.
- `R-QHC43` also speaks of each such prompt: "if a reconnect leaves it unaccounted for, the app names it as uncertain
  and leaves it out of the editor".

Tests that send only one prompt before `/clear`: `tests.rs:16712`, `:16740`, `:16784`, `:16812`, `:16838`, and
`an_uncertain_send_before_clear_keeps_the_parked_surface` (`crates/gui/farhelm-gui/src/terminal/set/tests.rs:6661`).

Fix, beyond the above: join a note already up, and state in `R-A70GF` what happens to several sends and to their text.
