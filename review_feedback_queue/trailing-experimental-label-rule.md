# Experimental warning summary reverses the rule for post-selection labels

Reviewed commit: 6332794c6ee38d27ce286970b8961bb945124be5

## TLDR

The experimental warning summary tells maintainers to mark labels the detailed rule exempts. The rationale assumes the
warning stays beside Launch even after scrolling.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### Experimental warning summary reverses the rule for post-selection labels

Reviewer `badge/badge1`, log line 2, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `CONTRACT/direct-agents.md:18-21,53-63`

TLDR: Following the short product rule would put extra warnings on already selected agents and allow an incomplete
warning.

Details: R-X7A0R says “badge wherever the harness appears” without a pointer, but lines 56–58 require post-choice labels
such as the YOLO question and main action to “carr[y] no badge” because the chip and callout already identify it. Lines
59–63 additionally require “Experimental” in each accessible name and a non-focusable note explaining instability and
suggesting terminal mode.

R-R6TZG (CONTRACT/keyboard-focus.md:161-165) requires exposure, not that specific name. The history
spec-lore/HISTORY.md:1035-1043 confirms the choice locations. This fails .agents/spec-compliance-review.md:226-228 “An
exception that would reverse a decision is named in the summary line itself, or the line explicitly points to its
detail”. Limit the summary to agent choices and the held agent, mention accessible names and the note, and point to
details for wording and exclusions. Same text at tip lines 18-21,69-79. Spec issue only, no running behavior inferred.

Bucket other, confirmed by source.

possible_cover none. proposed_drop false, basis the conflicting instructions.

**bucket** — other

**confidence** — confirmed

**possible cover** — null

**proposed drop** — false

### The marking rule assumes the scrolling warning is always beside the pinned action

Reviewer `badge/badge24`, log line 77, reviewed `6332794c6ee38d27ce286970b8961bb945124be5`.

Location — `CONTRACT/direct-agents.md:56-58`

TLDR: The rule explains the lack of a second warning at Launch by saying the first is on screen beside it. The form can
scroll away independently of the Launch button. This is an inaccurate rationale in the changed specification, not an
additional requirement to badge the footer.

R-X7A0R at tip CONTRACT/direct-agents.md:72-76 says the post-selection labels carry no badge “since the badge on the
chip (or on the held agent) and the callout are on screen beside it.”
crates/gui/farhelm-gui/src/launcher/view.rs:2093-2097,2121-2123,2933-2972 puts the choice and note inside the scrolling
form. :2062-2067,3170-3179,3200-3218 puts the target name on the separately pinned action. view_tests.rs:698-740
explicitly checks the minimum window's independent scrolling. :4307-4333 checks ordering in layout bounds only. The two
areas can be separated even in a stable frame. Correct the rationale to refer to marking the choice in the same form, or
specify when visibility really is required.

Check with a tall form. No claim that the note must stay pinned or was absent in execution. R-X7A0R's post-selection
exclusion is explicit, and the issue is the rationale itself.

Bucket other. Source only. Concrete source path in New: pinned tip launcher/view.rs:2947-2956 puts the directory browser
after the choices. launcher/view/browse.rs:206-225,246-255 puts a separate button for every returned directory in a
vertical stack with 8px gaps. Scrolling to the end of a long listing can put all agent choices outside the body
viewport. components/dialog.rs:512-542,670-714 draws the bounded scrolling body and footer as siblings.

R-A646P CONTRACT/launcher-composer.md:185-192 still keeps the target in the main action’s accessible name. Reviewed
revision launcher/view.rs:2101,2906-2938,3139,3166 corresponds to the tip references above. This qualifies the factual
explanation in badge1, no suggestion of an additional consent or launch violation. Verified a sufficient listing size by
source. launcher/view/browse.rs:55-74,94-114 allows ordinary New on an existing host regardless of agent.
crates/farhelm-supervisor/src/service/core.rs:144,6135,19756 allows 200 children. At 8px between adjacent children the
gaps alone span 1,592px, exceeding the 704px wide-layout height in launcher/view.rs:3210-3218. The footer remains
reachable when the warning scrolls away.

**possible cover** — Related to badge1's rule summary, separate detail premise. Same spec edit can handle both.

**proposed drop** — false

**bucket** — other

**confidence** — confirmed

**potentially highest** — false

**basis** — Pinned action and scrollable choices do not guarantee simultaneous visibility. No proposed drop.
