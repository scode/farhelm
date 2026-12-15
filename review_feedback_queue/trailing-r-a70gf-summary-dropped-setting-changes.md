# Spec text: R-A70GF summary dropped the detail obligation that setting changes leave notes intact

Reviewed commit: e763e73314dfed3b34be1545661db6afd67e1127

## TLDR

No runtime bug, but the summary line of GUI rule `R-A70GF` no longer mentions that `/model` and `/effort` setting
changes must leave unsent, dropped, and uncertain-prompt notes intact (or point to the detail's accepted gaps).

## Details

Bucket: `other`. From the trailing review of
`eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-A70GF summary-vs-detail mismatch in crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md

Reviewer record `gui-direct-agent-view/f5` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:40-42`.

- Reviewed commit: `e763e73314dfed3b34be1545661db6afd67e1127` (present at `fd420b4433d26e7b688db05d842c1979532731c4`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:40-42`, commit `e763e733` rewrote the `## Summary` bullet for
`R-A70GF` from:

`...replacement runs and closed sessions drop waiting prompts with a note that setting changes leave intact (gaps in detail).`

to:

`- R-A70GF: Beyond R-PXT0D, nothing is resent: an in-flight prompt settles on the supervisor's answer, returns refused once a later one settles, or on reattach by the snapshot, put back (a cut-off retraction only if it never went) or named beside a draft (uncertain after `/clear`); new runs and closed sessions drop it with a note.`

However, the detail section (`CONTRACT.md:147-149`) retains the obligation: "A setting change such as `/model` or
`/effort` sends no prompt and settles none, so it leaves every note this rule describes in place, whether it goes
through or is refused: a prompt put back or named beside a draft, one named as uncertain at `/clear`, and the first of
the prompts dropped." (And lines 151-161 retain three accepted gaps.)

Concrete failed case per `.agents/spec-compliance-review.md` ("Spec edits"): a reader following only `R-A70GF`'s summary
clears editor notes (`unsent` / `uncertain_before_clear`) when `/model` or `/effort` runs (matching `send_prompt`),
violating the detail obligation.

How to verify: compare `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:40-42` against lines 147-161.

Fix: restore the setting-change clause and gap pointer in `R-A70GF`'s summary, for example ending with
`, left intact by setting changes (gaps in detail)`.

### Provenance

Trailing code review of `eb65f30ac97ace103892d916d4adaabb1ef9858b..fd420b4433d26e7b688db05d842c1979532731c4` (run
`eb3a347b-f6e7-4660-8130-28db9ff8cef3`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `gui-direct-agent-view/f5` (finding), group `gui-direct-agent-view`, findings log line 10
