# Follow-ups after launcher status, wake protection, and local host naming fixes

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of launcher-environments-explain
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work fixed several rough edges across the session launcher and related screens. It made failed saves of "don't
ask again" permission settings report their error even when editing the form closed the question, removed a stray
invisible keyboard focus stop after cancelling a sandbox creation prompt, ignored **Reset choices**, **Undo**, and
**Save as template** while a setting save is still running, named the actual action button in retry messages, stopped
hidden build animations, and added an ellipsis to shortened progress indicators. It also required inline question
buttons in scrolling dialogs to be fully visible before accepting keyboard answers (**Cancel** excepted), made a held
Escape key close only an open launcher list or slash menu without throwing away your draft, stopped **Restart with** and
**Replace with** from waking a sandbox or container that the launcher still showed as connected (so both **Restart
with** and **Replace with** now display and wrap the host's status), showed a recipe's full text and sandbox size on
hover over a closed Recipe picker, made container recipe notes distinguish checking, unavailable, and failed build
status, marked edited command wrapper prefixes and custom permission flags as Changed in **Restart with**, and showed
your own computer as "Local (this machine)" in five more places. Five follow-up questions came out of reviewing these
changes:

1. **New and Clone can still wake a sleeping sandbox unseen:** **Restart with** and **Replace with** now update the
   screen first if a cloud sandbox or container went to sleep after the launcher last showed it connected, so one press
   never wakes a sleeping sandbox unseen and starts billable cloud charges. **New** and **Clone** do not consistently
   have that protection: whenever you edited the folder away from the automatic default or chose a managed checkout,
   pressing **Launch** wakes a newly sleeping sandbox immediately, and if the sandbox falls asleep while your mouse
   button is held down on **Launch**, releasing the click wakes it too. Should Farhelm leave **New** and **Clone** as
   they are, or extend the same check—making sure the sleeping state was already on screen before you pressed—to them?
2. **Long host names in New and Clone's Host picker can cut off "(Suspended)" or "(Stopped)":** **Restart with** and
   **Replace with** both wrap their Host field so a status like "(Suspended)" or "(Stopped)" stays visible. **New** and
   **Clone** still use a single-line Host dropdown button, where a long host name or generated sandbox name can visually
   cut off the trailing status suffix (hovering and screen readers still show the full text). Should Farhelm leave the
   Host picker single-line, or keep the host's status visibly shown in **New** and **Clone** as well?
3. **Container recipe note can still say "Ready on" a host after its base changes to sandbox-only:** If a container
   recipe was already built on a host and its base was later changed to one that works only for Tensorlake sandboxes,
   the launcher note can still say "Ready on" that host—even though pressing **Launch** refuses with the right
   explanation. Should Farhelm leave the note as it is, or check whether the recipe's current base supports containers
   before promising it is ready or will build on first launch?
4. **Approval cards and the Trash dialog still call this computer "this machine" instead of "Local (this machine)":**
   Five more places now call your own computer "Local (this machine)" (or your alias), while approval cards, the Trash
   dialog, and the cleanup notifications leading to Trash still call it "this machine". Those places are already tracked
   separately. Should Farhelm leave them as "this machine" for good, let them wait to be scheduled separately, or
   schedule the naming fix now?
5. **Anything else needed after these launcher and naming fixes:** Beyond items 1 through 4, does anything else in these
   changes need a fix, follow-up, or decision?

## As the user

1. I open **New** or **Clone** to start an agent on a running cloud sandbox, edit the working folder (or pick a managed
   checkout), and press Enter or click **Launch**. Just before my press—or while my mouse button is held down on
   **Launch**—the sandbox goes to sleep from idleness. The launcher still showed it connected, yet Farhelm wakes it
   anyway and starts cloud charges without giving me a chance to see it had gone to sleep or pick another host. Changing
   the folder should not remove the wake protection I already get in **Restart with** and **Replace with**.
2. I open **New** or **Clone** with a cloud sandbox selected that went to sleep earlier. Its name is long enough—even a
   Farhelm-generated sandbox name—that the single-line Host dropdown cuts off the text mid-name and hides "(Suspended)"
   behind an ellipsis. Working from the keyboard, I never hover over a field I already chose. The main button still just
   reads **Launch**, so I press Enter expecting an immediate start and instead wake a billed sandbox without ever seeing
   it was asleep.
3. I previously built a container recipe on a host, then edited that recipe to use a base that works only for Tensorlake
   sandboxes. Later I open **New** container (or clone an older container session) with that recipe still chosen. The
   launcher note under Container host says "Ready on" my host. I finish setting up the form and press **Launch**, only
   to be refused because the base cannot run as a container—leaving me wondering whether my recipe edit failed to save
   or whether the launcher is looking at an older copy.
4. Everywhere in the sidebar, launcher, and quick switcher, Farhelm calls my own computer "Local (this machine)" (or my
   alias). Yet when a local agent offers to always allow requests from "this machine", or when an agent running on a
   remote server asks for approval to act "on this machine" after I asked it to work on that remote server, the approval
   card says "this machine" instead of "Local (this machine)". Later, a cleanup notification and the Trash dialog say
   "Delete all on this machine". With several remote hosts connected, approval cards and Trash are the exact moments I
   need to recognize my own computer immediately.
5. I open **Restart with** (or any other launcher mode) on a running cloud sandbox, scroll down to More options to
   adjust settings, and step away for a bit. While I am gone, the sandbox goes to sleep. When I come back, the Host
   field has scrolled off the top of the form, while the pinned **Restart** or **Launch** button is still right in front
   of me looking unchanged. I press it and start paying again without seeing anything on screen that told me the sandbox
   was asleep. Separately, I pick a sandbox recipe that has a long name and no optional descriptive label; the closed
   Recipe picker cuts off its CPU and memory size, and hovering gives me only generic help instead of the recipe's full
   name and size.

## Decision

1. **New and Clone can still wake a sleeping sandbox unseen — confident:** Schedule a small follow-up extending the same
   wake protection to **New** and **Clone**, covering clicks, held clicks, and Enter regardless of whether the folder
   was edited or a managed checkout is selected. Whenever a host goes to sleep after the launcher last showed it awake,
   the press keeps your draft open, updates the screen to show the sleeping state, and waits for a fresh press before
   waking it—including when pressing Enter on a recent repository setup (while keeping that shortcut's one-press launch
   working when the host is awake), and leaving fresh sandbox creation from a recipe under its own confirmation rules.
   Leaving **New** and **Clone** unguarded was turned down because waking a cloud sandbox starts real billing, the check
   is already nearly uniform across modes, and silently losing protection just because you typed a folder is
   unpredictable. Adding a forced pause before every wake after "(Suspended)" appears was also turned down because
   pausing intentional wakes would bother users more than it helps.
   - _Limits:_ When a host goes to sleep right as you press **Launch**, the first press only updates the screen and you
     must press **Launch** a second time to wake it; this is necessary so Farhelm never resumes a sandbox without
     showing that it is asleep first (an already visible sleeping host still wakes in one press). If "(Suspended)"
     appears a split second before you press, that press still wakes the host (avoidable only by adding a pause before
     every wake; small). The main button still reads **Launch** rather than changing to **Wake and launch** on a
     sleeping host (avoidable, and small once the host status and the pinned wake notice from item 5 are visible).
2. **Long host names in New and Clone's Host picker can cut off "(Suspended)" or "(Stopped)" — confident:** Schedule a
   follow-up (paired with item 1) so the closed Host picker in **New** and **Clone** keeps a host's "(Suspended)",
   "(Stopped)", or other status visibly shown instead of cutting it off behind a long name. The council favors letting
   the Host button wrap onto a second line—matching **Restart with** and **Replace with**—over shortening only the host
   name before a fixed status suffix, because wrapping preserves the full name when similar generated sandbox names
   share a long prefix and still fits longer statuses like "Unreachable, retrying". Leaving the single-line cutoff as it
   is was turned down because keyboard users do not hover over a field they already checked, and without a visible
   status suffix, item 1's blocked first press makes **Launch** look broken.
   - _Limits:_ Letting the closed Host picker wrap makes the Host row slightly taller when a host with a long name is
     asleep or unreachable, shifting the form below it slightly (avoidable by truncating only the host name before a
     fixed status suffix instead, which carries its own small tradeoff of making similar long-named hosts look alike
     until hovered or opened; either way the inconvenience is small, and **Restart with** and **Replace with** already
     wrap). Scrolling the Host field out of view is a separate gap addressed in item 5.
3. **Container recipe note can still say "Ready on" a host after its base changes to sandbox-only — confident:**
   Schedule a small follow-up so the launcher's container-recipe note checks whether the recipe's current base supports
   containers before showing "Ready on", "Builds on first launch here", or an older build failure, reporting instead
   that the base cannot run as a container in the same words **Launch** and Settings already use—while keeping an active
   image build or status check and unusable-host messages ahead of it, and retaining existing built image history for
   inspection and cleanup. Leaving the note as it is was turned down because promising "Ready on" and then refusing on
   **Launch** directly contradicts what Farhelm just told you, and the correction is tiny. Deleting the stored
   built-image record when the base changes was turned down because the old image still exists on the host and must
   remain visible for cleanup.
   - _Limits:_ The recipe itself still cannot run as a container until you choose another recipe or change its base
     (necessary). Right after you edit a recipe's base, the note can briefly lag while the recipe change and the host's
     build status refresh separately, whereas pressing **Launch** always checks the current recipe (necessary given
     separate updates). No avoidable limits remain.
4. **Approval cards and the Trash dialog still call this computer "this machine" instead of "Local (this machine)" —
   confident:** Schedule the naming fix now for approval cards, the Trash dialog, and the Notifications panel together
   so all three show "Local (this machine)" or your chosen alias—identifying the local host by its actual host identity
   rather than by matching the text "this machine", so a remote host that you legitimately named "this machine" keeps
   its real name untouched. Leaving them as "this machine" for good was turned down because calling one computer two
   names hurts clarity at the exact moments it matters most, especially when an agent on a remote server asks to act "on
   this machine". Waiting to schedule these separately was also turned down because the naming principle is already
   settled, the scope is already clear, and waiting only delays fixing the highest-stakes remaining places. Changing the
   host name that agents and scripts receive in their own host list and agent instructions was left out of this fix so
   command arguments do not break; that agent-facing clarification stays tracked separately.
   - _Limits:_ Agents themselves still see and may repeat the phrase "this machine" in their own replies until the
     separate agent-facing instructions and host-listing explanation are updated (avoidable by updating those
     agent-facing descriptions, and small once approval cards clearly say "Local (this machine)" before you approve
     anything). An older helm that only sends a target host's name rather than identifying whether it is local may still
     fall back to the original wording on approval targets until updated (necessary for older versions, and small
     because the original wording remains understandable).
5. **Anything else needed after these launcher and naming fixes — confident:** Add two small launcher fixes to the
   follow-up: (a) show a concise wake notice beside the pinned main action button whenever pressing it will wake a
   sleeping host across all four launcher modes so scrolling down to More options cannot hide that a press will wake a
   billed host; and (b) show the full name and CPU/memory size on hover for every sandbox recipe with a size, even when
   the recipe has no optional descriptive label. Leaving the launcher without a pinned wake notice was turned down
   because scrolling the Host field out of view defeats items 1 and 2 with no split-second timing required—the launcher
   already keeps other warnings beside the pinned button for this exact reason. Shortening the button's own label to
   squeeze the notice inside the button was turned down because it would obscure what the button does. No other
   follow-ups are needed beyond items 1 through 5: a tiny missing pair of quotation marks around a button name in one
   **Restart with** save message does not warrant a separate follow-up.
   - _Limits:_ The wake notice uses a small amount of space beside the pinned button while a host is asleep (avoidable
     only by hiding it, which reintroduces blind wakes; small). Keyboard users who never hover still have to open the
     Recipe dropdown or read the sandbox creation prompt to see a cut-off sandbox size (avoidable by reserving permanent
     space for the size inside the closed picker at the cost of less room for the name; small). In one **Restart with**
     status line after saving settings while the agent is actively working, the button name "Stop and restart" still
     appears without quotation marks (avoidable, very small).

## Why

1. **Unseen wakes in New and Clone (Q1):** Waking a sleeping cloud sandbox starts real billing and breaks Farhelm's
   promise never to resume a sandbox on its own (`R-XRNS6`, `R-4TF9J`). Under the maintainer's 2026-12-24 stray-input
   principle, timing races are fixed unless both harm is tiny and complexity is high. Complexity here is tiny:
   `crates/gui/farhelm-gui/src/launcher/view.rs` already records `wake_frame` on every draw for all four modes, and the
   Launch button's `on_click` already computes `saw_wake` via `wake_action.shown_before_press(cx)`—it simply ignores
   `saw_wake` in the `New`/`Clone` branch. Meanwhile `default_folder_target` / `accepts_default_folder` drops out as
   soon as the user edits the folder or chooses a managed checkout, leaving Enter and clicks unguarded. Applying one
   seen-before-press check across every mode fixes the pattern cleanly (keeping Enter on a recent repository setup
   working, and widening `R-XRNS6` beyond Restart with and session-retiring launches).
2. **Truncated host status in New and Clone's Host picker (Q2):** Without a visible status suffix, Q1's guard fails for
   sighted keyboard users: for an ordinary folder launch in New or Clone, the button always reads "Launch" and no status
   note mentions sleep, so the Host field is the only cue on screen, and a blocked first press looks like a broken
   button if "(Suspended)" is clipped off. Because `ADDRESS_HOST_WIDTH` is 188 pixels (roughly 120–130 pixels after
   padding, icon, and chevron—about 20 characters, while ` (Suspended)` takes about 12), even ordinary or generated
   sandbox names push the status past `host_picker.rs`'s single-line `.truncate()` container. Letting the closed Host
   button wrap—as Restart with and Replace with already do—preserves the distinguishing end of similar generated names
   and accommodates longer statuses like "Unreachable, retrying". Q1 and Q2 should ship together.
3. **Stale "Ready on" note for incompatible container recipe bases (Q3):** Although rare and harmless (Launch still
   refuses accurately), promising "Ready on" and then refusing violates the maintainer's 2026-12-24 principle that every
   untrue message gets the smallest correction that makes it true. In `crates/farhelm-helm/src/environment/build.rs`,
   `place_view` intentionally leaves `ready: true` and `reason: None` on retained image history after a base switch so
   old images stay visible for cleanup. `settings/recipes/places.rs` already checks `base.supports(kind)` and shows
   `provider.recipe_base_unsupported()` ahead of `place.ready` or `not_built`.
   `crates/gui/farhelm-gui/src/launcher/view/placement.rs` (`place_note_words`) omits that check, letting an
   incompatible base falsely display "Ready on", "Builds on first launch here", or a stale build failure. Adding the
   same check there—after active in-progress work and unusable-host checks per `R-2D97P`—is a tiny addition to the Q1/Q2
   follow-up.
4. **Local host naming in approval cards, Trash, and Notifications (Q4):** The maintainer already settled the principle
   of not calling one computer two names on 2026-12-24, and updating five surfaces in `#6599` makes the remaining three
   stand out more. Approval cards are the highest-stakes surface for host clarity: when a remote agent asks to act "on
   this machine", confusing the user's desktop with the remote server can cause an unintended approval. Trash
   (`crates/gui/farhelm-gui/src/trash.rs`) and the Notifications panel (`rail_notices.rs`) already have the host entry
   and can use `identity::display_name` directly so a cleanup notice matches the Trash dialog it opens. Approval cards
   (`approvals/model.rs`, `approvals/region.rs`) need extra care because while the requesting host carries `host_id`,
   target host names inside requested actions currently arrive as text only, and a remote host can legitimately be named
   `"this machine"` once the local host has an alias. Identifying local targets via host identity (having the helm mark
   whether a target host is local or comparing against the known local host identity rather than blind string
   replacement) keeps remote hosts safe, and scheduling this now closes both
   `review_feedback_queue/approval-cards-name-local-host-differently.md` and
   `review_feedback_queue/trash-names-local-host-differently.md` without duplicate tracking while leaving the
   agent-facing host listing and manual in `review_feedback_queue/this-machine-misleads-remote-agents.md` (narrowed to
   its agent-facing portion) so agent command arguments stay intact.
5. **Pinned wake notice and unlabeled sandbox recipe hover help (Q5):** Two real user-visible gaps in this plan's exact
   features surfaced on code inspection. First, in `crates/gui/farhelm-gui/src/launcher/view.rs`, `launcher-body`
   scrolls independently of the pinned footer, while `wake_frame` records presentation of the launcher as a whole
   without checking whether the Host field is scrolled into view. Unlike Replace with and working-agent Restart warnings
   (`source_warning_line`), waking a sleeping host has no pinned footer notice (its accessible name carries the host
   state, which sighted users do not see), so scrolling down to More options lets a user wake a billed sandbox unseen
   even after Q1 and Q2 land, with no timing race required. Adding a concise wake notice beside the pinned main action
   button across all four modes closes that gap without adding an extra press. Second, `recipe_choice_help`
   (`environment_ui.rs:2019`) falls back to generic text whenever `recipe.label.is_none() && refusal.is_none()`. Because
   recipe names can be up to 32 characters (`RECIPE_NAME_CAP`), an unlabeled sandbox recipe plus its CPU/memory size can
   exceed the narrow two-column width (~326 px), leaving `#6596`'s hover-help fix incomplete; checking whether the
   choice carries a size is a one-line fix. The rest of the nine commits (`#6591`–`#6599`) need nothing further: the
   held-Escape trim passed re-verification, `R-B6QNX` and `R-2D97P` alignments are sound, the unrelated supervisor flake
   (`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) is already logged in `FLAKES.md` and
   `TODO.md`, the unquoted `"Stop and restart"` in `hook_saved` is too minor for a follow-up, and the changes are not
   Mac-specific (desktop tests already passed on macOS).

## Where the members differed

- **Q1 (confident, unanimous from round 1):** All three members chose Option B confidently in round 1 with no debate
  needed, agreeing that extending `saw_wake` across New and Clone (clicks, held clicks, and Enter regardless of folder
  edits or managed checkouts, while keeping Enter on a recent repository setup working) is cheap and closes a real
  billing surprise.
- **Q2 (confident, unanimous from round 1):** All three members chose Option B confidently in round 1 with no debate
  needed, agreeing that New and Clone's closed Host picker must keep "(Suspended)" and "(Stopped)" visible and should
  ship alongside Q1; Members A and B preferred letting the button wrap (matching Restart with and Replace with) while
  Member C noted either wrapping or name-only truncation would work.
- **Q3 (confident, unanimous from round 1):** All three members chose Option B confidently in round 1 with no debate
  needed, agreeing that `place_note_words` should check base compatibility before showing "Ready on" or "Builds on first
  launch here" (while keeping retained image history for cleanup and preserving running-work priority).
- **Q4 (confident, unanimous in round 2 after 2–1 in round 1):** In round 1, Members A and B chose Option C confidently
  (schedule the naming fix now for approval cards, Trash, and the notifications panel `rail_notices.rs`, closing both
  queue entries while keeping remote hosts named `"this machine"` safe via host identity), whereas Member C chose Option
  B confidently (leave both in ordinary triage to batch with `rail_notices.rs` and
  `this-machine-misleads-remote-agents.md` and avoid piecemeal approval-card protocol changes). In round 2, Member C
  moved to Option C confidently, convinced that the maintainer's 2026-12-24 principle already settles the question, the
  existing queue entries define the scope cleanly without duplicate tracking, and remote-agent approval ambiguity makes
  approval cards the highest-stakes surface to fix now. The best argument against Option C is that approval target
  identity spans the helm and GUI, so letting ordinary queue triage schedule it would cost only time—though approval
  cards can still be split off from Trash and Notifications if target identity proves more involved than expected.
- **Q5 (confident, unanimous in round 2 after 2–1 in round 1):** In round 1, Members A and C chose Option A confidently
  (nothing further beyond Q1–Q4, with A folding `rail_notices.rs` into Q4 and C noting two tiny rough edges not worth a
  follow-up), while Member B chose Option B confidently, surfacing two launcher gaps: a scrolled-off Host field lets a
  user wake a sleeping sandbox unseen via the pinned footer button even after Q1 and Q2, and `recipe_choice_help` omits
  full name and size hover help for unlabeled sandbox recipes. In round 2, both A and C verified both findings in
  `launcher/view.rs` and `environment_ui.rs` and moved to Option B confidently, agreeing to add the pinned wake notice
  (all four modes) and unlabeled sandbox recipe hover help to the follow-up. The best argument against Option B is that
  the wake notice uses a small amount of pinned footer space while a host is asleep and unlabeled recipe truncation only
  occurs with long names in narrow windows.

## Members' answers

### Q1: A, first answer

#### As the user

I open New, pick my sandbox, type a folder and press Launch. In that instant the sandbox falls asleep from idleness. The
launcher still showed it awake, but my press wakes it and charges start. I'd rarely notice, and I'd often have woken it
anyway to get my session. Sometimes I'd have picked another host. I'd expect New to behave like Restart with.

#### Decision

Extend the check to New and Clone. If the launcher showed the host awake and it has since fallen asleep, the press only
updates the screen. The next press wakes it.

#### Why

- **The harm is small.** The timing is rare and the cost is probably little, so this isn't urgent.
- **The fix is also small.** The launcher already works out, for every click, whether the sleeping state was on screen.
  New and Clone ignore the answer.
- **Today's behavior can't be guessed.** With the automatic folder, Enter is already protected. Typing another folder
  removes that protection.
- **Precedent.** On stray input, the maintainer said the only reason not to fix is tiny consequences combined with a ton
  of complexity. The complexity is missing here.

One case needs care: Enter on a recent setup can change the host and launch in one press. That deliberate choice must
keep working. The written rule names only Restart with and launches that retire a session, so it needs widening.

#### What the user would still run into

- One press seems to do nothing except show "(Suspended)". This is small, provided Q2 keeps that word visible.
- If "(Suspended)" appears a split second before I press, the press still wakes the host. Preventing that needs a pause
  before every such launch, which would bother people more. Small.

#### Doubts

I read the code and didn't reproduce the problem.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I open New on a sandbox that's already running, change the folder and finish writing my prompt. The sandbox goes to
sleep just as I press Enter. Farhelm starts it again and I start paying for it without ever seeing that it had stopped.

I'd expect the chance to reconsider. Changing the folder shouldn't affect whether I get that chance.

#### Decision

Extend the wake check to New and Clone. If waking the host became necessary after the user began pressing Launch, keep
the draft open, show what changed and wait for a fresh press.

#### Why

The timing is unlikely, but suspending the sandbox again doesn't undo the charges. The maintainer has already agreed
that an ordinary click should be safe even when something changes halfway through it.

The launcher already records whether a press would wake the host. New and Clone ignore that information on clicks and
depend on an unrelated folder check for keyboard presses. Use the same protection throughout, including Enter on a
recent repository setup, which has its own launch path.

This concerns launching on an existing host. Creating a fresh sandbox from a recipe has its own confirmation rules.

#### What the user would still run into

A launch coinciding with suspension takes another press. That's necessary because Farhelm can't know whether the user
would have agreed to resume the host. An already visible sleeping host should still take one press.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I open New or Clone to start an agent on a cloud sandbox, pick my working folder or a managed checkout, and press Enter
or click Launch while the sandbox still looks connected. If it auto-suspended a moment earlier or while my mouse button
was down, Farhelm wakes it anyway and starts cloud billing I never saw or approved. I expect Farhelm to update the
screen first so I see it is asleep before choosing to wake it.

#### Decision

Plan a small follow-up extending the seen-before-press wake check to New and Clone, covering clicks, held clicks, and
Enter regardless of whether the folder was edited or a managed checkout is selected.

#### Why

Waking a sleeping cloud sandbox starts real billing and breaks Farhelm's promise never to resume a sandbox on its own.
The maintainer's 2026-12-24 stray-input principle calls for fixing such races unless the harm is tiny and the complexity
is high.

Here the complexity is minimal. `launcher/view.rs` already captures `wake_frame` on every draw for all launcher modes,
and Launch's `on_click` already computes `saw_wake` but ignores it in the `New`/`Clone` branch. Meanwhile,
`default_folder_target` drops out as soon as the user edits the folder or chooses a managed checkout, leaving both Enter
and clicks completely unguarded. Using one wake check across every mode fixes the pattern cleanly and lets `R-XRNS6`
cover all launcher modes.

#### What the user would still run into

- If the sandbox falls asleep right as I press, the first press does nothing and I must press Launch again once the
  screen updates. This is necessary to show the sleeping state first.
- Even after the screen updates, a long host name in New or Clone still hides "(Suspended)" unless Q2 is also fixed, and
  the button still reads "Launch" rather than "Wake and launch". Keeping "Launch" is avoidable (changing the button
  label on sleeping hosts would remove it), but small once the host status is visible.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I open New with a sandbox chosen that went to sleep an hour ago. The Host field shows its name, then "(Susp…" or
nothing. I press Launch, expecting an immediate start, and instead wait for a wake that also starts charges. I work from
the keyboard, so I won't hover to check. This needs no unlucky timing: it happens every time that host is asleep.

#### Decision

Keep the host's state fully visible in New and Clone, with enough of the name to recognize the host. The simplest way is
to let the field grow to a second line, as Restart with now does.

#### Why

- **It's more common than the brief suggests.** The field is 188 pixels wide, including the icon and arrow. I estimate
  room for about 20 characters, and "(Suspended)" takes about 12 with its space. A name of 10 characters may already cut
  it.
- **Q1 depends on it.** After Q1, a press can be held back because the host fell asleep. If the word explaining that is
  cut off, Launch just looks broken.
- **Hovering isn't enough.** A state that decides whether I start paying should be readable without the mouse.

I prefer wrapping to shortening only the name. With the state kept whole, about eight characters of the name would
remain, and generated sandbox names look alike at the start. Longer states such as "Unreachable, retrying" would leave
no room at all.

This should ship together with Q1.

#### What the user would still run into

The field gets taller when a host with a longer name falls asleep, so the form can shift slightly. That is small, and
the same already happens in Restart with.

#### Doubts

The character counts are estimates from the field's dimensions, not measurements of a rendered window.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I choose a sandbox with a long name, then spend some time setting up the session. When I look back at Host, I see the
beginning of the name and an ellipsis. It looks exactly as it did while the sandbox was running.

I wouldn't think to hover over a field I had already checked. Using the keyboard, I might never touch the mouse.

#### Decision

Keep Suspended and Stopped visible in the closed Host picker. Let the name wrap when necessary, as it does in Restart
with and Replace with.

#### Why

The proposed wake check in Q1 establishes that Farhelm displayed an updated launcher before accepting the press. It
cannot establish that the words describing suspension fitted inside the field.

The picker currently shortens the entire name and status together. Even names Farhelm generates can consume the
available space. Users shouldn't need to discover that the missing end of a familiar name contains information that
changes what Launch does.

Wrapping also preserves the part of the name that distinguishes otherwise similar hosts. The existing held Host field
shows that the address can accommodate multiple lines.

#### What the user would still run into

A long name can make the address taller and leave slightly less room for other settings. Reserving space for the status
and shortening the name instead would avoid that, at the cost of making similar hosts harder to distinguish. The extra
height is a small inconvenience.

Scrolling the entire field away is a separate issue addressed in Q5.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I open New or Clone to launch a session on a cloud sandbox with a long or generated name. The Host field cuts the text
off mid-name, hiding "(Suspended)" completely. The Launch button still just says "Launch", and there is no warning line
for an ordinary folder launch. As a keyboard user who never hovers over the Host button, I press Enter and wake a billed
sandbox without ever seeing it was asleep.

#### Decision

Plan a small follow-up (paired with Q1) so the Host picker in New and Clone always keeps a host's "(Suspended)",
"(Stopped)", or other status suffix visibly on screen instead of cutting it off behind a long name.

#### Why

Option A assumes Q1 alone prevents unseen wakes, which is false for sighted users. For an ordinary folder launch in New
or Clone, the button always reads "Launch" and no status note says the host is asleep—the Host field's suffix is the
only visible cue. Because `ADDRESS_HOST_WIDTH` is 188 pixels (leaving roughly 120–130 pixels after padding, the host
icon, and the chevron), even ordinary sandbox names push "(Suspended)" out of view inside `host_picker.rs`'s single-line
`.truncate()` container.

PR 5 already let Restart with and Replace with wrap for this exact reason. Fixing New and Clone—either by truncating
only the host name before a fixed status suffix (wrapping if a long status needs it) or by letting the closed picker
button wrap—makes Q1's protection real for keyboard and mouse users alike.

#### What the user would still run into

- Truncating only the host name could make two hosts sharing a long prefix look alike until you hover or open the
  picker; wrapping avoids that at the cost of a taller address row on long names, as Restart with and Replace with
  already do. Either tradeoff is avoidable only by choosing the other, and small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I built a recipe as a container, then changed its base to one that only works for Tensorlake sandboxes. Later I open New
container, or clone an old container session, with that recipe still chosen. The note says "Ready on" my host. I press
Launch and am told the recipe's base can't run as a container. I lose a few seconds, but I was told two opposite things.

#### Decision

Make the note say that this recipe's base can't run as a container, in the same words Launch uses, instead of "Ready
on".

#### Why

- **It's rare and harmless.** Launch refuses correctly, nothing starts and nothing is lost. Alone, it wouldn't deserve a
  plan.
- **The correction is tiny.** The launcher already knows the recipe's base and already has the sentence. The note just
  doesn't ask.
- **Precedent.** The maintainer agreed that each untrue message gets the smallest correction that makes it true.

The fix belongs in the launcher's note, not in the stored build status. The old image does still exist, that record is
kept on purpose for cleanup, and a test expects it. The reason about the base should also come before "builds on first
launch" and before an old build failure, since neither matters if the recipe can't run there. Work that is running
should still come first, as the rule says today.

Do it as a small addition to the Q1 and Q2 follow-up.

#### What the user would still run into

None.

#### Doubts

If this had to be a separate project, leaving it would be reasonable.

Option: B Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I change a recipe to use a Tensorlake snapshot. Later I clone an older container session using that recipe. The launcher
says it's ready on my container host. I finish setting everything up, press Launch and learn that it can't run there.

I'd wonder whether I saved the wrong recipe or whether the launcher was using an older version.

#### Decision

When the current recipe cannot run in a container, say so in the container status note. Keep the existing image and its
build history available for inspection and cleanup.

#### Why

The earlier build really did succeed. What the user needs to know here is whether they can launch the selected recipe
now.

The helm intentionally retains old images after a change of base. Its readiness flag describes the image's preparation,
so it can remain true when the new base is incompatible. Settings already takes that distinction into account before
calling an image ready. The launcher has the same compatibility check available for its refusal.

Apply that check before promising either readiness or a build on first launch. Preserve the existing priority for
running work and an unusable host.

This is precisely the kind of misleading message the maintainer agreed to correct even when few people encounter it.

#### What the user would still run into

The recipe still can't run as a container. A Tensorlake-only base requires a different recipe or a change of base.
That's inherent in the choice of base. An ordinarily edited, compatible recipe can still use its previous image with the
existing warning.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I previously built a container recipe on a host, and later edited that recipe to use a Tensorlake-only base image. When
I open New container with that recipe (from an open launcher, a template, or a cloned session), the status note right
under Container host still says "Ready on" that host. I hit Launch expecting it to run, only to be refused because the
base cannot run as a container.

#### Decision

Plan a small follow-up so the launcher's container-recipe note checks whether the recipe's current base supports
containers before saying "Ready on" or "Builds on first launch here", matching how Settings → Recipes already reports an
incompatible base.

#### Why

This directly contradicts the maintainer's 2026-12-24 principle that every untrue message gets the smallest correction
that makes it true. In `crates/farhelm-helm/src/environment/build.rs`, `place_view` leaves `ready: true` and
`reason: None` on retained image history after a base switch so old images remain visible for cleanup.
`settings/recipes/places.rs` already works around this by checking `base.supports(kind)` and showing
`provider.recipe_base_unsupported()` before checking `place.ready` or `not_built`.

`launcher/view/placement.rs` (`place_note_words`) skips that check, so a retained row with an incompatible base falsely
prints either "Ready on" or "Builds on first launch here". Adding the same check in `place_note_words` is tiny,
consistent with Settings, and handles both built and unbuilt incompatible recipes.

#### What the user would still run into

- Because recipes and build statuses arrive separately from the helm, the note can still briefly lag between two updates
  right after a base edit before correcting itself, while Launch checks the live recipe. This is necessary given
  separate updates.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

An agent asks for permission, and the card says the request comes from "this machine". Elsewhere my computer is "Local
(this machine)". I'd understand it, but I'd be matching names while deciding whether to allow something. In Trash,
"Delete all on this machine" is also clear enough. It's a small annoyance, not a danger.

#### Decision

Use "Local (this machine)", or my alias, in approval cards and the Trash dialog too. Include the notifications panel,
which has the same problem and isn't in the question.

#### Why

- **It's already decided in substance.** Two names for one computer was an example in the question about untrue
  messages, and the maintainer chose to fix them all. Another triage round would ask the same thing again.
- **Fix the pattern.** Five places were just corrected, so the remaining ones now stand out more.
- **Trash and notifications are simple.** Both already have the full host entry, and the shared naming exists. A notice
  and the Trash dialog it opens should change together.

Approval cards need more care. The requesting host can be identified reliably, but hosts named inside the request arrive
only as text. A remote host may really be called "this machine", so the app must not translate that text blindly. The
queue entry describes safe ways to do this.

The follow-up should remove both queue entries.

#### What the user would still run into

Agents still get the name "this machine" from Farhelm, so an agent may use it in its replies. This is small, because the
words are clear there. Removing it would mean changing the name that agents and scripts already use.

#### Doubts

Leaving both for triage loses nothing except time. If approval cards turn out to need a larger change, they could be
split off.

Option: C Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

An agent on a remote server asks to start a session, and the card says "this machine". I had asked it to work "on this
machine", meaning the server, so I approve. Farhelm meant my own computer. "Local (this machine)" would have given me a
chance to notice. In Trash and notifications, the two names are only a small annoyance.

#### Decision

Schedule the naming fix now for approval cards, the Trash dialog and the notifications panel. Show "Local (this
machine)" or my alias, and leave a remote host's own name alone.

#### Why

- **Cards are where the name matters most.** I'm deciding what an agent may do and where.
- **The principle is settled.** The maintainer already chose to fix two names for one computer. Triage would ask that
  again.
- **It may need no protocol change.** Host names are unique and the app knows which name belongs to the local host. The
  queue entry already suggests comparing a card's target with that name, which also keeps a remote host called "this
  machine" safe.
- **There's no duplicate tracking.** The follow-up uses the two existing entries and closes them.

The related entry about remote agents misreading "this machine" should be narrowed, not closed. Its card part would be
fixed, while the list and manual that agents read stay open.

#### What the user would still run into

Agents still see and repeat "this machine", because scripts and agents use that name. This is small, since cards would
show the clearer name before I approve anything.

#### Doubts

Leaving this in triage would lose only time. If approval cards prove harder than expected, Trash and notifications can
go first.

#### What changed

I still choose C. Member C's concern about remote agents is real, and it made the case for acting now stronger: on a
card, the name can lead to a wrong approval. The council's earlier launcher decision avoided adding a duplicate
follow-up. This one would complete the existing entries.

Option: C Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I start a session on Local (this machine). Its agent asks me to always allow requests from “this machine”. Later I see
“Delete all on this machine” in Trash.

I'd probably understand both. But these are exactly the occasions when I'd want to recognize the computer immediately,
particularly with several remote hosts connected.

#### Decision

Finish the naming change in approval cards and Trash, including the cleanup notifications that lead to Trash. Use the
existing queue entries for the work and close them when it's done. Preserve aliases and remote hosts' actual names.

#### Why

The maintainer's earlier decision about misleading messages explicitly included giving one computer two names. These are
two more instances of that same problem, and the queue already describes them well enough to act on.

Trash and its notifications have the host information needed to use the shared display name. Approval cards need more
care. The requesting host has an identifier, but several target descriptions carry only a name. A remote host can
legitimately be called “this machine” after the local host gets an alias.

Where necessary, have the helm supply which host is local when it prepares the approval. Guessing from the words alone
would introduce a much worse problem.

#### What the user would still run into

An older helm that supplies only a name for an approval target may still show the original wording. Eliminating that
fallback requires upgrading the helm or independently establishing the target's identity. The original wording remains
understandable.

#### Doubts

Ordinary triage is defensible because approval targets require more work than the brief suggests. I favor scheduling it
because the maintainer has already settled the underlying naming question.

Option: C Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I'm working with an agent on a remote host. I ask it to start another session on this machine, meaning the remote host.
The approval card says “this machine” too. I might approve a launch on my desktop without realizing it.

Seeing “Local (this machine)” would give me a better chance of catching the mistake. I'd also recognize the same
computer when opening Trash from a cleanup notification.

#### Decision

Schedule the naming fix for approval cards, Trash and notifications together. Use “Local (this machine)” or the user's
alias wherever those surfaces identify the local computer.

#### Why

The maintainer already endorsed correcting two names for one computer. The existing queue entries supply the scope
without needing another round of triage.

Trash and notifications already know which host is local. For approval targets supplied only as names, have the helm
identify the local host explicitly where needed. A remote host can legitimately be named “this machine”.

The agent's host listing is a separate problem. Its names also serve as command arguments. Preserve those names and keep
the outstanding explanation for remote agents in its existing queue entry.

#### What the user would still run into

A remote agent could still misunderstand “this machine” before asking for approval. Explaining the local computer and
the marker for the agent's own host in the agent instructions and host listing would reduce that risk. The existing
marker and clearer approval card help, but neither prevents the mistake.

#### Doubts

None.

#### What changed

Member C identified a more consequential example of the ambiguity. Reading that finding strengthened my case for fixing
approval cards now. The agent-facing explanation can proceed independently without changing command arguments or
duplicating the approval work.

Option: C Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

Everywhere in the sidebar, launcher, and quick switcher, Farhelm calls my computer "Local (this machine)". When an agent
asks for approval or I open Trash, it calls the same computer "this machine" instead. In Trash that is mildly
inconsistent; on an approval card from a remote agent asked to act "on this machine", it can even look like the remote
host rather than my desktop.

#### Decision

Leave both items in the review feedback queue for ordinary triage rather than scheduling a separate follow-up from this
launcher review, so they are fixed together with the related Notifications panel and remote-agent naming items already
queued beside them.

#### Why

Option A is wrong: calling one machine two names erodes trust and creates real ambiguity on approval cards (captured in
`this-machine-misleads-remote-agents.md`). However, both items were already filed in `review_feedback_queue/` at the
maintainer's request on 2026-12-24 and sit outside the launcher.

Fixing them cleanly is not a mechanical rename: `trash-names-local-host-differently.md` also covers the Notifications
panel (`rail_notices.rs`), and `approval-cards-name-local-host-differently.md` must decide how `farhelm-proto` or the
app tells a local target host apart from a remote host named `"this machine"` (plus the host-edit card's fixed prose).
As in the `sandbox-launcher-polish` council decision, letting ordinary queue triage batch and prioritize already-tracked
items avoids duplicate tracking and piecemeal approval-card edits.

#### What the user would still run into

- Until ordinary triage schedules those items, approval cards, the Trash dialog, and the Notifications panel continue
  calling an unaliased local host "this machine". This is avoidable by fixing them now (Option C), and small while
  queued given that both are already tracked and target the right host.

#### Doubts

If `other`-bucket triage tends to wait a long time, the remote-agent approval ambiguity in
`this-machine-misleads-remote-agents.md` gives a fair argument for Option C instead.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

Everywhere in the sidebar, launcher, and quick switcher, Farhelm calls my own computer "Local (this machine)". When an
agent asks me for approval—including to "Always allow" future requests—or when I open Trash or its failure
notifications, the same computer is called "this machine". When multiple remote hosts are connected, or when a remote
agent asks to act "on this machine", those are the exact moments I need to recognize my own computer immediately without
second-guessing.

#### Decision

Plan a small follow-up updating approval dialogs, the Trash dialog, and the Notifications panel to display "Local (this
machine)" (or the user's alias), closing both review-queue entries while preserving the real name of any remote host
actually called "this machine".

#### Why

The maintainer already settled the underlying principle on 2026-12-24 by choosing to fix every instance of calling one
computer two names; leaving these items in ordinary triage only asks the same question again. Fixing five places in PR 9
makes the remaining three stand out more, and approval cards are the highest-stakes place for host clarity.

Trash (`trash.rs`) and Notifications (`rail_notices.rs`) already have the host entry and can use
`identity::display_name` directly so a notice matches the Trash dialog it opens. Approval cards need slightly more care:
the requesting host carries `host_id`, but target host names inside requested actions currently arrive as text only.
Having the helm mark whether a target host is local (rather than matching `"this machine"` by text) keeps remote hosts
named `"this machine"` safe.

#### What the user would still run into

- Agents themselves still receive `"this machine"` in their host listing and instructions until
  `this-machine-misleads-remote-agents.md` is addressed, so an agent's own prose may still use that phrase. Avoidable by
  updating the agent-facing table and manual there, and small once approval cards clearly say "Local (this machine)".

#### Doubts

Approval target identity spans the helm and GUI, so if it proves more involved than expected it can be planned
separately from Trash and Notifications.

#### What changed

Changed from Option B to Option C. Members A and B convinced me that because the maintainer already decided the naming
principle on 2026-12-24 and these queue entries already define the scope and safe-identity requirement, scheduling a
follow-up now closes both entries cleanly instead of making them wait for a redundant triage decision—and fixes the
highest-stakes remaining surface (approval cards) alongside Trash and Notifications.

Option: C Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I use the launcher as before. A failed "don't ask again" now tells me so, holding Escape no longer throws away my draft,
and Restart with shows that its host is asleep. Beyond Q1 to Q4, I can't think of an ordinary situation in these changes
where I'd get stuck or be misled.

#### Decision

Nothing else needs to happen. The one extra thing I found, the notifications panel's name for my own computer, belongs
in Q4's follow-up.

#### Why

I looked for loose ends in the report:

- **Its four follow-ups** are exactly Q1 to Q4.
- **The unrelated test failure** seen during landing is now recorded as a known flaky test, with a matching to-do entry.
- **Two late fixes had no second code review:** the wrapping Host field and the warning color. Both have tests, and the
  landing reviewers later read the plan's code and found no bug.
- **The departures from the plan** are sensible. For example, an empty flags field isn't marked as changed, and a click
  held while the host falls asleep is covered.
- **No hands-on Mac check was done.** These changes aren't specific to a Mac, and the app's tests passed on one, so I
  don't recommend a manual pass.

Q1 to Q4 fit in one small follow-up plan. Q1 and Q2 should land together.

#### What the user would still run into

None beyond Q1 to Q4.

#### Doubts

I read the report and the code behind Q1 to Q4 closely, but not every line of all nine commits. For the rest I rely on
the report and its reviews.

Option: A Confidence: confident Limits: none

### Q5: A, final answer

#### As the user

I open Restart with, scroll down to More options and get called away. When I return, the sandbox has gone to sleep. The
only place that says so has scrolled out of view, while Restart is still in front of me. I press it, and the sandbox
wakes and starts charging. Nothing visible had told me that would happen.

#### Decision

Add two things to the follow-up:

1. While the chosen host is asleep, show a short line beside the main button saying that pressing it will wake the host.
   Do this in all four launcher modes.
2. Make hovering over a chosen sandbox recipe always show its full name and size, even if the recipe has no label.

#### Why

**The wake line** closes a real gap, which I confirmed in the code. The check treats the sleeping state as seen once the
launcher has been drawn, even if the Host field is scrolled away. This needs no split-second timing, so it's likelier
than the case in Q1. The launcher already keeps its warning about stopping an agent beside the button for this same
reason. It's a statement, not another question, so it adds no extra press.

The plan chose not to add a wake notice, but that was a limit on its scope and didn't consider scrolling.

**The recipe help** is minor. It should only matter for names longer than roughly 25 characters in a narrow window. But
the fix is tiny, and the aim was that a cut-off size can always be read.

I'd leave Member C's missing quotation marks alone, or fix them in passing.

#### What the user would still run into

The line takes a little space while a host is asleep. This is small.

#### Doubts

I read the code but didn't run the app. The line must stay visible even when a tall question appears below the button.

#### What changed

I moved from A to B. I had assumed that a word shown in the Host field was a word the user could see. Member B showed
that this fails once the form scrolls, and Q1 and Q2 don't fix it.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I open Restart with on a running sandbox, scroll down to edit More options and get interrupted. When I return, Restart
is still visible. The Host field is above the part of the form I can see. The sandbox has suspended in the meantime. I
press Restart and start paying again without seeing any change.

I'd also expect to find a sandbox's size by hovering over a shortened recipe name, whether or not I gave it a
descriptive label.

#### Decision

Show the consequence of waking a host beside the main action, where it stays visible while the form scrolls, in all four
launcher modes. Also give every sandbox recipe with a size the full hover help, including recipes without descriptive
labels.

#### Why

The wake check records presentation of the launcher even when Host is outside the visible part of its scrolling body.
The footer stays put and its visible button gives only the action. Its accessible name includes the host state, but
sighted users don't see that. This gap requires no unlucky timing and survives both Q1 and Q2.

The recipe help still falls back to general guidance for an enabled recipe without a label. At the narrow end of the
two-column layout, about 326 pixels remain for its text. A valid 32-character name with CPU and memory information can
exceed that, based on the bundled font's widths.

The unrelated failing test in the landing report is already recorded in the flake list.

#### What the user would still run into

The wake reminder takes a little space while a host sleeps. Shortening the button's other wording could save space but
would obscure what it does.

#### Doubts

I checked the layout and font measurements from source without running the app. Exact clipping varies with rendering.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I scroll down to More options in Restart with, get interrupted and return to finish editing. Restart is still visible.
The sandbox suspended while I was away, but the Host field is above the visible part of the form. I press Restart and
resume paying without seeing what changed.

I'd also expect hovering over a shortened sandbox recipe to reveal its size regardless of whether I gave it a
descriptive label.

#### Decision

Show the wake consequence beside the main action in all four launcher modes, where it stays visible as the form scrolls.
Give every sandbox recipe with a size the full hover help.

#### Why

The wake check records that the launcher presented a frame with the new state. It doesn't check whether the Host field
was visible. The existing launcher tests establish that the form scrolls independently of the footer, whose visible
button carries only the action's name. Q1 and Q2 leave this case open.

The recipe issue is smaller. An enabled recipe without a descriptive label still gets generic help. A valid 32-character
name plus its size can exceed the space available in the two-column layout. Extending the existing help is cheap.

#### What the user would still run into

The wake reminder takes some footer space. A keyboard user may still need to open the recipe list or read the creation
question to check the size. Keeping the size permanently visible would require changing how the field divides its space.
Both inconveniences are small.

#### Doubts

Exact text clipping varies with rendering. The scrolling problem stands independently.

#### What changed

The other members' review reassures me about the remaining changes. Neither the existing wake tests nor the accepted
recipe-help compromise covers these two cases. I agree the unquoted button name alone needs no follow-up.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Across the launcher, failed YOLO setting saves now report their error instead of vanishing, held Escape closes one list
without losing my draft, scrolling questions require the whole button to be visible, container build notes stop claiming
"Checking build status…" forever, Restart with marks edited wrappers and custom flags, and my computer has one name in
five more places. Nothing else from this work gets in my way.

#### Decision

Nothing else needs to happen beyond the follow-ups already raised in Q1–Q3 and the queued items in Q4.

#### Why

Reviewing the plan, report, and all nine landed commits turns up no remaining bugs or broken rules. The held-Escape
change was trimmed to its 100-line gate and independently re-verified; the minor `R-B6QNX` wording addition ("that takes
focus") makes the rule accurate for the direct-agent slash menu; the `R-2D97P` ordering aligns with `#6238` so running
builds stay visible; and the unrelated supervisor test flake observed during landing
(`github_checkout_dispatch_paths_preserve_authority_and_require_configuration`) is already logged in `FLAKES.md` and
`TODO.md`.

Two tiny rough edges remain—in `launcher/view.rs`, `hook_saved` does not quote `"Stop and restart"` when Restart with's
agent is working (unlike `StaleAnswer::refusal`), and the closed Recipe field shows a truncated sandbox size only on
hover, when opened, or via screen reader (explicitly accepted in triage). Neither warrants a follow-up.

#### What the user would still run into

- A keyboard user who wants to check a long-labeled recipe's sandbox size without hovering has to open the Recipe
  dropdown (or read the creation prompt). Avoidable by truncating only the label inside the shared select, but small.
- If a Restart setup save finishes while Restart with's agent is actively working, the status line reads "Press Stop and
  restart…" without quotes around the button name. Avoidable with a two-line format helper, and very small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I open Restart with (or any launcher mode) on a running cloud sandbox, scroll down to More options to edit settings, and
step away. While I'm gone, the sandbox auto-suspends. When I come back, the Host field is scrolled off the top, the
pinned Restart or Launch button still looks unchanged, and nothing near it says the sandbox is asleep. I press it and
start paying again without seeing any warning. Separately, if I pick a sandbox recipe with a long name and no
descriptive label, the Recipe field can cut off its CPU and memory size, and hovering gives only a generic description
instead of the full name and size.

#### Decision

Include two small launcher additions in the follow-up: show a concise wake notice beside the pinned main action button
whenever pressing it will wake a sleeping host (in all four modes), and show the full name and size on hover for every
sandbox recipe with a size, even without a descriptive label.

#### Why

Checking the code confirms both of Member B's findings. First, `launcher-body` scrolls independently of the pinned
footer (`launcher/view.rs`), while `wake_frame` records presentation of the launcher as a whole rather than whether the
Host field is in view. Unlike Replace with and working-agent Restart warnings (`source_warning_line`), waking a sleeping
host has no pinned footer notice, so a scrolled-down user can wake a billed sandbox unseen even after Q1 and Q2
land—with no timing race required.

Second, `recipe_choice_help` (`environment_ui.rs:2019`) returns generic text whenever
`recipe.label.is_none() && refusal.is_none()`. Because recipe names can be 32 characters (`RECIPE_NAME_CAP`), an
unlabeled recipe plus its size can still truncate in the narrow column, leaving PR 6's hover-help fix incomplete.
Checking whether the choice carries a size is a one-line fix.

#### What the user would still run into

- Showing the wake notice in the footer takes one extra line while a host is asleep (avoidable only by hiding it, which
  reintroduces the blind wake; small).
- Keyboard users who never hover still need to open the Recipe dropdown (or read the creation prompt) to see a truncated
  sandbox size, and `hook_saved` still omits quotes around `"Stop and restart"` when Restart with's agent is working
  (both avoidable, small).

#### Doubts

None.

#### What changed

Changed from Option A to Option B. I verified both of Member B's findings directly in `launcher/view.rs`,
`environment_ui.rs`, and `recipes.rs`: a scrolled-off Host field lets a user wake a sleeping sandbox unseen even with Q1
and Q2 fixed, and `recipe_choice_help` skips unlabeled sandbox recipes whose 32-character name plus size can still
truncate. Both are real user-visible gaps in this plan's exact features and are cheap to fix.

Option: B Confidence: confident Limits: small
