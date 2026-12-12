# Model and effort refusal can be hidden behind the still-open menu

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

The open menu can hide why a model or effort change failed.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l19`, log line 140, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1703-1707`

TLDR: When a setting is unavailable, Enter can appear to do nothing. The explanation sits at the end of the transcript,
outside the visible area when scrolled up, or under the command menu.

Details: An unavailable model/effort produces Run::Refuse (slash.rs:440-443). view.rs:1703-1707 keeps the menu open,
sets only refusal and requests no jump. Lines 2819-2842,3040-3092 draw the reason as the last transcript row while
3179-3190 anchors the menu to the ask bar and editor alone.

R-Q76YA keeps a scrolled-up reader in place. Thus with enough prior content the user gets no visible feedback. Even
while following, a 460px menu immediately above the editor can obscure the line (slash.rs:704-722, layers.rs:2799-2808).

At tip view.rs:1974-1979,3170-3187,3249-3275,3680-3693 anchors clear notices but not this refusal. Tip
tests.rs:4832-4843 checks only the label.

R-0GZCQ CONTRACT/global.md:51-52,223-233 requires surfaced failures.
website/src/content/docs/docs/using/work-in-a-session.mdx:293-296 expects a note under the editor. Pin refusal feedback
beside the editor within the anchor.

Check visible bounds with a scrolled transcript and an open menu. No claim that every window size obscures the full
line.

Bucket: high.

Confidence: confirmed. Source analysis only, no execution.

possible_cover: none. proposed_drop: false. Basis: cited source and contract above. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: The established route is a ready user scrolled above the bottom invoking an
unavailable setting (direct_agent/tests.rs:4832-4843 describes the actual control). view.rs:1974-1979 sets a notice with
no jump, :3482-3485 follows using only cached transcript count, :3527-3571 appends the local notice inside the scroller.
No untrusted metadata race needed. The 460px dimension is width, height is at most 260px (slash.rs:81-86). Overlap when
following the bottom is conditional on layout and is not necessary for the finding. Clear refusals are explicitly
separate at :3170-3185,3680-3693. Unlike l7 and ready r11, this does not require any earlier unsent notice. Keep high.
Interface clarification at f677bd92fbe8e8a2e05117c293808c31e9ce5f61: ready/r43 affects the same notice slot with the
menu closed and a previous failure. direct_agent/view.rs:1190-1204 stores Unsent::Dropped. A closed-menu submission at
:1465-1471, slash.rs:496-507 on a starting agent follows view.rs:1980-1981,1995-2014. It sets refusal without clearing
unsent, so :3249-3262 omits the retry instruction altogether. Tests.rs:6641-6673 (direct_agent/tests.rs) starts without
an earlier failed setup.

R-51AQN direct_agent/INTERNALS.md:318-321 requires this retry note. The gap named at :386-393 concerns file refusals.
Here l19 still applies when the notice wins that slot but appears offscreen, with no old failure or unsent note
required. A fix should both separate the notes and pin the setting feedback within the anchor.

possible_cover: related ready/r43, distinct suppression before layout. proposed_drop: false. No change to high or
confidence.
