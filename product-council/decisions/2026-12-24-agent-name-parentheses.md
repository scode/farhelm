# What is left to do about agent-name wording in the launcher and Settings?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of agent-name-parentheses
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-26)

## The question

Six visible messages in the New session launcher and Templates editor were reworded so agent names ending in parentheses
(like "Antigravity (Farhelm)" and "Grok (old)") no longer get wrapped in extra parentheses or followed by "'s". Two
questions came out of reviewing what landed:

1. **Screen-reader labels on Settings section buttons.** While searching Settings or editing a custom agent whose name
   ends in a parenthesis, screen readers still hear adjacent parentheses such as "Antigravity (Farhelm) (1 match)".
   Leave it alone for now, plan a follow-up TODO, or fix it immediately?
2. **Anything else in the report.** Does anything else in this plan's report or landing notes need action?

## As the user

1. Using a screen reader to search Settings, I hear "Antigravity (Farhelm) (1 match)". Even with punctuation spoken
   aloud it is slightly clumsy, though the agent name and match count remain clear.
2. The six reworded launcher and template messages read cleanly and preserve all needed distinctions.

## Decision

1. **Screen-reader labels in Settings (confident): leave them alone for now with no follow-up task**, and reword them
   (for example using commas) the next time Settings navigation is edited. Nothing is misleading or lost, and spending a
   dedicated change on it is not justified while upcoming Settings navigation work is already planned. Screen-reader
   users with punctuation spoken still hear adjacent parentheses on those few labels (avoidable by changing the shared
   sidebar labels, small).
2. **Anything else (confident): nothing else needs to happen for this change.** Leave custom agents showing their ID in
   parentheses beside user-chosen names, and do not add a separate test just for the unchanged "(not supported)" labels
   that the Templates editor shows after a permission or effort choice. The unrelated host install and uninstall tests
   that silently skipped themselves at landing are already handled under the Antigravity question-forms review. A user
   who gives a custom agent a name ending in a parenthesis still sees adjacent parentheses beside its ID (avoidable by
   changing the separator, small).

## Why

Inspecting the Settings sidebar shows the actual footprint is smaller than the report suggested: retired agents are not
listed in Settings, and built-in agent sections have instant-save switches so they never gain an "(unsaved changes)"
suffix. Only search match counts for Antigravity (Farhelm) and user-named custom agents ending in `)` hit adjacent
parentheses, and all three shared strings live in `settings/frame.rs`. Because Wave 4 is about to touch Settings
navigation, folding the wording tweak in later costs nothing extra.

## Where the members differed

- **Q5 (Settings screen-reader labels):** All three members agreed from the start to leave it without a TODO.
- **Q6 (Anything else):** In round 1, Members A and C chose Option B solely because the landing notes mentioned three
  unrelated silently-skipping host install/uninstall tests with no TODO entry. Once round 2 confirmed those three tests
  already have their own dedicated question in `direct-agent-antigravity-questions` in this review batch, A and C joined
  B on Option A (nothing else needed for this plan).

## Members' answers

### Q5: A, first answer

#### As the user

I use a screen reader and search Settings. I hear "Antigravity (Farhelm) (3 matches)". Depending on my settings I hear a
pause or the word "parenthesis". It's slightly clumsy, but I understand which section it is and how many matches it has.
I wouldn't report it.

#### Decision

Leave it, with no TODO. Whoever next edits those buttons can reword them.

#### Why

- **Nothing is lost or misleading.** The agent's name comes first and the extra fact follows.
- **The original complaint was about how nested parentheses look.** These two sit side by side, and nobody sees them on
  screen.
- **It's one place.** I checked the code, and the wording comes from a single spot shared by all Settings sections. Host
  settings uses the same pattern for unsaved changes, but with page names and not agent names.
- **The fix is tiny, but tracking, reviewing and landing it costs more than it gives.** There are more useful
  accessibility gaps in the review queue, such as a tunnel warning that isn't announced at all.

#### What the user would still run into

Screen reader users hear two parenthetical phrases in a row for a few agents, while searching or with unsaved changes.
Nothing fundamental requires it. A typical user wouldn't be bothered, because the meaning stays clear.

#### Doubts

I haven't listened to it with a real screen reader. If it sounds confusing there, rewording is easy.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I search Settings for Antigravity with a screen reader. I want to distinguish the two Antigravity entries and hear how
many results each has. If I have punctuation spoken aloud, another pair of parentheses around the count adds noise. I
can still identify the entry and understand the count.

#### Decision

Leave this for the next edit to Settings navigation, without a separate TODO. Then use a comma between the section name
and its status consistently across the sidebar.

#### Why

The brief overstates the examples. Antigravity (Farhelm) currently has two searchable entries, the experimental notice
and the explanation that it has no settings. Its page has no editable draft, so it cannot acquire the unsaved-changes
suffix. A custom agent can have both a parenthesized name and unsaved changes.

The accessible name still contains the full name, count and applicable edit status. The individual search results
already separate an agent's name from the result with a comma. That would be a sensible convention to reuse.

The change is straightforward, but I see little reason to commission a separate plan for it when Settings work is
already coming.

#### What the user would still run into

Someone who listens to punctuation may hear extra words whenever searching for this agent, or editing a similarly named
custom agent. Changing the shared sidebar wording and its text assertions would remove that annoyance. No information or
action is missing in the meantime.

#### Doubts

I checked the accessible names, not how particular screen readers pronounce them at different punctuation settings.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

If I use a screen reader and search in Settings, the navigation button for **Antigravity (Farhelm)** is announced as
`"Antigravity (Farhelm) (1 match)"` (on screen there are no parentheses around the count). Most screen readers pause
briefly for parentheses rather than speaking them aloud, and even with punctuation enabled or on a Braille display the
label is still easy to understand.

#### Decision

Leave the Settings section buttons' screen-reader labels as they are for now, with no TODO, and only reword them if that
part of Settings is edited later.

#### Why

The actual footprint is narrower than the brief suggests: `Grok (old)` is retired and not listed in Settings, and
built-in agent sections only have instant-save switches so `"Antigravity (Farhelm) (unsaved changes)"` cannot happen
(`Section::Agent` never appears in `settings/editing.rs`). Only search match counts on `Antigravity (Farhelm)`—and
user-named custom agents ending in `)`—hit adjacent parentheses.

The visible UI is unaffected, nothing is misleading or lost, and Host settings uses the same `(unsaved changes)`
convention (`hosts/settings.rs`). Spending a plan or PR on this alone isn't justified (principle 8), especially with
Wave 4 about to rework Settings navigation anyway.

#### What the user would still run into

Screen-reader users with punctuation spoken (or using Braille) still encounter `"Antigravity (Farhelm) (N matches)"`
during Settings search and similar labels on custom agents whose names end in `)`. Removing it takes updating three
format strings in `settings/frame.rs` (using commas for natural speech) and optionally aligning Host settings. It is
minor enough not to bother typical users.

#### Doubts

Because the change in `settings/frame.rs` plus one search test is tiny, someone who wants strict parity between visible
and spoken wording could reasonably choose C.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

The new agent wording reads well, and I'd want nothing more from it. But I do count on being able to update Farhelm on a
host without losing my running session. I'd be unhappy to learn that the checks for that had quietly stopped running.

#### Decision

Leave the wording work as it is. Separately, make a small fix now so that three existing checks of installing, updating
and uninstalling Farhelm run again, unless another review has already arranged it.

#### Why

- **The report says these checks count as passed but do nothing.** They look for Farhelm's test build in a folder that
  the newer Rust version no longer uses. The code does look in the old location and skips when it finds nothing.
- **They protect a core promise.** Two of them check that a running session survives installing and updating.
- **It keeps happening.** Later landings report the same skip. One executor got them to run by pointing to the program
  by hand.
- **I found no TODO or review queue entry for it.**

The other leftovers can stay:

- **Custom agents show their ID in parentheses.** Users choose those names themselves.
- **One Templates editor label has no test.** A mistake there would change only words.

#### What the user would still run into

A custom agent whose name ends in a parenthesis still reads awkwardly beside its ID. Nothing fundamental requires that,
but it's rare, because it needs an unusual name, and it's only cosmetic.

#### Doubts

This problem isn't caused by this plan, and the maintainer may have already handled it in the earlier review where it
was first reported.

Option: B Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

The new messages tell me clearly which agent a model belongs to and why my permissions changed. I'd want nothing more
from this change.

#### Decision

Nothing else needs to happen for this plan beyond Q5. The three install and uninstall checks that silently skip
themselves should still be fixed, under the question that already covers them.

#### Why

- **The wording work is complete.** The remaining points are cosmetic or concern labels the maintainer chose to keep.
- **The skipped checks have nothing to do with agent names.** They're already a question in this review batch, under the
  report that first raised them. Asking for the same fix twice could create duplicate work.
- **The fix still matters.** Two of those checks protect running sessions during installs and updates. A later plan did
  run all three by pointing them at the program by hand, but ordinary runs still skip them.

#### What the user would still run into

A custom agent whose name ends in a parenthesis still reads awkwardly beside its ID. Nothing fundamental requires that,
but it's cosmetic, and few people choose such names.

#### Doubts

This relies on the other question leading to a fix. If it doesn't, the skipped checks need a TODO of their own.

#### What changed

I moved from B to A. I chose B only because I found the skipped checks recorded nowhere. The chair confirms that they
have their own question in this batch, which removes that reason.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I search for an older model, switch agents and check what happened to permissions. I want to see which agent owns the
model, whether it came from an earlier launch, and why my permissions changed. In a saved template, I want to know which
choice I need to replace.

The revised messages give me that information.

#### Decision

Close this plan with no further work beyond Q5. Keep the existing permission and effort labels and the identifying
information shown for custom agents.

#### Why

The six changes preserve the distinctions users need. The unsupported-agent tests check both the wording and the refusal
to save incompatible choices. The search tests cover long model names and the past-launch indication in a narrow window.

The missing test for parentheses around an unsupported permission or effort concerns punctuation the maintainer
explicitly chose to retain. I wouldn't add a standalone test just to freeze it. The separate installation tests that
skipped themselves during landing are unrelated to these messages, and the later sandbox-template-places report records
a run that exercised all three.

#### What the user would still run into

A custom agent called “Reviewer (local)” can still appear as “Reviewer (local) (reviewer-id)”. That is awkward,
especially in a deletion question, but the ID helps distinguish registrations. Removing the awkwardness would require
changing how names and IDs are presented together in recent launches, search and deletion. It affects users who give
their own agents parenthesized names, and both identifiers remain legible. I would leave that alone.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I can distinguish the agent and model in search results, see why my permissions changed, and identify an unsupported
agent in a saved template. The revised messages give me the information I need.

I also expect updates to preserve running sessions, regardless of which wording changes ship alongside them.

#### Decision

Close the agent-name wording plan without further work beyond Q5. Handle the skipped installation and update checks
through their dedicated review question.

#### Why

The six wording changes preserve the distinctions users need. The tests cover unsupported agents and the refusal to save
incompatible choices, including names that already contain parentheses.

I would leave the generic permission and effort labels alone. The maintainer deliberately retained their parentheses. A
dedicated test for that punctuation offers little protection against a meaningful regression.

The installation checks are important. Their recurring silent skips warrant a fix that makes missing coverage apparent,
even though a later executor successfully ran them by explicitly identifying the built program. Their dedicated review
question is the appropriate place to make that decision.

#### What the user would still run into

A custom agent named “Reviewer (local)” might appear as “Reviewer (local) (reviewer-id)”. The ID helps distinguish
registrations. Changing how the two are separated across recent launches, search and deletion would remove the
awkwardness, but both remain understandable.

#### Doubts

None.

#### What changed

A and C correctly emphasize that a successful manual run does not repair the recurring test problem. The chair's
confirmation that this problem has its own question removes the reason to commission another follow-up here. I retain A.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

The six launcher and template-editor messages now read cleanly without nested parentheses. Beyond that wording fix, as
someone who counts on Farhelm to install, update, and uninstall on my hosts without breaking running sessions, I want
Farhelm's own install/update/uninstall tests to actually run instead of silently passing without checking anything.

#### Decision

Fix the three silently-skipping host install, update, and uninstall tests immediately in a small PR. Leave everything
else in the report alone (custom-agent `{name} ({id})` labels and the missing test on unchanged permission/effort marks
do not need follow-up).

#### Why

The landing notes' Leftovers flag a real, untracked regression since the Rust 1.100.1 upgrade (`#6051`):
`provisioning_and_update_over_ssh_preserve_an_operable_session`,
`local_provisioning_and_update_preserve_a_running_session`, and `uninstall_stop_ends_a_live_terminal_host` look for the
`farhelm` binary via `std::env::current_exe()` assuming the old `target/debug/deps` layout (`debug_farhelm()` in
`provisioning.rs`), fail to find it, and return early as green passes on every landing round. No entry in `TODO.md`,
`plans/queue/`, or `review_feedback_queue/` tracks this yet, so it will keep silently passing without testing real host
installs or uninstalls unless fixed now. Fixing the binary lookup (and avoiding silent green passes) is small and
protects host reliability (principles 1 and 5).

By contrast, custom agents' `{name} ({id})` labels and the missing test for the untouched `(not supported)` wording on
permissions/efforts are low-impact and not worth follow-up work.

#### What the user would still run into

Custom agents whose user-chosen names end in `)` still show adjacent parentheses beside their ID, and an accidental
future wording edit to the Templates editor's `(not supported)` permission/effort mark wouldn't be caught by a test.
Both are small.

#### Doubts

Because the skipped-tests regression is unrelated to `agent-name-parentheses` itself, someone strictly scoping Q6 to
this plan's wording change would choose A and file the test fix separately—but it is raised directly in the report's
landing leftovers and currently tracked nowhere else.

Option: B Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

The six launcher and template-editor messages now read cleanly without nested parentheses around agent names like
"Antigravity (Farhelm)" or "Grok (old)". Nothing left in this wording change gets in my way.

#### Decision

Nothing else needs to happen for `agent-name-parentheses` beyond Q5. Leave custom agents' `{name} ({id})` formatting and
the missing test for the unchanged `(not supported)` permission/effort wording alone.

#### Why

With the chair's confirmation that the three silently-skipping host install/uninstall tests from `#6051` already have a
dedicated question in `direct-agent-antigravity-questions` in this same review batch, there is no reason to duplicate
that follow-up here.

Everything belonging to `agent-name-parentheses` itself is complete: custom agents show `{name} ({id})` because users
choose those names themselves and the ID distinguishes registrations, and adding a standalone test solely for the
unchanged `(not supported)` punctuation on permissions or efforts—which this plan did not modify—isn't worth a
follow-up.

#### What the user would still run into

A custom agent whose user-chosen name ends in `)` still shows adjacent parentheses beside its ID, and a future
accidental wording edit to the Templates editor's `(not supported)` permission/effort mark wouldn't be caught by a test.
Both are small and easy to live with.

#### Doubts

None.

#### What changed

Changed from Option B to Option A. My sole reason for Option B in Round 1 was to ensure the three silently-skipping host
install/uninstall tests from `#6051` didn't go untracked; since the chair confirmed they already have a dedicated
question in `direct-agent-antigravity-questions` in this review batch, nothing in `agent-name-parentheses` itself needs
follow-up.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed on 2026-12-26 with no reason given.
