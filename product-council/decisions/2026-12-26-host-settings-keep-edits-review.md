# Follow-ups after making Host settings keep edits and tailoring host advice

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of host-settings-keep-edits
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Host settings now wait for a switch save to finish before closing, scroll refused switch saves into view, show an
unsaved dot on Connection, leave unedited SSH addresses alone on Save, and match host-identity and unavailable-session
wording to each kind of host (ordinary SSH host, sandbox or container, or this computer). Six follow-up questions came
out of reviewing these changes:

1. **Main Settings scrolling a refused switch save out of view:** In Host settings, flipping a switch on a tall page,
   moving to another page (clicking or tabbing into a control there), and pressing Close could scroll the refusal
   message off screen when the save failed, leaving the dialog open with no visible explanation. Host settings fixed
   that, but the main Settings dialog still has the same focus-and-scroll problem, so on a tall Settings page (such as
   Checkouts or Notifications) a refused switch save after moving to another page and pressing Close can still end up
   off screen. Should Farhelm leave main Settings as it is, or apply the same fix there so the refused switch and its
   explanation stay in view?
2. **Changed or missing host-identity refusals naming SSH destinations on non-SSH hosts:** In Hosts, advice for a host
   whose identity changed or is missing now matches each kind of host, so sandboxes and containers are no longer told to
   edit an SSH destination they do not have. However, refusals shown when you try to run a session action, run setup, or
   run Update on a sandbox, container, or this computer with a changed or missing host identity still advise fixing or
   changing an SSH destination (or removing the host entry, which deletes a sandbox or container and does not exist for
   this computer). Should Farhelm leave those refusals as they are, leave them for later review, or reword them by host
   kind to match Hosts?
3. **Unavailable-session card for a deleted sandbox or container leading with reconnect promises:** When a sandbox or
   container is deleted outside Farhelm, the card over its session no longer claims the session is running, but it still
   shows a spinner and leads with a heading saying the host is not responding and "Farhelm keeps trying to reconnect" —
   and the host's row in Hosts also shows it as unreachable and retrying — while the advice to delete the host stays
   tucked in smaller diagnostic text underneath. Today the card treats a deleted sandbox or container the same as a
   temporarily unreachable host because it receives the deletion explanation only as diagnostic text. Should Farhelm
   leave the card as it is, or report a confirmed deletion separately from a temporary outage so the session card and
   Hosts stop promising reconnects and lead with deleting the missing host?
4. **Remaining SSH host still advising "Remove the other host" after its duplicate is gone:** When two entries point to
   the same machine, Farhelm tells you to remove the other host or change its SSH destination, then choose Retry. Once
   you remove that other entry, non-SSH hosts and setup or Update refusals already advise only Retry. For an ordinary
   SSH host in Hosts — and anywhere else that shows that host's duplicate status, such as the session card or setup
   progress — the explanation still refers to the removed entry by a number and the advice still starts with "Remove the
   other host or change this host's SSH destination, then choose Retry", even though Retry alone is now enough. Should
   Farhelm leave that wording as it is, or update both the explanation and advice so an SSH host whose duplicate entry
   is gone says so and advises choosing Retry?
5. **Error wording if a host is removed at the exact instant its setup or Update fails as a duplicate:** There is a
   hypothetical split-second timing window in which a host is removed from your list at the exact instant its own setup
   or Update fails as a duplicate. In that case, the failure message would start by saying Farhelm could not read your
   list of hosts (before adding that the host was not found) rather than saying directly that the host is no longer
   listed. Either way, the run fails and the host is already gone. Should Farhelm leave this wording alone, or add extra
   handling for a host disappearing at that instant?
6. **Anything else needed after these changes:** Looking across all of these Host settings, Hosts, and
   unavailable-session changes, does anything else need a fix or follow-up beyond items 1 through 5? Two already-known
   issues sit directly on what just changed:
   - Switching sections inside Host settings (for example clicking Tunnels to check a port) silently discards an unsaved
     SSH address or alias you just typed, even though Connection now shows the same unsaved dot as sections that keep
     your drafts and closing the dialog asks first.
   - Choosing Adopt when a host's identity changes still runs in one click with no confirmation dialog, clearing the
     host's listed sessions and history, configured tunnels, permissions, saved credential choices, and removing the
     host from any container templates that name it — while the newly revised Adopt help does not mention the sessions,
     history, or container templates. Should Farhelm leave both issues for later review, or schedule follow-ups for them
     now?

## As the user

1. I flip a switch on a tall page in Settings (such as Checkouts or Notifications), switch to another page and click or
   tab into a control there, then press Close or Escape. Farhelm cannot save the switch, so Settings stays open and
   jumps back to the first page — but the refusal message below the switch is scrolled off the bottom of the window. It
   looks as if Close simply did not work, so I press Close again — which now closes the dialog because the failed save
   already finished — and walk away believing my change took effect.
2. My sandbox, container, or this computer comes back with a changed or missing host identity. When I try to start a
   session, run setup, or update it, Farhelm refuses and tells me to fix or change its SSH destination (or remove the
   host). None of those have an SSH destination to edit — removing a sandbox or container would delete it, and this
   computer cannot be removed — so the error sends me after an option that does not exist or would do the wrong thing,
   while Hosts shows different, accurate advice for the same problem.
3. I delete a sandbox in Tensorlake's console or remove a container with Podman, and later click back to one of its
   sessions in Farhelm (or look at its row in Hosts). A spinner turns and the card tells me the host is not responding
   and "Farhelm keeps trying to reconnect." Taking that at face value, I wait for a machine that will never come back —
   until I notice the smaller diagnostic text underneath saying the sandbox is gone and I should delete the host.
4. I accidentally add two SSH entries pointing to the same machine. Following Farhelm's advice one step at a time, I
   remove the other entry and look back at the remaining host before choosing Retry. It still says Duplicate, refers to
   the removed host by a number I do not recognize, and tells me to remove the other host. I wonder whether the removal
   failed or whether a third duplicate exists.
5. There is no realistic situation where a user hits this. While a host's setup or Update is running, Farhelm blocks
   removing that host and tells you it is busy. Even if a removal somehow slipped past in that split second, the host is
   already gone, the run stops, and the error text still ends by saying the host was not found.
6. I type a new SSH address or alias in Host settings and see the unsaved dot appear beside Connection, just like in
   Checkouts, Credentials, and Tunnels. I click Tunnels to check a port mapping, and when I return to Connection my
   typed address is gone and the dot has vanished — even though closing the dialog would have asked first. Separately, I
   reinstall a machine and Farhelm advises me to choose Adopt. I read the newly revised Adopt help and click Adopt; in
   one click, with no confirmation, Farhelm clears that host's listed sessions and history, configured tunnels,
   permissions, saved credential choices, and removes the host from any container templates that name it, without ever
   warning me about the sessions, history, or container templates.

## Decision

1. **Main Settings scrolling a refused switch save out of view — confident:** Plan a follow-up to apply the same fix to
   the main Settings dialog so a refused switch save on a tall page stays in view even when you press Close from a
   control on another page (verified on a tall page with focus starting inside another page), while keeping prompts that
   appear above their settings (such as the Tensorlake key question) scrolled into view from the top. Leaving main
   Settings as it is was turned down because the whole point of keeping the dialog open on a save failure is to show why
   it failed; hiding the error turns it into a silent failure.
   - _Limits:_ None.
2. **Changed or missing host-identity refusals naming SSH destinations on non-SSH hosts — confident:** Plan a follow-up
   (paired with item 4) to reword changed and missing host-identity refusals across session actions, setup, and Update
   so each gives advice matching the kind of host — ordinary SSH host, sandbox or container, or this computer — matching
   Hosts, distinguishing a changed identity (which can be adopted) from a missing one (which cannot), and updating
   Farhelm's written product rules so they cover these refusals too. Leaving these messages alone or leaving them for
   later review was turned down because the maintainer has already settled that messages giving impossible advice get
   corrected.
   - _Limits:_ When a host reports a different identity, Farhelm still cannot verify whether the replacement machine is
     one you meant to trust; you have to establish that yourself (necessary, because Farhelm cannot independently prove
     who rebuilt the machine).
3. **Unavailable-session card for a deleted sandbox or container leading with reconnect promises — confident:** Plan a
   follow-up so Farhelm recognizes when a provider has confirmed that a sandbox or container no longer exists, letting
   the session card and the host's row in Hosts drop the spinner and reconnect promise and lead directly with deleting
   the missing host (keeping delete confirmation so nothing is removed automatically). Keep the unreachable and retrying
   wording whenever deletion is not confirmed — for example while offline, if the provider was checked with the wrong
   account credentials, or while a new sandbox is still being created. Leaving the card as it is was turned down because
   promising reconnects for a permanently deleted machine invites users to wait for something that cannot happen, and
   reporting confirmed deletion separately is straightforward.
   - _Limits:_ Until the provider answers — or if the provider cannot be reached, or a check fails because the wrong
     account credentials were used or a new sandbox is still being created — the card and Hosts still show the host as
     unreachable and retrying (necessary, because Farhelm cannot confirm deletion without the provider's answer). Work
     stored only inside the deleted sandbox or container cannot be recovered by reconnecting (necessary, because the
     machine no longer exists).
4. **Remaining SSH host still advising "Remove the other host" after its duplicate is gone — confident:** Plan a
   follow-up (paired with item 2) so once a duplicate SSH host's other entry has been removed, Farhelm tells you the
   other entry is gone and directs you to choose Retry — replacing the stale "Remove the other host" wording and
   updating both the explanation and the advice wherever they appear (Hosts, the session card, and setup progress).
   Leaving the old wording was turned down because users run into it simply by following Farhelm's own instructions one
   step at a time. Automatically reconnecting when the other entry is removed was not required here so connection timing
   stays explicit.
   - _Limits:_ You still have to choose Retry after removing the other entry, because removing it does not automatically
     reconnect the remaining host (avoidable by retrying automatically on removal; small, because one clearly named
     action matches the original instruction and avoids unexpected reconnects). Choosing Retry can still surface an
     unrelated connection problem (necessary, because removing a duplicate does not guarantee reachability).
5. **Error wording if a host is removed at the exact instant its setup or Update fails as a duplicate — confident:**
   Leave this alone for good. While a setup or Update is running, Farhelm already blocks removing that host and tells
   you it is busy, so ordinary use cannot hit this timing window, and adding extra handling for it brings no benefit to
   users.
   - _Limits:_ If a host were somehow removed while its own setup or Update was running and hit that exact instant, the
     failure message would still open by saying Farhelm could not read your list of hosts before naming the host as not
     found (avoidable by handling a missing host separately there; small, because normal removal is blocked while setup
     or Update runs and the host is already gone either way).
6. **Anything else needed after these changes — confident:** Schedule follow-ups now for both issues:
   - Keep unsaved SSH address and alias edits when switching sections in Host settings, matching the unsaved dot and
     discard confirmation of the other sections.
   - Require confirmation before Adopt runs, clearly listing everything it clears — listed sessions and history,
     configured tunnels, permissions, saved credential choices, and removing the host from any container templates that
     name it, while noting that sessions running on the old machine itself are not terminated — and update the Adopt
     help and advice to match. Nothing else in these changes needs a follow-up. Leaving both issues for later review was
     turned down because the new unsaved dot makes silent discard on section switch actively misleading, and the newly
     revised Adopt help reads as complete while still omitting sessions and running destructive cleanup on a single
     unconfirmed click.
   - _Limits:_ Adopting a replacement host identity still clears Farhelm's record of the old installation's sessions and
     resets its tunnels, permissions, credentials, and container template assignments (necessary, because Farhelm cannot
     assume sessions or trust decisions from the old machine belong to the replacement).

## Why

1. Hiding a close-refusal message defeats the only reason to keep Settings open and violates the maintainer's ruling
   against silent failures (`2026-12-24-no-silent-failures.md`). `crates/gui/farhelm-gui/src/settings.rs`
   (`SettingsDialog::render`) still uses the older pattern that broke in Host settings: setting the scroll end during
   render and calling `focus::reveal_control` in `window.defer`. Existing tall-page tests in `settings/tests.rs` only
   passed because they started focus on a sidebar section button, which does not unmount across page switches. When
   focus starts inside the departing page, focus recovery scrolls the returned page back to the top before the deferred
   reveal runs, leaving the refusal below the fold. Re-applying the scroll anchor (`Top` or `Bottom`) inside
   `window.defer` before `reveal_control` (matching `crates/gui/farhelm-gui/src/hosts/settings.rs`, ideally via a shared
   helper while keeping top-anchor support for explanations above controls like the Tensorlake key question) is ~10
   lines plus a regression test. The follow-up should write the failing test first to verify reproduction in main
   Settings.
2. The maintainer already ruled that every message giving advice that cannot work gets corrected with the smallest
   change that makes it true (`2026-12-24-messages-tell-the-truth.md`), so leaving this in the review queue would only
   re-triage a settled rule. `crates/farhelm-helm/src/sessions.rs` (`refusal_text`) already receives `ProviderKind` but
   ignores it for changed and unverified identities, and `crates/farhelm-helm/src/provisioning/service.rs`
   (`attach_refusal`, `changed_identity_refusal`, `unverified_identity_remedy`) sits beside `shared_identity`, which
   already inspects `HostKind`. Fixing both places removes the awkward carve-out in `CONTRACT/hosts-connection.md`
   (`R-NEN0F`), retires `review_feedback_queue/helm-refusal-names-destination-of-environments.md`, and lets us add the
   missing `"open Hosts"` assertion in `crates/farhelm-helm/src/sessions_tests.rs`
   (`refusal_text_names_every_non_connected_state`) in two lines.
3. On 2026-12-24 (`TRIAGE_OUTCOMES_ARCHIVE.md`, `unavailable-card-claims-session-running.md`), the maintainer asked to
   lift the missing-sandbox advice out of the diagnostic subtext "if that is cheap." The plan judged it expensive only
   because the GUI currently receives free text, but the helm already distinguishes confirmed deletion
   (`EnvironmentStatus::Missing`/`NotFound` for Tensorlake and Podman) from transient transport failures before
   `manager.rs` collapses them into `UnreachableCause::TransportFailure`. `HostStateView::Unreachable` in
   `crates/farhelm-proto/src/ui_channel.rs` already carries a `cause: String` field (used today for
   `local-supervisor-not-running`), so adding a confirmed-missing cause needs no new connection state and avoids parsing
   English strings in `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` and Hosts rows. Keeping reconnect wording
   for unconfirmed states (wrong account, offline provider, or unsettled Tensorlake creation) avoids false deletion
   prompts.
4. In `crates/gui/farhelm-gui/src/hosts/identity/phase.rs` (`duplicate_remedy`), the app already checks whether the
   other host still exists in the host list. Non-SSH hosts and `shared_identity` in `provisioning/service.rs` already
   advise only Retry once the twin is gone; moving the `other.is_none()` check above `if kind.edits_destination()`
   simplifies the code, removes the carve-out in `R-JWFRY`, and covers both the raw-ID explanation line and the stale
   advice tracked in `review_feedback_queue/removed-duplicate-named-by-number.md`. It pairs naturally with Q2.
5. Reading `crates/farhelm-helm/src/provisioning/service.rs` confirms that an active setup or Update holds the host's
   provisioning lock through the entire run, including the post-connection duplicate check (`listed_twice`), and
   removing a host (from the app or by an agent) requires that same lock and refuses as busy (already tested). Planning
   an Update before a run starts propagates a missing-host error without adding `"Couldn't read your list of hosts:"`.
   Even if a removal ever reached `listed_twice`, the returned error still ends with `HostNotFound`, the run fails
   either way, and the host is already deleted. (The brief cited
   `product-council/decisions/2026-12-24-rare-harmless-glitches.md`, which is unreviewed and absent from the members'
   checkout; the decision stands on the code and principles alone.)
6. Both queued items (`review_feedback_queue/section-switch-drops-typed-destination.md` and
   `review_feedback_queue/adopt-drops-sessions-without-asking.md`) sit directly on behavior `host-settings-keep-edits`
   just changed:
   - Adding the unsaved dot to `Connection` makes silent loss on section switch actively misleading. In
     `crates/gui/farhelm-gui/src/hosts/settings.rs`, `dismissed` already restricts Escape-closes-field to
     `Page::Connection` (removing the rationale behind `R-48RSY`'s discard exception) and `turn_to` already preserves a
     hidden draft after a refused save, so cancelling only untouched fields in `HostSettingsDialog::show` is ~20 lines.
   - Checking `adopt_identity` in `crates/farhelm-helm/src/store.rs` confirms one click clears `session_cache`,
     launch/folder/create history, `credentials_json`, `tunnels_json`, permissions, and parks container templates —
     user-configured work that warrants confirmation (`2026-12-24-questions-show-what-you-agree-to.md`), matching host
     removal and saved-credential deletion. Widening the existing TODO entry on Adopt warnings (and revising Adopt help
     alongside Q2) avoids rewriting the same wording twice. The other report points (holding close during slow Tailscale
     saves, one generic notice when a woken host needs attention, giving no advice when this computer collides with a
     sandbox/container, and the four extra rule updates) are sound choices and need no separate work.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option B from round 1. Members A and B noted that
  nobody has reproduced the bug in main Settings yet, so the follow-up should start with a failing regression test that
  places focus inside the departing page; they also noted preserving Settings's top-aligned scroll behavior for prompts
  above controls. The best argument against fixing it now is that the failure is rare and untested in main Settings,
  outweighed by the ~10-line proven fix.
- **Q2:** All three members agreed unanimously and confidently on Option C from round 1. Members A and B noted it is
  unclear how often a sandbox or container reports no identity, lowering urgency, though all three agreed the text-only
  fix is small and follows the maintainer's settled ruling.
- **Q3:** All three members agreed unanimously and confidently on Option B from round 1. Members A and B emphasized
  guarding against false deletion wording when a Tensorlake sandbox's creation is unsettled or a lookup uses the wrong
  account, and A and C noted updating the host's row in Hosts alongside the session card.
- **Q4:** All three members agreed unanimously and confidently on Option B from round 1. Member B specifically noted
  updating the explanation line (which names the removed host by numeric ID, tracked in
  `removed-duplicate-named-by-number.md`) alongside the advice line; Member A noted auto-retrying on removal as an
  optional idea if simple, without holding up the wording fix.
- **Q5:** All three members agreed unanimously and confidently on Option A from round 1. Members A and B verified from
  the code that the provisioning lock blocks concurrent host removal during an active setup or Update, while Member C
  independently reached Option A on the grounds that even as a microsecond race it is harmless and not worth a delicate
  concurrency test.
- **Q6:** In round 1, Members A and C chose Option A (nothing else needed beyond Q1–Q5, rolling the missing
  duplicate-refusal test assertion into Q2) after auditing only the plan's commits and report, while Member B chose
  Option B and surfaced the two existing `review_feedback_queue/` items (`section-switch-drops-typed-destination.md` and
  `adopt-drops-sessions-without-asking.md`). In round 2, both A and C verified both items in the code and moved to
  Option B, making it unanimous and confident (with A noting that Adopt can widen the existing TODO entry on Adopt
  warnings). The best argument against scheduling them now is that both predate this plan and are already queued for
  ordinary triage, which did not outweigh the fact that this plan's new unsaved dot and revised Adopt help directly
  sharpened both traps on the exact surfaces being revisited.

## Members' answers

### Q1: A, first answer

#### As the user

I flip a switch in Settings, move to another page, and press Close straight away. Farhelm can't save the switch.
Settings stays open and jumps to that switch's page, but the error is off screen. It looks as if Close didn't work, so I
press it again and leave, believing the switch took effect. This would be rare, but I'd want to see the reason.

#### Decision

Fix it. When a refused change keeps Settings open, the reason is always on screen, as in Host settings. Test it on a
page taller than the window.

#### Why

The only purpose of keeping the dialog open is to show the refusal, so hiding it defeats that and becomes a silent
failure.

Reading the code supports the claim. Settings scrolls to the page's end, then reveals the control one frame later. Host
settings needed one more step, because moving the focus can scroll the page in between. The existing Settings tests
start with focus in the sidebar, so they miss this case.

The case is rare, but the fix is a few lines following a proven pattern. Both dialogs should share one helper. Settings
must keep its variant that starts from the top of the page, used for the Tensorlake key question.

#### What the user would still run into

None.

#### Doubts

Nobody has reproduced it in Settings. The new test should fail before the fix. If it can't be made to fail, drop the
work.

Option: B Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

I change a setting, look at another page, then press Escape to get back to my session. Settings jumps back to the
previous page and stays open. I can't see anything wrong. I'd probably press Escape again and go back to work believing
my change had stuck.

I want to see which change failed and why, without having to scroll around looking for it.

#### Decision

Plan a follow-up to keep the refused setting and its explanation in view when closing Settings, just as in Host
settings.

#### Why

Closing immediately after flipping a switch is ordinary use. A save failure is precisely when the distinction between a
dialog staying open and a dialog explaining why it stayed open matters.

The main Settings dialog already has several tall-page tests, including one for a switch in the middle of Notifications.
They change pages through the sidebar before closing. The Host settings regression test also puts focus inside the page
that's about to disappear. That's the case that exposed the competing scroll.

Extend the existing tests with that case and apply the same correction where needed. Preserve the distinction between
explanations above and below their controls. The main dialog supports both.

#### What the user would still run into

None.

#### Doubts

The report establishes the failure in Host settings. The main dialog has the same vulnerable sequence, but I couldn't
establish from source alone that focus recovery produces the same result there. That's a reason to start with the
regression test.

Option: B\
Confidence: confident\
Limits: none

### Q1: C, first answer

#### As the user

I open Settings in a compact laptop window, toggle a switch on a tall page like Checkouts or Notifications, switch to
another page, click or tab into a control there, and press Close or Escape. The save fails, so Settings stays open and
jumps back to the first page — but the refusal message below the switch is scrolled off the bottom of the screen. I am
left staring at a dialog that refused to close with no visible explanation of why.

#### Decision

Plan a follow-up to apply the same scroll-and-reveal fix to the main Settings dialog, with a regression test covering a
tall page when focus leaves a control on another page.

#### Why

Hiding the reason a close was refused looks like a broken or stuck Close button, violating "don't fail silently" and the
maintainer's ruling to report every refused action where the user can see it (`2026-12-24-no-silent-failures.md`).

Checking `crates/gui/farhelm-gui/src/settings.rs` confirms it uses the exact pattern that broke in Host settings: it
sets the scroll end during render, then calls `focus::reveal_control` in `window.defer`. Existing Settings tests in
`settings/tests.rs` only passed because they left focus on a sidebar section button, which never unmounts across page
switches. When focus was on a control inside the page being left, focus recovery scrolls the returned page back to the
top before the deferred reveal runs, so revealing the control stops at its bottom edge and leaves its error line below
the fold. Re-applying the scroll anchor (`Top` or `Bottom`) inside `window.defer` before `reveal_control` and refreshing
the window is a tiny fix (~10 lines plus a test) that fixes the pattern everywhere.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

My sandbox comes back with a different Farhelm ID, perhaps because its data was wiped. I try something on its session
and am told to "adopt the new identity or fix the destination". I never entered a destination and can't find one to fix.
Hosts gives me different, correct advice for the same problem. I'd want the same advice in both places.

#### Decision

Reword these refusals so each names only what that kind of host offers, matching Hosts. That covers session actions,
setup and Update, and this computer as well as sandboxes and containers.

#### Why

The maintainer has already agreed that every message giving advice that can't work should be corrected, with the
smallest change that makes it true. Another round of triage would ask a settled question again.

The claim checks out. The session refusal already receives the host's provider but ignores it for these two states. The
setup and Update refusals have fixed SSH wording. This changes words, not behavior.

The follow-up should:

- remove the review queue item;
- drop the exception that the written rule currently makes for these messages;
- add the missing test for the session refusal about two entries for one machine, which sits in the same function.

It fits in one change with Q4.

#### What the user would still run into

None.

#### Doubts

The state is uncommon, and nobody has shown that a sandbox can reach the "no ID reported" case. That lowers the urgency,
but the wording is cheap enough to fix anyway.

Option: C Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I try to update a sandbox and Farhelm tells me to fix its destination. I open Host settings and there's nowhere to do
that. Now I have to decide whether I've missed something or whether accepting the new identity is my only way forward.

I'd be particularly reluctant to experiment when Farhelm is telling me it can't establish which machine it's talking to.

#### Decision

Plan the follow-up for session actions, setup and Update. Give advice appropriate to the host and distinguish a changed
identity from one the host didn't report.

#### Why

A changed identity calls for a judgment about whether I recognize the replacement. A missing identity gives me nothing
to adopt. The distinction matters more than how often either happens.

The helm still suggests fixing a destination for the former and retargeting or removing an entry for the latter. On a
sandbox or container, removal can destroy the machine. Even the local computer has neither an editable destination nor
Remove.

The desktop already knows how to explain these choices. Where a refusal lacks enough information to give precise
instructions, identifying the problem and directing me to the relevant host in Hosts is sufficient. The duplicate
refusal already does that.

The existing queue entry covers this work. I'd schedule it through that entry and avoid maintaining two requests for the
same correction.

#### What the user would still run into

Farhelm cannot tell me whether an unexpected replacement is the machine I intended to trust. I have to establish that
myself.

#### Doubts

I couldn't establish how commonly a managed environment reports no identity. The incorrect advice is clear, and the same
correction covers both states.

Option: C\
Confidence: confident\
Limits: necessary

### Q2: C, first answer

#### As the user

A sandbox or container I use in Farhelm comes back with a changed or missing host identity. When I try to start a
session, run setup, or update it, Farhelm refuses and tells me to fix or retarget its SSH destination. Sandboxes and
containers don't have an SSH destination I can edit, so the error sends me hunting for a setting that does not exist.

#### Decision

Plan a follow-up so every refusal about a changed or missing host identity — during session actions, setup, and updates
— gives advice that fits the kind of host (ordinary SSH host, sandbox or container, or this computer), matching the
desktop app.

#### Why

Wrong advice during an error turns a recoverable problem into a dead end, and the maintainer already ruled that every
message giving impossible advice gets corrected (`2026-12-24-messages-tell-the-truth.md`). Leaving this in the review
queue (B) would only re-triage a policy already settled.

`crates/farhelm-helm/src/sessions.rs` (`refusal_text`) already receives the host's `ProviderKind`, and
`crates/farhelm-helm/src/provisioning/service.rs` (`attach_refusal`, `changed_identity_refusal`,
`unverified_identity_remedy`) already looks up `HostKind` right beside it for `shared_identity`.
`host-settings-keep-edits` fixed duplicate-host refusals in both places but stopped short of changed and unverified
identities, forcing an awkward carve-out in `R-NEN0F` that excludes helm refusals even when Hosts displays them. Fixing
all three states by host kind is small, removes that carve-out, and can share a single follow-up with Q4.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I deleted a sandbox in Tensorlake's console, or removed a container with Podman, and later open its session. A spinner
turns and the card says the host isn't responding and Farhelm keeps trying to reconnect. So I wait. The small print says
the sandbox no longer exists and I should delete the host. I'd be annoyed that Farhelm knew and led with something else.

#### Decision

When the provider has confirmed that the machine is gone, the card says so first and tells me to delete it. It shows no
spinner and doesn't promise to reconnect. The host's row in Hosts says the same instead of "Unreachable, retrying".

#### Why

This is an ordinary thing to do, and the current message invites waiting for something that can't happen.

The brief overstates the cost. The helm already distinguishes "gone" from other failures. The unreachable state it sends
to the app already carries a cause label, and one such label already gives this computer its own advice. A second label
would do, with no new state. The maintainer asked for this "if that is cheap", and it looks cheap.

One care point: Tensorlake not finding a sandbox whose creation is still unsettled doesn't prove it is gone. Only a
confirmed loss should get the new wording.

#### What the user would still run into

- Until the provider answers, or if it can't be reached, the card still says Farhelm is trying to reconnect. This is
  necessary, because Farhelm doesn't know yet.
- Work that existed only in the sandbox is lost. This is necessary, because the machine no longer exists.

#### Doubts

I read the code but didn't trace every place that shows an unreachable host.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

I come back to a session after its sandbox was deleted through Tensorlake. Farhelm shows a spinner and says it keeps
trying to reconnect. I'd leave it working and check again later. I might spend quite a while waiting before reading the
smaller text that says the sandbox is gone.

I want to know immediately whether I can get back to work by waiting.

#### Decision

Plan a follow-up that leads with the confirmed loss of the sandbox and explains how to remove its entry in Hosts. Give a
container deleted outside Farhelm the same treatment.

#### Why

Farhelm really does keep checking. The misleading part is making those checks sound like a path back into this session.

The helm already distinguishes a missing environment from an unsuccessful check. It also distinguishes a confirmed
termination from a lookup that might have used the wrong account or preceded completion of a create. The desktop loses
that distinction.

The existing unreachable message carries a cause as well as diagnostic text. A specific cause for a confirmed missing
environment looks like a reasonable way to carry the distinction without introducing a whole new connection state. The
app shouldn't have to recognize particular English sentences.

Keep the confirmation for deletion and make clear what cleanup removes. Nothing should be deleted automatically.

#### What the user would still run into

When the provider cannot establish that the environment is gone, Farhelm must leave the outcome open. A failed lookup
with the wrong account can't establish deletion. Once the environment really is gone, reconnecting cannot recover its
processes.

#### Doubts

None.

Option: B\
Confidence: confident\
Limits: necessary

### Q3: C, first answer

#### As the user

I delete a sandbox in Tensorlake's dashboard (or delete a container with Podman, or a sandbox expires externally), then
click back to one of its sessions in Farhelm. I see a spinning indicator, a heading saying the host is unreachable, and
the main message telling me the host isn't responding, that the session was running when last seen, and that "Farhelm
keeps trying to reconnect." Only in smaller, quieter diagnostic text underneath does it say the sandbox is gone and to
delete the host. If I skim the card, I wait for a machine that will never come back.

#### Decision

Plan a follow-up so the helm tells the app directly when a sandbox or container no longer exists, letting the session
card (and Hosts) stop promising reconnects and lead with deleting the missing host.

#### Why

Telling the user "Farhelm keeps trying to reconnect" for a permanently deleted sandbox is misleading in the exact place
they look first. The maintainer's triage decision explicitly asked to lift this advice if cheap, and the helm already
knows the answer cleanly: both Tensorlake (`EnvironmentStatus::Missing`/`NotFound`) and Podman
(`EnvironmentStatus::Missing`) produce structured missing states that `manager.rs` collapses into
`UnreachableCause::TransportFailure`.

Passing a structured "environment gone" cause on `HostStateView::Unreachable` (using the existing `cause: String` field
that already distinguishes `local-supervisor-not-running`) — or a dedicated state — between the co-shipped embedded helm
and desktop app is small and fixes the root cause where the information lives (Principle 13), covering both sandboxes
and containers.

#### What the user would still run into

If the provider itself cannot be reached (for example, while offline), Farhelm cannot confirm the sandbox was deleted
and still reports it unreachable while retrying. That is fundamental: nobody can know the environment is gone until the
provider answers.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I added the same machine twice. Farhelm tells me to remove the other host, then choose Retry. I remove it and look back,
and the remaining entry still says "Remove the other host". I wonder whether the removal failed, or whether Farhelm
means a third host. This happens to anyone who follows the advice one step at a time.

#### Decision

Once the other entry is gone, the remaining host says only to choose Retry.

#### Why

The user meets this by doing exactly what Farhelm asked, so it isn't an exotic case. The message is false at that point,
and the maintainer has agreed that such messages get corrected.

The app already knows the other entry is gone and already has the right sentence for other kinds of host. SSH hosts
simply take a different branch. The change is a few lines plus a test and a small rule update, and it fits with Q2.

#### What the user would still run into

I still have to press Retry, because removing the other entry doesn't reconnect this one. Nothing fundamental requires
that. Removing it would mean that Farhelm retries the remaining entry when its duplicate is removed. A typical user
would hardly mind one named action, so I wouldn't hold up the wording for it. It would be a reasonable addition if
whoever does this finds it simple.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

Farhelm tells me I have two entries for one machine. I remove the other entry as instructed. The remaining one still
says Duplicate, now names a host by a number I don't recognize, and tells me to remove the other host.

I'd wonder whether the removal worked or whether there's a third entry somewhere. I want Farhelm to acknowledge what I
just did and tell me what's left.

#### Decision

Plan the follow-up. Once the other entry is gone, say so and direct me to Retry in this host's menu. Update the
explanation as well as the instruction.

#### Why

This happens by following Farhelm's own instructions in order. It's an especially poor place to leave advice that
assumes I haven't followed them.

The duplicate state deliberately waits for another attempt. The app already looks up the other entry across the host
list, and the helm already gives the right advice when that entry is gone. The SSH-specific branch and the evidence line
are the remaining exceptions.

Use the same wording wherever those lines appear, including the session card and setup progress. The queue entry
`removed-duplicate-named-by-number.md` describes both halves of the problem.

#### What the user would still run into

I still have to choose Retry. Farhelm could automatically try again when the other entry disappears, but that would
change when it initiates connections. One clearly explained press is reasonable, especially since the original
instruction already told me to do it.

Retry can also uncover a different connection problem. Removing the duplicate doesn't guarantee a successful connection.

#### Doubts

None.

Option: B\
Confidence: confident\
Limits: small

### Q4: C, first answer

#### As the user

I accidentally add a second SSH host pointing to the same machine. Farhelm flags one as a duplicate and tells me to
remove the other host or change its SSH destination, then choose Retry. I follow that advice and remove the other host.
Looking back at the remaining host before pressing Retry, it still tells me "Remove the other host or change this host's
SSH destination, then choose Retry," making me wonder whether my removal failed or another duplicate exists.

#### Decision

Plan a follow-up (combined with Q2) so an SSH host whose duplicate twin has already been removed advises choosing Retry
instead of removing a host that is already gone.

#### Why

This is directly on the normal path a user takes right after following Farhelm's own instructions. Non-SSH hosts in
Hosts and setup/Update refusals for every host kind (`shared_identity` in `provisioning/service.rs`) already advise only
Retry once the other entry is gone; SSH hosts in `hosts/identity/phase.rs` (`duplicate_remedy`) were only left out
because the plan kept their old branch untouched.

Moving the `let Some(other) = other else { ... }` check above `if kind.edits_destination()` actually simplifies the code
by removing a special case, eliminates the awkward carve-out in `R-JWFRY`, and bundles effortlessly with Q2.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

I can't come up with a realistic situation. I would have to remove a host while its own setup is running, at the instant
that setup is refused as a duplicate. Even then, I've just removed the host and wouldn't care how its setup failed.

#### Decision

Leave it as it is.

#### Why

It appears that a user can't reach this at all. A setup or Update reserves the host until it ends, and removing a host
during that time is refused as busy. That covers removal from the app and by an agent.

The message also isn't entirely misleading. After "Couldn't read your list of hosts" it adds that the host does not
exist. The same wait already has a correct "no longer in your list of hosts" message for a host it finds missing
earlier.

A follow-up would add a case and a test for something that shouldn't occur. If someone edits this code for another
reason, they can tidy the wording then.

#### What the user would still run into

None.

#### Doubts

I established this by reading the code, not by trying it. If some removal does get past the reservation, the result is
still only an odd reason on a failed setup of a host that is gone. The brief cites an earlier decision on rare harmless
glitches, but that file is missing from my copy, so I didn't rely on it.

Option: A Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

I can imagine starting an Update, changing my mind and trying to remove the host. I'd expect Farhelm either to remove it
or to tell me the Update is still in progress. I wouldn't expect an error about reading my entire host list.

I couldn't establish an ordinary sequence that produces the reported message.

#### Decision

Leave this alone. I wouldn't schedule a correction for the proposed race.

#### Why

The premise appears to be wrong for an active setup or Update. Farhelm holds that host's provisioning lock through the
run, including the final connection check. Removing the host needs the same lock and immediately reports that the host
is busy. There's an existing test specifically covering removal during a run.

The duplicate lookup can indeed return a missing-host error, and the two run-time callers give that error an inaccurate
introduction. But the code that makes the lookup possible also keeps ordinary removal from taking the host away during
it.

Planning an Update is different. It can encounter a stale entry before the run starts, but that path propagates the
lookup error without adding the misleading introduction in question.

The cited council record about rare glitches also says the maintainer hadn't reviewed it. I wouldn't rely on it as a
ruling.

#### What the user would still run into

None from the reported race that I could establish. An attempt to remove a busy host can still be refused with the
actual reason.

#### Doubts

A supported removal route that bypasses the running operation's lock would change my answer and would warrant examining
the operation itself.

Option: A\
Confidence: confident\
Limits: none

### Q5: C, first answer

#### As the user

I can barely construct a realistic situation for this. I would have to run setup or Update on a host that turns out to
be a duplicate of another entry, and delete that exact host in the split-second after the connection flags it as a
duplicate and before setup checks the host list. The host disappears as I asked, the run stops, and even the error text
ends with "not found." I already deleted the host and wouldn't be stuck or lose anything.

#### Decision

Leave this as it is for good.

#### Why

Under Principle 8, a microsecond race that requires two unlikely events at once and causes no real harm is not worth
extra code or a delicate concurrency test. In `crates/farhelm-helm/src/provisioning/service.rs`, `listed_twice` runs
right inside a 20 ms poll loop after a duplicate refusal and fails with `HostStoreError::HostNotFound`, which line 4722
wraps with `"Couldn't read your list of hosts: {error:#}"`. The host is already deleted and the run fails either way.

#### What the user would still run into

In the narrow race where a host is removed at the exact instant its setup or Update is refused as a duplicate, the
failure message blames reading the host list instead of saying the host is no longer listed. Removing this is avoidable
(distinguishing `HostNotFound` from a store read failure in `listed_twice` and testing that race), but a typical user
will not plausibly run into it or be bothered by it.

#### Doubts

The brief cites `product-council/decisions/2026-12-24-rare-harmless-glitches.md`, which does not exist in this checkout,
so I could not verify that specific precedent; this decision rests on Principle 8 and the code.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I went through what I'd notice after these changes:

- Closing Host settings can take a few seconds while a Tailscale change is saved.
- A woken host that needs me sends me to Hosts.
- An uninstall stopped by a launch tells me so.
- A host connecting for the first time is no longer called replaced.

Each of these is what I'd expect, and I found nothing else that would trip me up.

#### Decision

Nothing beyond Q1 to Q5.

#### Why

I read the report and most of the app changes. The remaining points in the report are sound choices:

- **Waiting to close.** This is better than closing over a change that is then refused. Doing anything else cancels the
  close.
- **One sentence for every woken host that needs attention.** It is true in each case, and Hosts has the specific
  advice.
- **No advice when this computer and a sandbox appear to be the same machine.** Neither can safely be given up, and I
  can't picture how a user would get there.

The report also names one sentence without a test: the session refusal about two entries for one machine. It isn't worth
its own follow-up, but Q2 changes the same function and should add the test.

#### What the user would still run into

None.

#### Doubts

I didn't read every test or run anything. If Q2 isn't approved, the missing test can stay missing, since the sentence is
correct today.

Option: A Confidence: confident Limits: none

### Q6: A, final answer

#### As the user

I type a new address for a host and see the unsaved dot appear. I click Tunnels to check a port, and when I come back
the old address is there and the dot is gone. Checkouts, Credentials and Tunnels all keep what I typed, and closing the
dialog would have asked me. I might even think the address was saved, and wonder why the host still won't connect.

Separately, I reinstall a machine and Farhelm advises me to choose Adopt. One click removes that host's sessions from my
list and clears the tunnels I set up. Nothing asked me, and nothing mentioned the sessions.

#### Decision

Do both. A typed address or alias survives switching sections, and closing the dialog still asks about it. Adopt first
asks, naming what will go: the listed sessions, and any tunnels, credential choices and permissions that will be reset.

#### Why

**Typed address.** This plan set out to make Host settings keep edits, and its new dot now marks text that the next
click discards. The written reason for discarding it is that Escape on another section shouldn't close a field nobody
can see. The code already prevents that separately, and it already keeps the text after a refused save. The fix is
small. It changes a written rule, whose stated reason no longer applies.

**Adopt.** This is older than the plan and more serious. Removing a host asks by default, and deleting a saved
credential now asks too. The maintainer's TODO list already has work on the Adopt warning and points to this finding, so
widen that entry rather than start a separate plan. Rewording the warning without the sessions would leave it
incomplete.

The missing test for the duplicate refusal still belongs with Q2.

#### What the user would still run into

After adopting, the old installation's sessions leave the list and its settings must be set again. This is necessary,
because Farhelm can't know that they belong to the new installation.

#### Doubts

Ordinary triage would probably reach Adopt eventually, since it is in the highest-priority group. But the queue holds
over 1,300 findings, and related work is already planned.

#### What changed

I missed both items in my first answer. I said I'd found nothing else that would trip me up, but I had only checked
whether each fix worked, not what happens when you leave the page and come back.

The best argument for A is that both problems existed before this plan and are already queued. That didn't persuade me.
The new dot makes the first one more misleading, and in Q2 I chose to schedule a queued item for similar reasons. For
Adopt the argument is stronger, which is why I'd add it to the existing TODO entry.

Option: B Confidence: confident Limits: necessary

### Q6: B, first answer

#### As the user

I type a new SSH address, see the unsaved dot, and switch to Tunnels to check which services I configured. When I come
back, my address is gone. Closing the dialog would have asked me first. Switching sections didn't.

Separately, if an address starts reaching a different machine, I can choose Adopt without realizing that the old list of
sessions will disappear and I'll lose settings I configured.

#### Decision

Keep edited destinations and aliases when switching sections, with the usual unsaved indication and discard question.
Before adopting a different identity, explain what will disappear and ask for confirmation.

#### Why

Both issues are already in the review queue, in `section-switch-drops-typed-destination.md` and
`adopt-drops-sessions-without-asking.md`. I'd take them up as follow-ups.

The new dot makes Connection look like the other sections that preserve edits. The written exception allowing navigation
to cancel the field deserves changing. Escape already distinguishes a visible field from one on another page, and the
refusal path demonstrates that a hidden draft can survive.

The revised Adopt help correctly distinguishes host kinds but still omits the disappearance of listed sessions and
history. Adoption also clears configured tunnels and credential choices on SSH hosts. The old machine's sessions
themselves aren't terminated. That distinction belongs in the warning.

I'd cover the session duplicate refusal's wording alongside Q2. The other report items don't warrant separate work.

#### What the user would still run into

Adopting a different installation necessarily ends reliance on the old installation's session list and trust decisions.
Farhelm can't establish that those sessions or permissions belong to the replacement.

#### Doubts

None.

Option: B\
Confidence: confident\
Limits: necessary

### Q6: B, final answer

#### As the user

I type a new SSH address, see the unsaved dot, and switch to Tunnels to check something. When I return, my typing is
gone. Every other section with that dot keeps my edits.

On another occasion, a host reports a different identity. I read what Adopt resets and decide I can live with that. I
don't expect my list of sessions on that host to disappear too.

#### Decision

Schedule both existing queue items now. Preserve edited destinations and aliases across section changes, and ask before
adopting a new identity, explaining everything the user stands to lose.

#### Why

Both changes complete work this plan undertook.

The unsaved dot gives Connection the same appearance as sections that preserve drafts. The stated reason for discarding
its draft is already addressed by the distinction between Escape on the visible field and Escape on another page. The
refusal path already preserves a hidden draft.

The revised Adopt help gives an apparently complete account of what resets. It leaves out listed sessions and history.
Configured tunnels are user-created work, and accepting a replacement identity is consequential enough to justify one
explicit confirmation.

Both findings are already documented and directly concern behavior this review examined. Scheduling them avoids another
round of deciding whether these particular losses matter.

#### What the user would still run into

Adoption still resets trust decisions and removes the previous installation's sessions from the active list. Farhelm
cannot assume they belong to the replacement. The confirmation should distinguish this from terminating sessions on the
old machine.

#### Doubts

None.

#### What changed

I agree that the remaining report items need no separate follow-up, including the missing test assertion. The strongest
argument for ordinary triage is that both behaviors predate this plan. But the new dot and revised Adopt explanation
reinforce expectations that the underlying behavior still violates. That makes both findings directly relevant here.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

Across the twelve fixes in `host-settings-keep-edits` — permission help, the unsaved dot on Connection, untouched
destination saves, unread host counts, duplicate and sandbox identity advice, first-contact wording, Credentials
Discard, holding close for switches, uninstall during a launch, waking a host, and unavailable session cards — the app
now tells the truth and keeps edits intact. Beyond Q1–Q5, I do not see another user-facing gap left behind by these
commits.

#### Decision

Nothing else needs to happen beyond what is decided in Q1–Q5.

#### Why

Reviewing all eight commits and the report shows the plan landed cleanly, including the later integration with
`host-setup-questions-hold` (which keeps the Uninstall confirmation open during a launch rather than dismissing and
reopening a refusal dialog) and the four extra written-rule updates (`R-HBM0E`, `R-6J06Y`, `R-JWFRY`, `R-PJQMQ`), each
of which aligns the rules with the approved fixes.

The one remaining leftover noted in the Landing section — `refusal_text_names_every_non_connected_state` in
`crates/farhelm-helm/src/sessions_tests.rs` checking `"duplicate"` and `"host 7"` without asserting `"open Hosts"` —
guards no bug on its own and does not warrant a separate follow-up. If Q2's follow-up touches `refusal_text` and
`sessions_tests.rs`, tightening that assertion takes two lines there.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q6: C, final answer

#### As the user

Two real traps remain right on the surfaces `host-settings-keep-edits` just changed. First, I edit an SSH address in
Host settings, see the new unsaved dot beside Connection — identical to Checkouts, Credentials, and Tunnels — and click
Tunnels to check my mappings before saving. When I come back, my typed address is silently gone, even though closing the
dialog would have asked first.

Second, when a host answers with a different ID, I open its menu and click Adopt. It runs immediately with no
confirmation and wipes the host's listed sessions, history, container template links, and my configured outbound tunnels
and credential choices — while the newly updated help and advice never mention the sessions or templates, making the
list read as complete.

#### Decision

Schedule follow-ups for both existing review-queue items now: preserve unsaved Destination and Alias edits when
switching sections in Host settings, and require a confirmation dialog before Adopt that states everything it clears
(listed sessions and history, permissions, credentials, tunnels, and container template links, noting that sessions on
the old machine are not terminated) and update the Adopt help and advice to match.

#### Why

Member B is right to surface both findings from `review_feedback_queue/` rather than leaving them for later triage. Both
are directly entangled with what `host-settings-keep-edits` just shipped:

- **`section-switch-drops-typed-destination.md`:** Adding the unsaved dot to `Connection` makes silent loss on section
  switch actively misleading. In `hosts/settings.rs`, `dismissed` already restricts Escape-closes-field to
  `Page::Connection` and `turn_to` already keeps an open field across page switches on refusal; cancelling only
  untouched fields in `HostSettingsDialog::show` (and updating `R-48RSY`) is roughly 20 lines.
- **`adopt-drops-sessions-without-asking.md`:** Checking `adopt_identity` in `crates/farhelm-helm/src/store.rs` confirms
  one click clears `session_cache`, launch/folder/create history, `credentials_json`, `tunnels_json`, permissions, and
  parks container templates — user-configured state that cannot be recreated in a moment (Principles 1, 6, 9, and
  `2026-12-24-questions-show-what-you-agree-to.md`). Revising the Adopt help again alongside Q2's identity-advice
  follow-up avoids touching the same wording twice.

The remaining report leftover — asserting `"open Hosts"` in `sessions_tests.rs` for duplicate refusals — needs no
separate plan and can ride along in Q2.

#### What the user would still run into

Adopting a new host identity still clears Farhelm's record of the old installation's sessions, history, and
trust/credential/tunnel settings, because Farhelm cannot assume those belong to the replacement machine. That is
fundamental.

#### Doubts

None.

#### What changed

Changed from Option A to Option B (`Limits: necessary`). In round 1 I only audited the plan's commits and report and
missed these two open queue items. Verifying both in `hosts/settings.rs`, `hosts/menu.rs`, and `store.rs` showed that
`host-settings-keep-edits` directly sharpened the first (by adding the Connection unsaved dot) and left an unconfirmed
one-click loss of tunnels, listed sessions, and container template bindings behind newly rewritten Adopt help in the
second. Waiting for ordinary triage would leave a real data-loss trap and an easy ~20-line inconsistency on the exact
code we are already revisiting.

Option: B Confidence: confident Limits: necessary
