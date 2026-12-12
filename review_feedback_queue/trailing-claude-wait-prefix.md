# Claude’s timed-spinner rule omits a reserved prefix

Reviewed commit: 963759a62e2b24f2e95ed9ba6ae1f21b53e23f74

## TLDR

The Claude activity rule omits a special case for lines starting with “Waiting for”. No live misclassification was
observed.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `agents/l4`, log line 31, reviewed `963759a62e2b24f2e95ed9ba6ae1f21b53e23f74`.

Location — `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:943-963`

TLDR: Farhelm's rule describes more Claude working lines than the reader accepts. No evidence that Claude actually emits
the excluded timed form.

Details: crates/farhelm-supervisor/src/agent_kind/INTERNALS.md:382-385 R-SGKRV describes a 'nonempty verb of one or more
words, an ellipsis and a parenthesized timer' with no reserved prefix. screen_reader.rs:943-958 commits every 'Waiting
for ' prefix to the background grammar and returns false unless the suffix is ' to finish' even adjacent to the box, so
a timed verb starting with these words cannot reach :959-963. An otherwise ordinary composer would read idle at
:862-871. This disagreement predates the patch (13c005d6e0c8d73e459d5969403545de47639e0c same file:940-957), recorded
only because this rule was rewritten and the branch changed.

Check timed form independently of the complete wait match or document the prefix.

Bucket other, confidence confirmed source discrepancy only. No such timed verb in checked Claude fixtures, no
established impact or lost work.

R-X67KB CONTRACT/agent-integration.md:196-200 requires an ordinary screen for a definite activity gap.

possible_cover unknown. proposed_drop false, record only preexisting spec discrepancy. No execution. Rechecked
f677bd92fbe8e8a2e05117c293808c31e9ce5f61 and prior 13c005d6e0c8d73e459d5969403545de47639e0c. The new adjacency check
changes complete background announcements. The older prefix reservation already excluded timed verbs at all distances.

R-SGKRV summary (INTERNALS.md:68-70) refers to its detail for spinner shape. Its :387-392 acceptance applies
specifically to a notice following a background wait, and R-WA0GF :400-404 covers a false positive, neither accepts this
unrelated exclusion. spec-lore/crates/farhelm-supervisor/src/agent_kind/HISTORY.md:23-24 records only the Stop hook
form. Potential highest consequence would require evidence of a real active timed form, no other cue and an unprompted
restart interrupting work as in l3. None shown. No regression attributed to this change.
