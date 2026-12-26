# Follow-ups after making launch templates apply what they show

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of templates-apply-what-they-show
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes fixed a set of places where applying or managing launch templates did something different from what the
screen showed: templates targeting a home folder replacing a previously selected repository, warning with a red banner
when stacked templates switch agents and return in a riskier permission mode, restarting checkout numbering for a new
template base name, keeping exact Tab-completed names, resuming half-finished template renames, surfacing errors when
undoing a template deletion, accurate shortcut help, ignoring a held Enter key, keeping the quick switcher's **Quick
launch** row faithful to the name shown, and clearer wording for global post-clone setup commands. Six follow-up
questions came out of reviewing what landed:

1. **Red permission-escalation banner when a template resets permissions to an agent's default:** When you apply a
   sequence of templates that leaves an agent and returns to it in a riskier permission mode (such as moving from
   **Approve** to **YOLO** on an agent like Goose whose default is **YOLO**), Farhelm shows a red warning banner with an
   **Undo** button—unless a later template chose the permission directly. Today, a template whose approvals field is set
   to "Agent default" is treated as a direct choice and silences that banner, even when the agent's default is **YOLO**
   and no template named **YOLO**. (A single template that resets permissions to an agent's default without switching
   agents also shows no red banner.) Should Farhelm leave this as it is, stop a "use the agent's default" template from
   silencing the banner after an agent switch, or revisit the rule across template application so any net move to a
   riskier mode through a default—including a single reset template without an agent switch—shows the red banner?
2. **False "because the previous mode isn't available" notice beside the red banner:** When a sequence of templates
   leaves an agent and returns to it in a riskier mode, the red banner explains that an earlier template switched agents
   or changed permissions. Right underneath the permission buttons, however, the launcher's ordinary changed-settings
   notice can still say permissions switched to **YOLO** "because the previous mode isn't available"—left over from an
   intermediate agent switch—even though the final agent supports the previous mode. Should Farhelm leave that notice as
   it is, hide or replace it whenever the red banner is shown for the same change, or compute the changed-settings
   notice from the net before-and-after launcher form rather than keeping reasons from intermediate switches?
3. **Applying a numbered base name that matches an existing exact name keeps a name-taken conflict:** If a checkout
   folder name is already taken (such as `docs` that you typed, or from a template with a fixed, non-numbered name), the
   launcher shows a name-taken conflict. If you then apply a template carrying that same text (`docs`) as a base name
   that numbers checkouts automatically (so it should advance to `docs-2`), the field label changes to say it will be
   numbered if taken, yet the conflict stays and the name remains `docs` until something else changes because the text
   itself did not change. Should Farhelm leave this as it is, or always switch into auto-numbering and resolve the
   conflict when a template brings a numbered base name—even when its text matches the exact name already in the field?
4. **Half-failed template rename followed by saving under a third name:** If renaming a template fails partway—after
   saving the new name and before removing the old one—pressing **Save** again in that open editor now finishes the
   rename. However, if you instead change your mind and save under a third name (or if the editor closes or your
   connection drops mid-rename), the intermediate copy stays behind and can keep the template's quick-launch mark (which
   chooses the **Quick launch** target in the quick switcher) and number shortcut, so pressing that shortcut later
   launches the leftover copy instead of the template you saved. Should Farhelm leave this as it is, clean up the
   leftover copy or move shortcuts when saving under a third name, or make template renames a single all-or-nothing
   operation on the helm so a rename either completes cleanly or leaves everything unchanged?
5. **Error message when removing the old template fails during a rename:** When renaming a template succeeds in saving
   the new copy and fails only while removing the old template, the error message reports only that removal failure. It
   does not tell you that the new name was already saved or that pressing **Save** again will finish the rename. Should
   Farhelm leave the message as it is, rewrite that error to explain that the new name was saved and pressing **Save**
   again will finish, or eliminate the half-saved state altogether through the single-step helm rename in item 4?
6. **Anything else needed now that these launch-template changes have landed:** Considering everything that landed, does
   anything else need a fix or follow-up?

## As the user

1. I set Goose to **Approve** so it asks before acting, and I keep a reusable "reset to defaults" template whose
   approvals setting says only "Agent default"—never **YOLO**. Whether I apply that template directly on Goose or at the
   end of a sequence that passes through Codex and returns to Goose, the launcher ends on Goose in **YOLO** mode with no
   red warning banner and no one-click **Undo**. Since most agents default to a safer mode and I am still looking at
   Goose, I would not expect "Agent default" to quietly turn approvals off without warning me.
2. I start on Goose in **Approve** mode and apply a sequence of templates that passes through Codex and comes back to
   Goose. At the top, the red banner tells me permissions changed from **Approve** to **YOLO** because an earlier
   template switched agents or changed permissions. Right underneath the permission buttons—where **Approve** is visibly
   available—a second notice says permissions switched to **YOLO** "because the previous mode isn't available." Worse,
   if a third template in the sequence sets **Approve** again, no red banner appears, yet that notice underneath still
   claims permissions switched to **YOLO** while the form sits on **Approve**; and if an intermediate switch cleared my
   chosen model or effort setting before returning to the original agent, the notice about losing it vanishes
   altogether.
3. I am creating a new checkout and type `docs`, and Farhelm warns that `docs` is already taken. Remembering that I have
   a `docs` template that auto-numbers checkouts, I apply it expecting Farhelm to pick `docs-2`. The label beside the
   field updates to say the name comes from the template and is numbered if taken, yet the text stays `docs`, the
   name-taken conflict stays, and I cannot launch until I manually edit the name and apply the template again.
4. I rename a template that has a number shortcut or quick-launch mark while also changing its working folder, and
   **Save** fails halfway. If I decide to pick a third name instead of retrying—or if my connection drops or I close the
   editor—the intermediate copy stays behind holding my shortcut. The next day, pressing my usual shortcut silently
   launches the outdated leftover copy in the wrong folder, and I may not notice until an agent has already started
   working there.
5. I rename a template and press **Save**, and an error says only that the old template could not be deleted. Nothing
   tells me whether my edits were saved under the new name, whether my shortcuts already moved, or that pressing
   **Save** again in the open editor will finish removing the old template. Thinking the rename failed completely, I
   might close the editor to inspect the template list—losing the easy retry—or switch to another name and leave behind
   a duplicate holding my shortcuts.
6. Two issues stand out beyond items 1–5 (plus a third that appears practically unreachable in normal use). First, if I
   am on Codex in **Guarded** mode and apply a single template that chooses Goose and **Approve**, the form shows
   **Approve**, yet the notice below still says permissions switched to **YOLO** because the previous mode is not
   available—making me stop and check whether Goose is about to run without asking. Second, in the quick switcher, if I
   arrow down to a row like "Quick launch: Build" and press Enter at the exact moment an agent or another window moves
   the quick-launch mark to a different template, Farhelm can launch the replacement template before its new name has
   ever appeared on screen. Third, if I press **Undo** after deleting a template while the Templates dialog is still
   open and Farhelm is busy or otherwise unable to start restoring it, the status line clears with no explanation.

## Decision

1. **Red permission-escalation banner when a template resets permissions to an agent's default — confident:** Revisit
   the escalation rule across template application so any net move from a safer permission mode to a riskier one through
   an agent's default—including a single template that resets permissions to default without switching agents—shows the
   red warning banner with **Undo** (and a clear reason explaining that a template reset permissions to that agent's
   default). Suppress the red banner only when a template names the final permission mode explicitly. Scoping the fix
   only to sequences that switch agents was turned down because it would make the same "Agent default" template warn
   after a round-trip agent switch yet stay silent when applied directly on Goose.
   - _Limits:_ Launching straight from a quick launch that never opens the launcher form shows no red banner (necessary,
     because there is no earlier form state to compare against; the host's own **YOLO** confirmation policy still
     applies unless turned off). A single template saved with Goose selected and approvals set to reset to default
     already shows **YOLO** next to that option in the template editor, so warning when applying it over **Approve** may
     feel briefly redundant to someone who remembers that label (avoidable by exempting templates that pair an agent
     with its default reset, which was turned down so the rule stays simple and errs on the safer side; small because
     the banner lasts eight seconds and only appears when risk increases).
2. **False "because the previous mode isn't available" notice beside the red banner — confident:** Compute the
   launcher's changed-settings notice from the net difference between the form before templates are applied and the form
   after, rather than keeping leftover notices from intermediate agent switches. Explain each real net change (including
   a cleared model or effort setting lost during a round trip) accurately for the final agent, and omit the permission
   line when the red banner already explains the permission change. Merely hiding the notice while the red banner is
   visible was turned down because the banner disappears on its own after a few seconds, and the same stale notice also
   appears with no banner at all when a later template restores **Approve** or switches back to a safer mode.
   - _Limits:_ None. Intermediate settings from templates along the way that never took effect on the final form are not
     narrated, which is what users expect.
3. **Applying a numbered base name that matches an existing exact name keeps a name-taken conflict — confident:**
   Whenever a template switches a checkout name from an exact typed name or a fixed, non-numbered template name to an
   auto-numbered base name, always switch into auto-numbering and recheck conflicts—advancing straight to a free
   numbered name such as `docs-2`—even when the text already matches what was already in the field. Reapplying a
   template with the same base name when the field is already being numbered keeps the current number it already found.
   - _Limits:_ Auto-numbering stops searching after `-50` (avoidable by extending or changing the search; small because
     it takes fifty taken checkouts with the same base in the same folder to hit it). Another session or tool can still
     claim the displayed folder name between the preview check and pressing **Launch** (necessary because the preview
     does not reserve the folder, and retrying handles it).
4. **Half-failed template rename followed by saving under a third name — confident:** Make template renames a single
   all-or-nothing operation on the helm, so saving a renamed template writes the new name, moves its quick-launch mark
   and number shortcut, and removes the old name together—or leaves everything unchanged on failure and keeps the
   editor's changes ready to retry (while still refusing to overwrite another existing template). Patching only the
   third-name path in the app was turned down because it adds fragile multi-step workarounds in the app that still
   strand duplicates whenever the editor is closed, the app quits, or the connection drops mid-rename.
   - _Limits:_ Any duplicate templates already stranded by half-finished renames before this change still need manual
     cleanup (necessary, because Farhelm cannot reliably distinguish old leftovers from intentionally separate
     templates). If the connection drops after sending a rename and before the reply arrives, the app cannot confirm
     immediately whether the rename went through until it reconnects and refreshes the list (necessary network
     uncertainty, though the helm's saved templates and shortcuts are always either fully renamed or completely
     untouched). A newer desktop app connected to an older helm before the helm updates refuses renames cleanly until
     upgraded (avoidable by keeping the old multi-step fallback in the app, which was turned down so the fragile
     step-by-step retry logic can be removed; small because the desktop app normally updates with its local helm and a
     clean refusal never half-saves).
5. **Error message when removing the old template fails during a rename — confident:** Eliminate the half-saved rename
   state altogether through the single-step helm rename in item 4, so any rename failure leaves everything unchanged and
   the error message naturally tells the whole truth. If the single-step rename has to wait before shipping, apply a
   one-sentence interim wording fix in the meantime—telling you that the new name was saved, giving the removal error,
   and noting that pressing **Save** again in the open editor retries finishing the rename (without claiming the old
   template is still there, since an agent or another window may already have removed it before the delete ran). Leaving
   the current message alone was turned down because it hides the most important fact—that your edits were already
   saved—and encourages closing the editor or picking another name.
   - _Limits:_ While the single-step rename is pending, recovery from a mid-rename failure still depends on keeping that
     editor open (avoidable by shipping item 4). Once item 4 lands, a dropped connection mid-flight still leaves the
     outcome uncertain until reconnected (necessary network uncertainty, with no half-renamed state left behind), and a
     newer app talking to an older helm cleanly refuses renames until upgraded (avoidable by keeping the multi-step
     fallback in the app; small during normal paired updates).
6. **Anything else needed now that these launch-template changes have landed — tentative (one unanimous decision, two
   splits):** Unanimous recommendation (all three council members confident): fold the single-template changed-settings
   notice bug into item 2 so the before-and-after comparison runs after every template application—single templates as
   well as stacked sequences—fixing the case where applying one template that sets Goose and **Approve** leaves
   "Permissions switched to YOLO" standing underneath **Approve**. Split recommendation (two of three council members):
   also guard pressing Enter on the quick switcher's **Quick launch** row so it never launches a replacement template
   whose name has not yet appeared on screen; the third member thinks that instant-before-Enter race is too rare to
   justify a follow-up and notes that Farhelm already treats an instant-before-keypress change as an acceptable timing
   window. Majority recommendation (two of three council members): leave the template deletion **Undo** case alone,
   because the Templates dialog only runs one template change at a time and closes if the connection drops, leaving no
   realistic way for an **Undo** restore to fail to start while the dialog is usable; the third member recommends
   showing an error message there anyway because the change is small. All three council members agree nothing else in
   what landed needs a follow-up beyond items 1–5 (leaving aside a separate wording mismatch between command-line and
   app checkout settings already queued elsewhere).
   - _Limits:_ If the **Quick launch** Enter guard is added, pressing Enter at the exact moment the quick-launch mark
     moves requires pressing Enter a second time once the replacement name appears on screen (avoidable by remembering
     and launching the previously visible target when the row updates, which adds extra complexity for a simultaneous
     change; small). If the **Quick launch** Enter guard is skipped, an Enter pressed during that split-second mark move
     before the new name appears on screen can launch the replacement template unseen (avoidable by checking whether the
     replacement name has been shown; two council members consider it worth fixing given the risk of launching the wrong
     setup, while one considers it small and rare). If the **Undo** error message is skipped, an unreachable-looking
     failure to start restoring a deleted template clears the status line silently (avoidable by showing an error
     instead of clearing the status line; two council members judge it practically unreachable in a usable dialog, while
     one favors reporting it anyway).

## Why

1. "Agent default" reads like a safe baseline, and scoping the fix to agent-switching sequences (Option B) creates an
   inconsistency no user can predict: starting on Goose in **Approve**, `[Codex, Goose, defaults]` would show the red
   banner when landing on **YOLO**, while `[defaults]` alone would switch **Approve** to **YOLO** silently. An agentless
   reset shows only `Agent default` in the template editor, and some hosts disable launch-time YOLO confirmation. In
   `crates/gui/farhelm-gui/src/templates/apply.rs`, the code already compares the before-and-after drafts; checking for
   an explicit `Some(Some(_))` rather than `permissions.is_some()`, treating a `Some(None)` reset to a riskier mode as
   an escalation even without an agent switch, and adding one concise banner reason (for example, that a template reset
   permissions to that agent's default) is small (~30 lines) and simplifies `R-5RZZ4` / `R-4XYRN` into one rule based on
   what the user explicitly chose.
2. In `crates/gui/farhelm-gui/src/launcher/draft.rs` and `templates/apply.rs`, `reconciliation_notice` retains only the
   last intermediate agent switch's message and is never cleared when a later template sets permissions explicitly.
   Hiding the notice only while the red banner is visible (Option B) misses cases where the banner expires, misses false
   notices with no banner (`[Codex, Goose, Approve]` still claims permissions switched to **YOLO** beside **Approve**,
   and round-tripping from Codex **YOLO** through Goose **Approve** back to Codex falsely says the previous mode isn't
   available), and misses lost-model notices erased by a return switch. Computing one net notice from the before and
   final drafts—omitting the permission line when the red banner already covers it and using a true reason when the
   final agent supports the previous mode—fixes all three in one small pure helper with no new UI state, matching the
   `messages-tell-the-truth` ruling.
3. Switching from a typed exact name or a fixed template name to an auto-numbered base name changes the user's intent
   even when the text is identical, and displaying `From template · numbered if taken` beside an unresolved conflict
   violates both `screen-catches-up` and `messages-tell-the-truth`. Checking the code turned up a different root cause
   than the brief cited: for a typed name, `checkout.naming` in `launcher/draft.rs` (`edit_name`) is already at its
   default, so resetting it alone does not trigger a recheck. The real blocker is that `PreviewKey` in
   `crates/gui/farhelm-gui/src/launcher/view/checkout.rs` omits whether the title is auto-numbered
   (`draft.numbered_base().is_some()`), so `follow_preview` sees an identical key and reuses the cached name-taken error
   without advancing `advance_checkout_name`. Including auto-numbered state in `PreviewKey` (and resetting
   `checkout.naming` when moving from an exact or fixed name to a base name, while keeping the current number when
   reapplying the same already-numbered base) fixes both typed-then-template and fixed-template-then-base-template in a
   few lines.
4. Today a template rename in `crates/gui/farhelm-gui/src/templates/editor.rs` runs up to four separate client requests
   (`PUT` new, move quick-launch mark, move number keys, `DELETE` old). Even though a mid-rename failure followed by
   choosing a third name is rare—now that the stale-number-key failure was fixed—changing your mind is not the only way
   to strand a duplicate holding shortcuts: closing the editor, quitting the app, or a dropped connection (which closes
   the dialog and discards `stored_as`) strands the same half-renamed state with no way for **Save** to resume. Patching
   only the third-name path on the client (Option B) adds more multi-step client logic and deletion edge cases without
   covering closed editors or dropped connections. On the helm, `launch_templates` and `preferences` already share one
   SQLite database and `HelmStore::put_launch_template_with_bindings_if` already updates templates and bindings
   transactionally; adding a single atomic rename route fixes Q4 and Q5 at the root while reducing net complexity by
   deleting the client's four-step `Step` state machine and `stored_as` retry workaround.
5. Under `messages-tell-the-truth`, `Step::Delete` reporting only the raw helm delete refusal hides that the new copy
   and shortcuts were already saved (unlike `Step::Mark` and `Step::Keys`, which already begin with "Saved under the new
   name, but…"). Rewording `Step::Delete` alone (Option B) only explains a broken intermediate state that disappears
   once Q4 makes renames a single SQLite transaction on the helm—where any refusal truthfully means nothing changed. If
   Q4 has to wait, the one-sentence interim wording ("Saved under the new name, but couldn't delete the old template:
   (reason). Press Save again to finish."—avoiding any claim that the old template still exists, and noting retry rather
   than promising success) is a cheap stopgap.
6. All three members confirmed Member A's finding in `templates/apply.rs`: for a single template that sets Goose and
   **Approve** (without setting a model), `choose_harness` writes the YOLO notice and `choose_permissions` leaves it
   standing; running Q2's before-and-after comparison on every `apply()` call (single or stacked) fixes it at zero extra
   cost. In `quick_switcher.rs`, GPUI can redraw a dirty window specifically to dispatch a queued key (`prompt.rs`)
   before presenting that frame on screen, overwriting `self.quick_name` before the replacement name is visible; Members
   B and C recommend closing that window in ~10 lines by reusing Farhelm's existing `ActionFrame` check (matching the
   maintainer's newer `stray-clicks-and-keys` ruling given the consequence of starting the wrong session), whereas
   Member A judged the race too unlikely because agent template edits normally go through an approval card and the older
   rule accepts that instant-before-Enter window. On template Undo (`templates/dialog.rs::restore`), clearing the status
   line when `operations.start` returns `Err(NotStarted::Busy(_))` or `save_command` returns `None` is a ~6-line fix
   (`NotStarted::BUSY_REASON`) that Member C favored, while Members A and B rejected/withdrew it because the dialog's
   busy lock serializes writes, stored templates validate, and losing the operation store accompanies an already-inert
   window. The other landed fixes (#6292, #6295, #6297, #6298, #6299) need no follow-up, and the checkout CLI-vs-app
   naming mismatch is already queued in `review_feedback_queue/`.

## Where the members differed

- **Q1:** In round 1, A and C chose Option B (fix only agent-switching sequences so a later "Agent default" reset does
  not silence the red banner, leaving standalone reset templates without an agent switch alone), while B chose Option C
  (revisit the rule across template application so any net escalation through a default warns, including standalone
  resets without an agent switch). In round 2, both A and C moved confidently to Option C, convinced by B that warning
  on `[Codex, Goose, defaults]` while silently escalating to **YOLO** on `[defaults]` alone is an implementation-driven
  contradiction and that adding one banner reason for a reset is modest. The strongest remaining counterpoint—accepted
  by all three as a small tradeoff—is that a template saved with both Goose and its default reset already shows **YOLO**
  in its reset label in the editor, so warning when applying it over **Approve** may feel briefly redundant. Result:
  unanimous confident decision for Option C.
- **Q2:** All three members agreed confidently on Option C from the first round (with no avoidable limits), noting that
  hiding the notice only beside the red banner leaves false notices behind when the banner expires or when a later
  template restores **Approve**, and misses cleared-model notices erased by a round-trip switch. No debate was needed.
- **Q3:** All three members agreed confidently on Option B from the first round (with no avoidable limits that matter),
  agreeing that switching from an exact or fixed name to a numbered base name must advance past an existing conflict
  even when the text matches, while reapplying an already-numbered base keeps its current number. No debate was needed.
- **Q4:** In round 1, A chose Option A (leave the third-name leftover alone because mid-rename failures plus a mind
  change are rare and a new helm operation felt heavy), while B and C chose Option C (make template renames atomic on
  the helm). In round 2, A moved confidently to Option C after recognizing that dropped connections and closed editors
  strand the same half-renamed duplicates (which A had previously misread as making the problem rarer) and that
  replacing the client's four-step retry state machine with a helm transaction reduces net complexity. The best argument
  against C—noted by A—is that it replaces just-landed retry code for an uncommon failure and requires paired app/helm
  updates for renames. Result: unanimous confident decision for Option C.
- **Q5:** In round 1, A chose Option B (a one-sentence wording fix for the delete-step error), while B and C chose
  Option C (eliminate the half-saved state via Q4's atomic rename, with B proposing interim wording if Q4 waits). In
  round 2, A moved confidently to Option C alongside their move on Q4, agreeing with B's interim wording if Q4 has to
  wait. Result: unanimous confident decision for Option C.
- **Q6 (chair correction on script comparison):** In round 1, A chose Option B for the single-template changed-settings
  notice bug (Codex **Guarded** plus one Goose/**Approve** template leaving a false **YOLO** notice), B chose Option B
  for two different items (guarding Enter on the quick switcher's **Quick launch** row against an unseen replacement
  name, and reporting a template **Undo** restore that failed to start), and C chose Option A (nothing else needed
  beyond Q1–Q5). In round 2, all three picked Option B with confidence, so the script reported unanimous confident
  agreement on Option B. The chair corrected Q6 to `tentative` because the members agreed unanimously only on folding
  A's single-template notice bug into Q2, while splitting on the other two items: B and C (2–1) recommended also
  guarding Enter on the **Quick launch** row (A argued the split-second race is too rare, agent edits normally require
  approval, and the older rule accepts that window), while A and B (2–1, after B withdrew their round-1 recommendation)
  recommended leaving the template **Undo** start-failure case alone as practically unreachable in a usable dialog (C
  still favored adding the ~6-line error message).

## Members' answers

### Q1: A, first answer

#### As the user

I'm on Codex with **Guarded**. I apply a Pi template, then one of my own that only says approvals are "Agent default". I
think of "default" as the normal, safe setting, but Pi's default is **YOLO**. The Pi template alone gives me a red
warning. Adding "Agent default" removes it, which is the opposite of what I'd expect. The form does show **YOLO**, but
the banner exists because people miss that.

#### Decision

Fix it. A later template that only says "Agent default" no longer silences the warning. If the templates end on a
riskier mode that none of them showed me by name, the red banner appears.

#### Why

"Default" isn't a choice of **YOLO**. The template editor makes the difference visible:

- With no agent in the template, it says "Agent default".
- With Goose in the template, it says "YOLO (reset to default)".

So a template that sets both the agent and its default did show the mode, and can stay quiet.

The fix is small. After a later reset, Farhelm should compare the form as it then stands, not as the last agent switch
left it. Option C reopens the wider rule for little gain.

#### What the user would still run into

- One template that sets Goose and its default shows no banner. This is avoidable, but small, because its editor showed
  **YOLO**.
- An "Agent default" template applied to Goose without changing agents shows no banner. Removing this would mean warning
  about permission-only changes and new banner wording. It is small, because I changed only the permission and the form
  shows the result.

#### Doubts

The maintainer's approved wording counts any permission set by a later template as chosen. This narrows it for resets,
so that rule needs an edit.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I'm on Goose with **Approve**, so it asks before acting. I apply my "defaults" template, which says only "Agent
default". Goose is now on **YOLO**. If that template came after a trip through Codex, I'd expect a red warning. I'd
expect the same warning if I applied it alone. The result is equally risky, and I never picked **YOLO** either time.

#### Decision

Use one rule: if applying templates leaves me on a riskier mode, and the mode came from an agent's default and not from
a template that names it, show the red banner with Undo. That holds with or without an agent switch.

#### Why

The user can't be expected to know that a warning depends on whether some template switched agents along the way.
"Default" sounds safe, which makes it a poor way to consent to **YOLO**.

The rule is also easier to state than B's: naming the mode is a choice, and falling back to a default isn't. The code
already compares the form before and after. It would also need to count a reset as a change, and the banner needs one
more true reason, such as "a template reset permissions to Goose's default".

#### What the user would still run into

A quick launch that never shows the launcher has no banner. That is necessary, because there is no earlier form to
compare with. The host's own **YOLO** question still applies unless I turned it off.

#### Doubts

This changes the approved rule that a permission set by the last template counts as chosen directly, so the maintainer
should see the new wording. A template that sets Goose and its default will now warn, although its editor showed
**YOLO**. One extra eight-second banner is acceptable.

#### What changed

I moved from B to C. B's example of a single reset is the same surprise I objected to, and I had excused it because no
agent switched. C's point about the new banner reason is true, but that is one sentence, not a redesign.

Option: C Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I set Goose to Approve because I want to see what it proposes before it acts. I apply a few templates to set up the
work. I'm still looking at Goose, so I have little reason to check whether approvals are still on. I'd want a
conspicuous warning if I've just turned them off.

I'd expect the same warning if I applied just one template that reset approvals to whatever the agent normally uses.

#### Decision

Revisit the rule across template application. Warn when applying templates makes the effective permission more dangerous
through a default, including when the agent stays the same. Keep the exemption for a final, explicit choice of the
particular mode.

#### Why

A template with no agent can literally say “Agent default”. Its author may have had no idea which agent would supply
that default. A host can also be configured to launch YOLO sessions without asking.

The brief needs one qualification. A single switch that **omits** permissions can already warn. Explicitly resetting
them suppresses the warning. The editor even distinguishes a reset from choosing the same mode by name.

I'd refine the maintainer's approved rule about direct choices. Compare the effective permissions before and after
application, preserve the existing treatment of choices before the last switch, and explain a reset as a reset. Undo
should restore the whole previous form.

#### What the user would still run into

An unseen quick launch has no previous open form to compare against. The host's existing YOLO confirmation policy still
applies.

#### Doubts

A reset saved with Goose selected does show YOLO in the editor. The extra warning is still worthwhile when applying it
over Approve.

Option: C Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I have a template that resets a few settings to their defaults. I use it on different agents. On Goose, I’ve
deliberately selected Approve. Applying my reset template turns approvals off.

I'd want the same warning whether I applied that template alone or included it at the end of a sequence. I'd be
particularly unlikely to check approvals again if I hadn't even changed agents.

#### Decision

Warn whenever applying templates to an open launcher makes the effective permission more dangerous through a default.
Include resets that leave the agent unchanged. Keep the exemption for a final explicit choice of the particular
permission mode.

#### Why

An agentless template can say “Agent default” and change several settings at once. The user may be applying it for an
entirely different reason. The permission control shows the result, but that's equally true in the cases where everyone
agrees a warning is warranted. Some hosts launch YOLO sessions without asking.

Comparing the original and resulting permissions is already needed for the narrower fix. A reason such as “The template
reset approvals to Goose's default” also works when the agent didn't change. That seems a modest extension of the
approved rule.

#### What the user would still run into

A template saved with Goose selected can show “YOLO (reset to default)” in its editor. Someone who remembers choosing
that reset may find the warning redundant. Exempting those templates would avoid it, but the warning is brief and only
appears when risk increases.

#### Doubts

None.

#### What changed

A's distinction between the two editor labels is useful. But choosing a reset and explicitly choosing YOLO remain
different instructions even when they currently produce the same result. C's narrower rule would leave the very same
agentless reset behaving differently according to what preceded it.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I keep a small "reset to defaults" template so I can strip custom overrides before launching. In the template list it
says it sets approvals to the agent's default—it never says **YOLO**. Suppose I start on Goose in **Approve** mode and
run a sequence of templates that passes through Codex, comes back to Goose, and applies my defaults template. The
launcher switches me to **YOLO** because Goose's default is **YOLO**, yet no red warning banner appears. Most other
agents default to a safer mode, so I would not expect "agent default" to quietly drop me into **YOLO** without the same
red warning and one-click Undo I get from other escalating switches.

#### Decision

Only a template that names a specific permission mode should suppress the red permission-escalation banner. If an
agent-switching sequence resets permissions to the agent's default and lands on a riskier mode like **YOLO**, show the
red banner with Undo.

#### Why

Treating "use the agent's default" as a deliberate choice of **YOLO** violates Principle #6 (make added risk obvious).
In the template editor, an agentless reset displays "Agent default", not "YOLO". Fixing this in `templates/apply.rs` is
tiny: treat only `Some(Some(_))` (an explicit mode) as suppressing the banner rather than `permissions.is_some()`, and
compare the final draft against `before` when a later template resets to `Some(None)` (which also covers switching to
Goose with Approve and then applying a default-reset template). Option C's broader redesign—adding a banner even when no
agent switch happened—would introduce a new banner reason and spec surface for a rare field.

#### What the user would still run into

Applying a standalone "use agent's default" template with no agent switch while already on Goose in **Approve** mode
still moves to **YOLO** without the red banner. Nothing fundamental requires this—a broader rule like Option C could
warn there too—but the scenario is rare, the open launcher immediately shows **YOLO** selected, and Launch still asks
for YOLO confirmation unless turned off, so a typical user is unlikely to be tripped up.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I set Goose to **Approve** because I want to review its actions. Then I apply a reusable "reset to defaults" template
whose description says approvals use the agent's default—never **YOLO**. Whether I apply that template directly on Goose
or at the end of a sequence that visited Codex first, I end up on Goose in **YOLO** mode without ever naming **YOLO**.
Since most other agents default to a safer mode and I am still looking at Goose, I would not expect "agent default" to
quietly disable approvals without the red warning banner and one-click Undo.

#### Decision

Revisit the escalation rule across template application so any net move to a more dangerous permission through a
default—including a single template that resets permissions to default without switching agents—shows the red banner
with Undo. Keep suppressing the banner only when a template names the final permission mode explicitly.

#### Why

Keeping the fix scoped to agent-switching sequences (Option B) creates a contradiction no user could guess: starting on
Goose in **Approve**, `[Codex, Goose, defaults]` warns when it ends on **YOLO**, while `[defaults]` alone silently
switches **Approve** to **YOLO**. Under Principle #13 and Principle #6, the rule should follow what the user actually
chose rather than whether an internal agent switch happened. Comparing effective before-and-after permissions in
`templates/apply.rs` whenever the final permission comes from a switch or a `Some(None)` reset—and adding one concise
banner reason for a template reset—is small (~30 lines) and removes that gap cleanly.

#### What the user would still run into

An unseen quick launch has no open form to compare against, so no banner appears there (necessary: there is no prior
form state; the host's YOLO confirmation policy still applies).

#### Doubts

A single template saved with both Goose and its reset shows "YOLO (reset to default)" in the editor, though warning when
applying it over **Approve** still errs on the safer side.

#### What changed

Changed from Option B (`Limits: small`) to Option C (`Limits: necessary`). Member B's argument convinced me: silently
escalating **Approve** to **YOLO** on a standalone "Agent default" template while warning on the same template after a
round-trip agent switch is an avoidable, implementation-driven inconsistency that is cheap to remove.

Option: C Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

The red banner says an earlier template changed my permissions. Below the permission buttons, another line says the
previous mode isn't available, yet I can see **Approve** right there. I'd wonder which one to believe. I'd be more
annoyed if a line said "switched to YOLO" while the form showed **Approve**.

#### Decision

After templates are applied, the line under the agent choices should describe the difference between the form before and
the form now, with a reason that is true. It shouldn't repeat what the banner already says.

#### Why

Hiding the line beside the banner (B) fixes only the place where this was noticed. The code has the same fault in two
other cases:

- **False line, no banner.** Apply Codex, Goose, then a template that sets **Approve**. The line can still say
  permissions switched to **YOLO**.
- **Missing line.** Start on Codex with a chosen model, then apply Claude and Codex templates together. The Claude step
  clears the model, and the Codex step then erases the message about it. I lose the model without being told.

All three come from keeping only the last step's message. Comparing before and after fixes them together. Farhelm
already has the function that words such a comparison. The reasons need care, because "this agent doesn't support it"
can be false after a round trip.

The maintainer has already agreed that every untrue message gets corrected.

#### What the user would still run into

None.

#### Doubts

I read these cases in the code and didn't run them. If the comparison turns out to be complicated, B plus clearing the
line whenever a template sets the permission is an acceptable smaller fix.

Option: C Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I see a warning that Goose changed from Approve to YOLO. Underneath, Farhelm says my previous mode isn't available. I
was using Approve on Goose a moment ago. I'd wonder whether I can put it back or whether something changed about the
agent.

It's worse if I apply another template that restores Approve and the ordinary notice still says I've switched to YOLO.

#### Decision

Make the changed-settings notice describe what changed between the form I started with and the one I got. Give the
permission change one accurate explanation, and keep useful information about other settings that were cleared.

#### Why

The ordinary notice describes the last individual edit that supplied one. In the example, Goose really can't use Codex's
Guarded mode. But I never chose Guarded or saw it on the form. My previous mode was Approve.

Hiding the sentence while the banner is visible misses two cases. The banner expires, and a later explicit permission
choice can prevent it appearing altogether. The ordinary notice can still mislead me in either case. It can also combine
permission information with a useful explanation about a lost model or effort.

The launcher already has the original and resulting forms. Use them to judge what needs explaining, with a neutral
explanation when the final agent supports a choice that disappeared along the way.

#### What the user would still run into

None. I don't need a history of intermediate settings that were never presented to me.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I am on Goose with **Approve** and apply a sequence of templates that goes through Codex and back to Goose. The red
banner at the top tells me permissions changed from **Approve** to **YOLO** because an earlier template switched agents
or changed permissions. Right underneath the approvals buttons, a second notice says permissions switched to **YOLO**
"because the previous mode isn't available." That is flatly untrue—Goose does support **Approve**—and it contradicts the
banner right above it. Worse, if a third template in the same sequence sets **Approve** again, no red banner appears,
yet the notice underneath still claims permissions switched to **YOLO** while the form is sitting on **Approve**.

#### Decision

Compute the launcher's changed-settings notice once for a multi-template sequence from what the form started with and
what it ended on, rather than keeping leftover reasons from intermediate agent switches.

#### Why

Under the maintainer's `messages-tell-the-truth` ruling, untrue notices should be fixed at their cause (Principle #13).
Option B (hiding the notice only when the red banner appears) leaves other false notices intact: `templates/apply.rs`
retains the last intermediate `reconciliation_notice` and never clears it when a later template sets permissions, so
`[Codex, Goose, Approve]` still says "Permissions switched to YOLO" beside **Approve**, switching from Codex (**YOLO**)
through Goose (**Approve**) back to Codex falsely says the previous mode isn't available with no red banner, and
returning to an agent after an intermediate switch erases a cleared-model notice even though the model was lost.
Computing one net notice from `before` vs final `draft` (and omitting the permission line when the red banner already
explains it) fixes all of these in one small pure helper with no new UI state.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I type `docs` as the name of a new checkout and see that it's taken. I remember that my template numbers names
automatically, so I apply it. The name field now says "From template · numbered if taken", but the name stays `docs` and
the conflict stays too. I can't launch, and the screen tells me the problem should have solved itself. I'd think
numbering was broken.

#### Decision

Fix it. When a template brings a name that may be numbered, Farhelm numbers it if it's taken, even if I had already
typed the same text.

#### Why

The template changed something real: my exact name became a base that can be numbered. Farhelm notices only changed
text, so it keeps the old answer and never moves on to `docs-2`.

This isn't far-fetched, because applying a numbering template is a natural response to seeing "taken". The label beside
the field is also untrue while this lasts, which goes against two decisions the maintainer agreed with: messages tell
the truth, and the screen catches up.

The fix is small. When the name changes from exact to numbered, start the numbering afresh and act on the "taken"
answer. Resetting the number alone isn't enough, because the name being checked would still be `docs` and nothing would
ask again.

Applying the same template twice should still keep the number it had found.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I type `docs` and find the folder is taken. Then I remember I have a template that picks an available number for me. I
apply it and see “From template · numbered if taken” alongside the same conflict.

I'd assume numbering was broken. I shouldn't have to change the name to something else and apply the template again.

#### Decision

Applying a numbered base name should resolve an existing conflict even when the text is identical. Keep the current
number when reapplying the same base that's already being numbered.

#### Why

The user's instruction changed even though the letters didn't. The distinction matters in both directions. A fixed name
or a name I type myself should stay exact.

The code already changes the name's meaning when the template applies. The missed step is in the checkout preview. It
remembers the occupied result for `docs`, and the change from exact to numbered doesn't trigger another answer.
Advancing to the next candidate currently happens when an answer arrives.

Make the preview respond to a change in naming policy too. Simply resetting the counter won't solve this case. Reusing a
still-current occupied answer to advance would also be reasonable.

#### What the user would still run into

Farhelm stops at `-50`. Removing that limit would mean extending the search or finding available names more efficiently.
It takes fifty occupied candidates for the same base in the same checkout location to matter.

Someone else can also take the displayed name before Launch. Another attempt is reasonable because the preview doesn't
reserve the folder.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I am creating a managed checkout and type `docs` as the session name. Farhelm tells me `docs` is already taken.
Remembering that I have a `docs` template that auto-numbers checkouts, I apply it expecting Farhelm to pick `docs-2` for
me. Instead, the name-taken error just sits there and nothing changes until I manually edit the name or poke another
control. It looks like applying the template failed or was ignored.

#### Decision

When a template applies an auto-numbered base name, always switch the checkout name into auto-numbering mode and recheck
conflicts even if the text already matches what you typed, so it advances straight to a free numbered name like
`docs-2`.

#### Why

This follows both `screen-catches-up` and `messages-tell-the-truth`: once the user switches from an exact name to an
auto-numbered base name, the old conflict is stale and must resolve immediately. Note that checking the code reveals a
different root cause than the brief cites: for a typed name, `checkout.naming` is already at its default, so resetting
it in `draft.rs` (`edit_name`) would not clear the conflict. The real blocker is that `PreviewKey` in
`launcher/view/checkout.rs` does not include whether the title is auto-numbered (`draft.numbered_base().is_some()`), so
`follow_preview` sees an identical key and reuses the cached name-taken error without re-checking or calling
`advance_checkout_name`. Including auto-numbered state in `PreviewKey` (and resetting `checkout.naming` when
transitioning from an exact or fixed name to a base name) fixes both typed-then-template and
fixed-template-then-base-template in a few lines with no extra complexity.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I rename a template and it fails partway. Instead of pressing **Save** again, I pick a third name, and that works. Later
I press 3 and get the leftover copy. At first it's identical, so I'd notice only after editing the template I kept. In
Templates I'd see an extra entry holding the ⚡ mark or the 3, and I'd delete it and set the shortcut again.

I can describe this, but I doubt I'd ever meet it.

#### Decision

Leave it. The leftover copy is visible, and nothing I made is lost.

#### Why

It needs two unlikely things together: Farhelm refusing one step of a rename, and me changing my mind about the name.
The first is rarer than it sounds. A dropped connection doesn't normally produce this state in the open editor, because
the app discards the unfinished work then. The one known everyday cause, a number key left over from an earlier
template, was fixed in this plan.

Q5's message also tells me to press **Save** again, which avoids the problem.

Cleaning up under a third name means the editor deletes a second template on its own, which needs care. A one-step
rename (C) would be the proper design, but it adds a new operation to the helm to fix something this rare.

#### What the user would still run into

An extra template that may hold the shortcuts. Nothing fundamental requires it. Removing it takes option B's cleanup or
option C's one-step rename. A typical user wouldn't run into it, and no work is lost.

#### Doubts

A shortcut that starts an outdated template is unpleasant. If renames turn out to fail more often than I think, C is the
right fix, not B.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I rename a template on a helm that runs on another machine, and my connection drops as I save. The dialog closes with
only a general "connection lost". When I'm back, I find two templates, and my shortcuts may be on either one. Or a step
is refused, I choose a third name, and tomorrow my number key starts the outdated copy in the wrong folder.

#### Decision

Make a rename one step. The template, its edits, its ⚡ mark and its number key all move to the new name together, or
nothing changes.

#### Why

A rename is now up to four requests sent one after another, and the app sends each only after the previous one is
answered. If the connection drops in between, the app closes the dialog and forgets the remaining steps. Neither
cleaning up after a third name nor better wording helps then, because no editor is left to finish the rename.

The helm keeps templates and shortcuts in the same database and already changes both together when an agent's template
edit is approved. A rename operation can follow that pattern. It also lets the editor drop its step-by-step recovery, so
there are fewer states to get wrong. It must still refuse a name that another template has.

#### What the user would still run into

- Renames that were left half done before this change need cleaning up by hand. This is necessary, because nothing
  records which copies were leftovers.
- If the connection drops during a rename, I learn whether it worked only after reconnecting. This is necessary, but the
  list then shows one template, never two halves.

#### Doubts

It replaces code that has just landed, for a failure that is still uncommon. An app and a helm of different versions
need a clear refusal, not a silent fallback to the old steps.

#### What changed

I moved from A to C. In round 1 I used the dropped connection as a reason not to worry. That was backwards: the app
dropping the unfinished steps is exactly what strands a half-done rename. B's point about closing the editor led me to
look again, and C's point that the editor gets simpler answers my objection about cost.

Option: C Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I rename my usual build template and change its working folder. Save reports a problem. I decide on a better name, make
another edit, and save successfully. Tomorrow I press my usual number key and start a session in the wrong folder.

I'd care considerably more about that than about finding an extra template in the list. I might not notice the mistake
until the agent has done some work.

#### Decision

Make renaming one operation. Either the edited template and its shortcuts move together to the new name, or the original
stays as it was and the editor keeps my changes for another try.

#### Why

Changing my mind is only one way to encounter this. Closing the editor or quitting after an interrupted rename also
loses the information needed to finish it automatically.

Cleaning up the intermediate copy adds another decision about whether a template that someone may since have edited can
safely be removed. Moving the shortcuts alone leaves two independently usable versions of the same setup.

The helm already stores templates and shortcut preferences in the same database. It changes them together for approved
agent edits and clears bindings together with deletion. A dedicated rename operation needs work across the app and helm,
but removes a succession of failure and recovery states from the editor. Keep the protection against renaming onto
another template.

#### What the user would still run into

Existing half-finished renames need manual cleanup. Farhelm has no reliable record distinguishing those copies from
intentionally separate templates, so it shouldn't guess which to delete.

#### Doubts

The failure followed by a change of mind is uncommon. The possibility of launching the wrong saved setup makes the
broader fix worthwhile.

Option: C Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

My usual template has a number shortcut. I rename it, Save reports a problem, and I decide to use a different name. I
also change the folder before saving again. Everything looks settled.

The next day my shortcut starts an agent in the previous folder. I might spend quite a while figuring out why my
successful edit apparently didn't stick.

#### Decision

Make a rename succeed or fail as a whole. The edited template, quick-launch mark and number shortcut should move
together, even if I close the app before I see the result.

#### Why

A's right about the frequency. The known repeatable shortcut failure has been fixed, and changing names after another
failure makes this particular sequence unlikely.

But an interrupted rename can also leave two copies when the editor goes away. A better message helps only while I'm
still there to act on it. And a shortcut can start work before I discover which copy it used.

The helm already changes templates and shortcuts together in a database transaction for agent edits. A rename needs its
own operation, but it can replace the editor's four-step procedure and its new rules for remembering which copy belongs
to an unfinished rename. That's a reasonable trade even at low failure rates.

#### What the user would still run into

An interrupted connection may delay confirmation until the list refreshes. Older leftover copies still need manual
cleanup because Farhelm lacks reliable evidence that they were abandoned.

#### Doubts

None.

#### What changed

A persuaded me that the third-name case alone wouldn't justify much new machinery. I still favor C because it removes
machinery needed for every rename and covers interruptions beyond that case. I wouldn't retain a compatibility fallback
for a separately updated helm. The desktop app embeds its helm.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I rename a template from `old` to `new`, and the rename fails halfway. Looking at the error, I decide I would rather
call it `other` anyway, change the name to `other`, and press **Save**. That succeeds and looks completely clean. Later,
I press my quick-launch shortcut or number key expecting `other`, and Farhelm launches a surprise leftover copy named
`new` instead. Now I have to hunt down `new`, delete it, and reassign my shortcuts by hand.

#### Decision

Make template renames atomic on the helm so saving a renamed template creates the new name, moves its quick-launch mark
and number shortcut, and removes the old name in one step—never leaving a half-renamed copy or stolen shortcut behind.

#### Why

Today a rename is four separate client requests (`PUT` new, move mark, move keys, `DELETE` old). Patching the third-name
case on the client (Option B) would turn that into an even more tangled multi-step client sequence that can itself fail
partway and still leaves leftovers if the user closes the editor or restarts the app (violating Principles #7 and #13).
On the helm, `launch_templates` and `preferences` already live in the same SQLite database, and
`HelmStore::put_launch_template_with_bindings_if` already updates templates and shortcut bindings in one transaction.
Adding a single atomic rename route fixes Q4 and Q5 at the root cause while actually reducing complexity by deleting the
client's four-step `Step` state machine and `stored_as` retry workaround.

#### What the user would still run into

- If the connection drops after sending the rename and before the reply arrives, Farhelm cannot know whether it finished
  until reconnected (necessary: network uncertainty, though the helm's own state is always clean—fully renamed or
  untouched).
- A newer desktop app connected to an older helm before the helm updates would get a refusal on rename until the helm is
  updated (avoidable by keeping the old four-step client fallback, which isn't worth preserving the fragile state
  machine; small because local helm updates with the app and temporary skew fails safely without half-saving).

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I rename a template while updating its working folder, and Save fails halfway. Instead of retrying, I pick a third name,
tweak another setting, and Save succeeds cleanly. The next day I press my number shortcut expecting my updated template,
and Farhelm silently launches the leftover copy with the old folder—and I may not notice until an agent has already done
work in the wrong place. The same leftover copy and moved shortcuts also happen if my connection drops or I close the
dialog after a mid-rename failure.

#### Decision

Make template renames a single atomic operation on the helm so saving a renamed template writes the new name, moves its
quick-launch mark and number shortcut, and deletes the old name together—or changes nothing if it fails.

#### Why

Member A's case for leaving this alone rests on mid-rename failures plus a mind-change being rare and a new helm
operation feeling heavy. Two facts outweigh that. First, changing your mind is not the only path: as Member A notes, a
dropped connection discards the open editor, and closing the dialog or quitting does too, stranding a duplicate copy and
moved shortcuts with no way for Save to resume. Second, `launch_templates` and `preferences` already share one SQLite
database on the helm, and `HelmStore::put_launch_template_with_bindings_if` already updates templates and bindings in
one transaction. Adding a single atomic rename route actually _reduces_ net complexity (Principle #7) by deleting the
client's four-step `Step` state machine and `stored_as` retry workaround.

#### What the user would still run into

- Existing half-finished renames from before this change still need manual cleanup (necessary: Farhelm cannot
  distinguish them from intentionally separate templates).
- A dropped connection after sending a rename leaves the outcome uncertain until reconnected (necessary: network
  uncertainty, though the helm's stored state is always clean).
- A newer app connected to an un-upgraded older helm would refuse renames cleanly until the helm updates (avoidable by
  keeping the four-step fallback, which isn't worth preserving; small during normal paired updates).

#### Doubts

None.

#### What changed

Held Option C (`confident`, `Limits: small`). Member A's rarity argument doesn't overcome the fact that connection drops
and closed dialogs strand the same duplicates, and that atomic rename deletes more client complexity than it adds on the
helm. Adopted Member B's necessary limit for pre-existing leftovers.

Option: C Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I rename a template and press **Save**. I get an error that mentions only the deletion, perhaps just "no template has
that name". I'd ask: did my rename work? Are my edits saved? The list may now show both names. I might try another name,
which leads straight into Q4's mess.

#### Decision

Say what happened and what to do. For example: "Saved under the new name, but couldn't delete the old template:
(reason). Press Save again to finish."

#### Why

The failure is rare, but the fix is one sentence. The other two steps that can fail already begin with "Saved under the
new name, but…", so this step is the odd one out. The advice is also true now, because this plan made pressing **Save**
again finish the rename.

The maintainer has already agreed that messages about failures should tell the truth and give advice that works. This
one leaves out the part I most need.

The message shouldn't claim that the old template was kept. Something else, such as an agent, may have deleted it in the
meantime, and that is one way to get this error. Pressing **Save** again works in that case too.

A one-step rename (C) would remove the message altogether, but it's too much work for a failure this rare.

#### What the user would still run into

A rename can still stop halfway and need another press of **Save**. Nothing fundamental requires that. Removing it would
take the one-step rename. It is small, because it's rare and the message now says what to do.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I press **Save** on a rename and get an error that mentions only a deletion. I want to know whether my rename happened.
Best of all would be never having to ask, because it either worked or it didn't.

#### Decision

Fix this with the one-step rename from Q4. If the rename is refused, the message says that nothing was changed and why,
and the editor keeps my edits so that I can try again.

#### Why

Once a rename is one step, there is no "saved but not deleted" state left to explain. Improving the sentence first would
be work on a message that is about to disappear.

If the one-step rename isn't going to be done soon, the sentence is worth changing by itself: "Saved under the new name,
but couldn't delete the old template: (reason). Press Save again to finish." It is tiny, and the other steps already
have messages like it. It shouldn't claim that the old template was kept, because something else may have deleted it
already.

#### What the user would still run into

If the connection drops during the rename, Farhelm can't say at that moment whether it worked. This is necessary,
because the answer never arrived. The list shows the result after reconnecting.

#### Doubts

If Q4 ends up as A or B, my answer here is B, with the sentence above. The misleading message shouldn't stay just
because the larger fix was turned down.

#### What changed

I moved from B to C because I changed my answer to Q4. My sentence helps only while the editor is still open, and it
can't help when a dropped connection closes the dialog. Member B's idea of interim wording is right if the larger fix
has to wait.

Option: C Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I rename `review` to `review-docs`. Save complains that the old template couldn't be removed. I don't know whether my
edits are safe, whether the shortcut moved, or whether another Save will overwrite something. I might close the editor
to inspect the list, losing the easiest way to recover.

#### Decision

Make the rename succeed or fail as a whole, together with Q4. Until that ships, tell me when the new name was saved,
explain what failed, and say that Save in this editor retries the rename.

#### Why

The current message omits the most useful fact. Farhelm knows the new copy was saved before it attempted deletion. It
already says so when moving a shortcut fails.

The interim wording should say “try again” rather than promise success. Another attempt writes the draft again and can
encounter the same refusal. If the old template has already disappeared, there may be nothing left to remove.

The maintainer previously dropped a narrower complaint about renaming a template that had already been deleted
elsewhere. Here the same uncertainty arises when a normal rename gets partway through, and the editor now offers a
recovery action worth explaining.

#### What the user would still run into

Until the rename is one operation, recovery depends on keeping that editor open. Q4 removes that restriction. If the app
loses contact before receiving the result, it may still need to refresh the template list to establish whether the
rename succeeded.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I press Save and get an error about deleting my old template. I'm trying to work out whether my changes survived and
whether I can safely press Save again. Opening the template list to check seems natural, but that can take away my
easiest way to finish the rename.

#### Decision

Eliminate the partial result through Q4's one-step rename. If the current behavior will ship before that change, explain
that the new name was saved, give the deletion error, and tell me that Save in this editor retries the rename.

#### Why

The brief wording fix is worthwhile on its own if users will encounter this behavior. Farhelm knows it saved the new
name and should tell me. It should say “try again” because the next attempt can also fail.

But this is one of several possible interruption points. A helpful sentence can't make the shortcut and template agree,
or let me resume the rename after reopening the app. Once a rename is a single operation, the ordinary failure message
can describe a much simpler outcome.

#### What the user would still run into

If the reply is lost, Farhelm may need to refresh the list before reporting which name was saved. It should acknowledge
that uncertainty. There is no reason to leave the template itself half renamed.

#### Doubts

None.

#### What changed

A's wording is a good inexpensive improvement for the current implementation. I'd use it if there's a gap before Q4
lands. I wouldn't make it the long-term answer because Q4 is worth doing independently.

Option: C Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I rename a template and hit **Save**. An error appears saying the old template couldn't be deleted. Nothing tells me
that the new copy was already created and saved, that my shortcuts already moved to it, or that pressing **Save** again
would finish the job. Believing the rename failed completely, I might close the editor—leaving a duplicate template with
my shortcuts—or try a different name and hit the trap in Q4.

#### Decision

Combine this with making template renames atomic on the helm (Q4), so a rename succeeds or fails as a single step and
never leaves a half-saved state that needs explaining.

#### Why

Under `messages-tell-the-truth`, leaving the current message alone (Option A) is wrong if the four-step rename stays,
because `Step::Delete` prints only the raw delete error and hides that the new template and shortcuts were already
written. Rewording the delete-step error (Option B) only describes a broken intermediate state that shouldn't exist.
Executing the rename in one SQLite transaction on the helm removes the half-saved state entirely, so any failure message
is automatically the whole truth: nothing changed. (If atomic rename were ever deferred, Option B would be needed as an
interim fix.)

#### What the user would still run into

- If the connection drops while the rename is in flight, Farhelm can only say the outcome is uncertain until reconnected
  (necessary: network uncertainty, though no half-renamed copy is ever left behind).
- A newer app talking to an older helm before the helm updates would refuse renames cleanly until upgraded (avoidable by
  keeping the multi-step fallback, which isn't worth keeping its failure modes; small during normal paired updates).

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I rename a template and press **Save**, and an error says only that the old template couldn't be deleted. Nothing tells
me that the new copy is already saved, that my shortcuts already moved to it, or that pressing **Save** again will
finish removing the old one. Thinking nothing changed, I might close the editor or switch to a third name and leave
behind a duplicate template holding my shortcuts.

#### Decision

Combine this with making template renames atomic on the helm (Q4), so a rename succeeds or fails as one step and never
leaves a half-saved state that needs explaining.

#### Why

Member A's one-sentence wording fix (Option B) is a sensible, tiny stopgap if atomic rename is deferred, and leaving the
current misleading message alone (Option A) breaks `messages-tell-the-truth`. However, rewording `Step::Delete` only
explains a broken intermediate state that should not exist. Making rename one SQLite transaction on the helm eliminates
the half-saved state altogether—along with the client's separate partial-failure error paths for `Step::Mark`,
`Step::Keys`, and `Step::Delete`—so any error message is automatically the whole truth: nothing changed.

#### What the user would still run into

- A dropped connection while the rename is in flight leaves the outcome uncertain until reconnected (necessary: network
  uncertainty, though no half-renamed copy is left behind).
- A newer app talking to an older helm before it updates would get a clean refusal on rename until upgraded (avoidable
  by keeping the multi-step fallback, which isn't worth keeping its failure modes; small during normal paired updates).

#### Doubts

None.

#### What changed

Held Option C (`confident`, `Limits: small`). Member A's wording fix is cheap, but solving the root cause with Q4
removes the partial-failure state and its client error branches entirely rather than patching over them.

Option: C Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I'm on Codex and have picked **Guarded** myself. I apply one template that sets Goose and **Approve**. The form
correctly shows **Approve**, but the line below says "Permissions switched to YOLO (this agent's default) because the
previous mode isn't available." I'd stop and check whether my agent is about to run without asking.

#### Decision

Fix this together with Q2: the line must match the final form after a single template too, not only after several.

#### Why

Q2 is framed around several templates and the red banner, but this needs only one ordinary template and shows no banner.
Farhelm switches the agent first and writes the message, then sets the template's permission and leaves the message
standing. Choosing a permission by hand clears that line, and templates are supposed to act like the same edits made by
hand.

It is older than this plan, and it happens only if the template doesn't also set a model, because that step replaces the
line. I found no entry for it in the review queue.

If Q2's follow-up compares the form before and after each time templates are applied, whether one or several, it covers
this at almost no extra cost. If Q2 is limited to several templates or to the banner, this would be missed.

Of the report's other leftovers, I'd leave two alone. An agent moving the ⚡ mark in the instant before I press Enter is
accepted by an existing rule. An Undo that can't even start is hard to reach.

#### What the user would still run into

None from this decision.

#### Doubts

I found this by reading the code and didn't run it. A test should confirm it first.

Option: B Confidence: confident Limits: none

### Q6: A, final answer

#### As the user

I'm on Codex and have picked **Guarded** myself. I apply one template that sets Goose and **Approve**. The form shows
**Approve**, but the line below says permissions switched to **YOLO**. I'd stop and check whether my agent is about to
run without asking.

#### Decision

Fix this as part of Q2, by stating that Q2's comparison runs after every template application, including a single
template. Nothing else needs a follow-up.

#### Why

Q2 as settled compares the form before and after, which fixes this only if it isn't limited to several templates. It
needs a sentence in Q2's scope and a test, not separate work.

I'd leave both of B's items:

- **Enter on the Quick launch row.** The mark would have to move in the instant between my last look at the row and my
  key press. The maintainer has accepted that window as a general rule. An agent also can't normally move the mark
  unprompted, because its template changes go through an approval card. The realistic case, a mark that moves while the
  row is on screen, is already fixed.
- **An Undo that can't start.** The dialog allows one write at a time, and a lost connection closes it. The user would
  hardly ever be there to read the message.

#### What the user would still run into

In that instant before Enter, the row could start a template whose name I hadn't seen yet. Nothing fundamental requires
this. Removing it would take the check Farhelm already uses elsewhere for whether something was on screen before a
press. A typical user won't meet it.

#### Doubts

I found the single-template case by reading the code, and nobody has run it. The more recent decision on stray clicks
and keys leans towards B on the Enter case, so adding that guard would be reasonable if someone is already working on
that row.

#### What changed

My answer is the same, but I now see it as part of Q2 and not as separate work. B's Enter case is real in the code, but
too unlikely for me to ask for a follow-up. I agree with C about Undo.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I arrow down to “Quick launch: Build” and press Enter. If the quick-launch mark changes while I'm doing that, I want
Build or a chance to reconsider. Starting a different template could send an agent to another host with different
permissions.

I'd also want to know immediately if I press Undo on a deleted template and Farhelm can't even begin restoring it.

#### Decision

Protect Enter on the Quick launch row against a replacement name that hasn't appeared on screen yet. Also report a
restore that couldn't start while the Templates dialog is still usable.

#### Why

The landed change handles a mark moving after the row was drawn. But the switcher replaces its remembered target on
every draw, and Farhelm's UI framework can draw specifically to dispatch a key before showing that frame. The existing
test covers a click before redraw.

The older rule accepts that brief timing window. The maintainer's more recent decision to fix stray input, including
this very row, and the consequence of starting another session persuade me to close it here. Farhelm already has a
reusable way to check whether an action was shown before a press.

Undo now exposes a refusal returned by the helm, but some failures to start still return silently. Reporting those where
the dialog remains available is cheap. I found no reason to reopen the other landed fixes or duplicate the separate
findings already queued.

#### What the user would still run into

If the target changes just as I press Enter, I may have to press again once I see it. Keeping the previous visible
target available could avoid that extra press, but this requires a simultaneous shortcut change and keypress.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I apply one template that chooses Goose and Approve. The form shows Approve, but underneath it says permissions switched
to YOLO. I'd hesitate to launch.

Separately, I arrow down to “Quick launch: Build” and press Enter. If the mark moves just then, I don't want a different
setup to start before I've even seen its name.

#### Decision

Include single templates in Q2's notice fix. Also protect Enter on the Quick launch row against launching a replacement
name that hasn't appeared on screen. Leave the remaining Undo case alone.

#### Why

A's example checks out. Switching agents produces the notice before the same template sets Approve, and that permission
edit leaves the notice standing. Q2 should compare the forms on every application, regardless of template count or
banner visibility.

The quick switcher remembers the last name drawn. Farhelm can redraw specifically to dispatch a key before displaying
the result. The older timing exception permits this, but the maintainer subsequently agreed to fix stray input affecting
this very row. Starting the wrong session can have lasting effects, and the app already has a reusable way to
distinguish drawn actions from displayed ones.

#### What the user would still run into

An Enter coinciding with a changed target might need repeating. Remembering the previous displayed target could avoid
that extra press. The timing requires another writer to move the mark precisely as I launch.

#### Doubts

None.

#### What changed

I adopt A's single-template example. I withdraw my Undo recommendation because the dialog serializes writes, valid
stored templates can be sent, and the missing operation store accompanies an inert window. I can't establish a realistic
remaining failure in a usable dialog. I retain the Enter fix because the existing exception permits the surprise without
making it necessary.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

After the fixes in this plan—home-folder templates replacing a chosen repository, stacked-template permission warnings,
fresh checkout numbering for a new base name, exact Tab-completed names, resumable renames, visible Undo errors,
accurate shortcut help, ignored held Enter, faithful Quick launch rows, and accurate global post-clone messages—the
remaining visible rough edges are the ones already raised in Q1–Q5.

#### Decision

Nothing else needs a follow-up beyond Q1–Q5.

#### Why

Reviewing all eight landed commits (#6292–#6299) and the report's remaining notes turned up no other issue worth
separate work. The home-folder fix (#6292), exact Tab-completed names (#6295), dialog help and held-Enter fixes (#6297),
Quick launch row target latching (#6298), and global post-clone wording (#6299) match their requirements and tests. The
two small leftovers in the report don't warrant follow-ups: failing to start an Undo write in `templates/dialog.rs` is
practically unreachable because the dialog's busy lock already serializes writes, and pressing Enter on the switcher's
Quick launch row already reads the last-drawn name just like a click, leaving only the sub-second frame window accepted
across the app. The remaining CLI-vs-app naming mismatch for checkout settings is already queued in
`review_feedback_queue/` for ordinary triage. One narrow edge case in #6293—a sequence switching agents and then
switching to the Command tab can still raise an Agent-tab escalation banner—disappears naturally when Q1 compares
against the final draft.

#### What the user would still run into

None beyond Q1–Q5 and the already-queued checkout CLI wording finding.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q6: C, final answer

#### As the user

Three real gaps remain beyond Q1–Q5:

1. I am on Codex in **Guarded** mode and apply a _single_ template that sets Goose and **Approve**. The form shows
   **Approve**, yet the notice below still says permissions switched to **YOLO** because the previous mode isn't
   available—making me stop and check whether my agent is about to run unguarded.
2. In the quick switcher, I arrow down to "Quick launch: Build" and press Enter right as an agent moves the quick-launch
   mark to another template; Farhelm can launch the replacement template before I ever see its name on screen.
3. If I press Undo after deleting a template and Farhelm cannot even start restoring it while the Templates dialog is
   still open, the status line goes blank and nothing happens.

#### Decision

Fold the single-template notice bug into Q2's before-and-after notice fix so it runs for every template application
(single or stacked), guard Enter on the switcher's Quick launch row so it never starts a replacement name that has not
appeared on screen yet, and report a template Undo that fails to start.

#### Why

Checking the code confirms all three. In `templates/apply.rs`, `choose_harness` writes the YOLO notice and
`choose_permissions` never clears it, so a single Goose+Approve template (without a model) leaves a false YOLO warning;
running Q2's net notice check on every `apply()` call fixes this at zero extra cost. In `quick_switcher.rs`, GPUI
re-renders a dirty window before dispatching a queued key (`prompt.rs`), overwriting `self.quick_name` before the
replacement frame is presented; reusing Farhelm's existing `ActionFrame` (~10 lines) closes this, matching the
maintainer's `stray-clicks-and-keys` principle. Finally, `templates/dialog.rs::restore` clears the status line before
returning silently if `operations.start` returns `Err(NotStarted::Busy(_))` or `save_command` returns `None`; reporting
it with `NotStarted::BUSY_REASON` is ~6 lines (Principles #5 and #8).

#### What the user would still run into

If the quick-launch mark changes right as you press Enter on the Quick launch row, the press is ignored until the new
name appears on screen, requiring a second Enter (avoidable by keeping the prior visible target actionable across the
redraw, which adds state for a simultaneous change; small and matches every other `ActionFrame` guard).

#### Doubts

None.

#### What changed

Changed from Option A to Option B (`confident`, `Limits: small`). I had missed Member A's single-template notice bug
(which happens in ordinary single-template use) and had misread GPUI's pre-dispatch redraw behavior that Member B caught
on Quick launch Enter; checking `prompt.rs` and `quick_switcher.rs` confirmed both, and the Undo start-failure message
is a tiny, clean fix.

Option: B Confidence: confident Limits: small
