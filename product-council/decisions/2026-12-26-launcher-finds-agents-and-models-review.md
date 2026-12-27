# Follow-ups after launcher search, model field, and launch fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of launcher-finds-agents-and-models
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work fixed several problems in Farhelm's session launcher: search now works when a retired agent or a shell is
chosen, ranks matching folders and recent setups ahead of Antigravity (Farhelm) when you type "farhelm" (since that word
matches the agent only inside the parentheses of its name), waits on reasoning-effort words like "high" until the model
list finishes loading, and explains when folder or recent-setup history is loading, offline, or failed to load; the
**Model** field clears stale errors, reopens its closed dropdown on click, keeps typed text across app switches, and
keeps the **Launch** button from shifting under the pointer while clicking; the **Launch without** button (which starts
Grok Build 2.x or Antigravity without setting up Restart) now explains when it cannot launch; and pressing Enter on Grok
Build 2.x or Antigravity now launches once Farhelm finishes checking whether to offer Restart setup, or explains why it
could not. Seven questions came out of reviewing these changes:

1. **Typing "farhelm" and pressing Enter when the folder cannot be changed picks a locked folder and refuses:** When you
   type "farhelm", it matches "Antigravity (Farhelm)" only inside the parentheses of its name, so Farhelm intentionally
   ranks matching folders and recent setups ahead of the agent (unlike normal agent names such as "claude" or "codex").
   However, when you are replacing a running session (**Replace with**) or setting up a new sandbox or container, you
   cannot change the destination folder. Typing "farhelm" and pressing Enter in those modes now highlights an unusable
   folder (or, in **Replace with**, a disabled recent setup) ahead of Antigravity (Farhelm) and immediately refuses
   instead of picking the agent. Should Farhelm keep one uniform ranking order everywhere, or stop ranking unusable
   folders (and, in **Replace with**, disabled recent setups) ahead of an available agent when the folder cannot be
   changed?
2. **Two folder-search messages advise "Type a path instead." even when the folder cannot be changed:** When you search
   for folders while a host is disconnected or its recent folders failed to load, the launcher says _"Couldn't load
   recent folders. Type a path instead."_ or _"This host isn't connected, so its recent folders can't be searched. Type
   a path instead."_ It shows that same advice in **Replace with**, **Restart with** (restarting an existing
   conversation), and new sandbox or container modes, where changing the folder is forbidden and typing a path is
   immediately refused. Should Farhelm leave the wording as is, or drop _"Type a path instead."_ whenever the current
   launcher mode cannot change the folder?
3. **Clicking inside the already-focused Folder field does not reopen its closed dropdown list:** Clicking inside the
   already-focused **Model** field now reopens its closed dropdown list, but clicking inside the already-focused
   **Folder** field right beside it still does nothing after you pick a folder or press Escape—you have to press Down
   arrow, type, or click away and back. Should Farhelm leave the **Folder** field as is, or reopen its closed dropdown
   on click to match the **Model** field?
4. **Pressing Enter on an unusable recent setup does not cancel a launch that is still saving after "Set up and
   launch":** When a launch is waiting on a folder check or a Restart setup check, pressing Enter on an unusable recent
   setup cancels the waiting launch so nothing starts after showing the refusal. However, if you have already clicked
   **Set up and launch** on the Restart setup prompt (or **Start, and don't ask again on this host** on the full-access
   YOLO permission prompt) and, during the brief moment Farhelm is saving that setting, you press Enter on an unusable
   recent setup, Farhelm explains why that setup was refused—yet the earlier confirmed launch still starts once the save
   finishes. Should Farhelm leave that as is, or cancel the launch half of a setting save already under way while still
   finishing the save and reporting its result?
5. **A launch canceled after an automatic default-folder update can say "because you changed the setup":** In a rare
   timing sequence—when you press Enter on Grok Build 2.x or Antigravity while Farhelm is still checking its Restart
   setup, a sleeping host wakes and fills in the default folder automatically before the check returns, and you click
   that same agent again to retry while waiting—Farhelm notices the folder changed and safely cancels the launch, but
   says it was canceled _"because you changed the setup"_ even though Farhelm updated the folder. Should Farhelm leave
   the message as is, track whether you or Farhelm made each change to show different wording, or reword the message
   neutrally?
6. **The Recent setups list beside the launcher form still disappears silently when history cannot be read:** Searching
   recent setups now explains when the chosen host is offline or launch history failed to load, and **Templates** in the
   same side column reports load failures, but the **Recent** section beside the form still vanishes with no explanation
   or **Retry** button when the host is offline or history fails to load. Should Farhelm leave it hidden, leave it for
   separate review later, or show loading, offline, and failed-read status (with **Retry** on failure) in the side
   column's **Recent** section?
7. **Anything else needed after these launcher fixes:** Beyond items 1 through 6, does anything else in these changes
   need a fix, follow-up, or decision?

## As the user

1. I am replacing an existing session (or setting up a new sandbox or container) and want to pick Antigravity (Farhelm).
   I type "farhelm" in the launcher search box and press Enter right away. Because I cannot change the folder here, I
   expect Enter to pick the agent—instead, Farhelm highlights a folder I cannot use (or, in **Replace with**, a
   greyed-out recent setup) and refuses with an explanation, forcing me to dismiss the refusal and arrow down to the
   agent.
2. I am in **Replace with**, **Restart with**, or a new sandbox or container and search for a folder while the host is
   disconnected or its recent folders failed to load. Farhelm tells me to _"Type a path instead."_ I look up or paste a
   path and press Enter, only for Farhelm to immediately refuse because the destination cannot be changed in this mode.
3. I pick a folder from the **Folder** field's dropdown, realize it is the wrong checkout, and click inside the
   **Folder** field again to pick another. Nothing opens—even though the exact same click reopens the **Model** field
   right beside it. I click a few times before realizing I have to press Down arrow, edit the path, or click outside and
   back. (The **Repository** dropdown field behaves the same way, and does not even open on Up or Down arrow while
   closed.)
4. I am setting up Restart for Grok Build 2.x or Antigravity for the first time and click **Set up and launch** (or
   **Start, and don't ask again on this host** when confirming full-access YOLO mode). The confirmation prompt stays on
   screen in a saving state while Farhelm saves the setting. In that brief window (which could stretch to several
   seconds if delayed behind a slow host request), I move focus back to the search box, arrow down to an unusable recent
   setup, and press Enter. Farhelm tells me that setup cannot be used—and then the session I had just confirmed launches
   anyway once the save finishes (which in **Replace with** deletes the session I was looking at).
5. On a sleeping host that wakes on demand, I press Enter on Grok Build 2.x or Antigravity while Farhelm is still
   checking its Restart setup. Before the check returns, the host wakes and Farhelm automatically fills in the default
   folder, and I click that same agent again because nothing has happened yet. Farhelm notices the form's folder no
   longer matches what I pressed Enter on and safely cancels the launch rather than starting in an unseen folder, but
   tells me it was canceled _"because you changed the setup,"_ leaving me wondering what I accidentally edited.
6. I open the launcher to repeat a setup from the **Recent** list beside the form (which shows past setups for the
   selected host alongside setups for new sandboxes or containers). Today my selected host is offline, or its launch
   history failed to load. **Templates** is still there in the side column, but **Recent** has vanished without a word—I
   cannot tell whether Farhelm forgot my history, is still loading, or hit an error I can retry.
7. Three other rough edges show up in normal use of these changes:
   - After I use Antigravity (Farhelm) once in project A, opening a new session in project B (or a new sandbox), typing
     "farhelm", and pressing Enter stops picking the agent and instead loads yesterday's recent setup from project A—
     overwriting my folder, model, and permissions, or switching me off a new sandbox—just because yesterday's setup
     carries "(Farhelm)" in its agent name. Typing "claude" or "codex" never does this.
   - If I press Enter or **Launch** on Grok Build 2.x or Antigravity while a slow remote folder check is running, the
     launcher used to look busy while waiting, but now looks completely idle for up to twenty seconds and then suddenly
     starts the session (or replaces the running session in **Replace with**).
   - Opening the **Folder** dropdown while history is loading, offline, or failed still falsely says _"No recent
     folders."_ Separately, after a failed model-list load, model search can still say _"No model matches"_ and the
     **Model** field label can still show zero models available instead of reflecting that loading failed.

## Decision

1. **Typing "farhelm" and pressing Enter in locked-folder modes — confident:** Change launcher search ranking so that
   whenever the current mode cannot change folders, unusable folders—and, in **Replace with**, disabled recent setups—do
   not rank ahead of an available agent that matched only inside parentheses, such as Antigravity (Farhelm). Also show
   unusable folder rows in new sandboxes and containers as visibly disabled to match their refusal behavior. Leaving one
   uniform ranking order everywhere was turned down unanimously because preselecting a guaranteed refusal ahead of a
   usable agent breaks keyboard flow. (On new sandboxes and containers, two council members keep genuinely matching
   usable recent setups ahead of the agent since they are valid choices there, whereas one member also prefers ranking
   Antigravity (Farhelm) ahead of recent setups whenever a new sandbox or container is chosen so pressing Enter cannot
   switch away from the new environment; item 7 below separately ensures a recent setup matching only through
   "(Farhelm)" in its agent name never outranks the agent.)
   - _Limits:_ In **Restart with**, both the folder and the agent are locked to the existing conversation, so pressing
     Enter on a locked match still refuses and explains why (necessary). A folder-only search (typing `folder:`) in a
     locked-folder mode still explains the folder restriction rather than picking an agent (necessary). In **Replace
     with**, a partial word matching a host's name can still highlight that disabled host row (avoidable by skipping all
     unusable rows when preselecting; small because it is visibly disabled and one arrow key moves past it). Under the
     majority view, in a new sandbox or container a usable recent setup whose folder genuinely matches "farhelm" can
     still rank ahead of Antigravity (Farhelm) and switch the destination back to an earlier host (avoidable by putting
     the agent ahead of all recent setups in new environments; small because recent setups are valid, visibly labeled
     choices there).
2. **Folder-search messages advising "Type a path instead." in locked-folder modes — confident:** Omit _"Type a path
   instead."_ from both folder-search messages whenever the current launcher mode cannot change the folder, keeping the
   rest of each message intact. Leaving the wording as is was turned down unanimously because Farhelm should not advise
   an action it immediately refuses, and the fix uses the same locked-folder check as item 1.
   - _Limits:_ You still cannot change folders during **Replace with**, **Restart with**, or before a new sandbox or
     container exists (necessary). In a locked-folder mode on a connected host whose history loaded cleanly, a
     folder-only search with no matches still reports no matching folders rather than stating up front that folders
     cannot be changed (avoidable; small because few users search folders there and any chosen row or typed path
     explains the restriction).
3. **Clicking inside the already-focused Folder field to reopen its list — confident:** Make clicking inside an
   already-focused **Folder** field reopen its closed dropdown list, matching the **Model** field while preserving the
   current path, filter, and cursor position without preselecting a dropdown row or changing the destination. In
   addition, two of the three council members recommended applying the same click-to-reopen fix—and making Up and Down
   arrow keys reopen the closed list—to the **Repository** dropdown field at the same time (the third member did not
   weigh in on **Repository**, so extending it there is a strong recommendation rather than a unanimous requirement).
   Leaving **Folder** as is was turned down unanimously because side-by-side dropdown fields in the same form should
   respond consistently to the same click.
   - _Limits:_ After dismissing the dropdown with Escape, clicking inside the field solely to move the text cursor will
     also reopen the list below the input. This is avoidable only by adding a separate dropdown button, which adds extra
     controls to a crowded form; it is small because the list floats below without stealing focus, typing already
     reopens it, and Escape dismisses it.
4. **Refused Enter on a recent setup while "Set up and launch" is saving — tentative:** Recommendation (two of three
   council members): leave this as is. Canceling the launch half of a **Set up and launch** save already under way (and
   the matching **Start, and don't ask again on this host** permission save) while finishing the save and reporting its
   result was turned down by the majority because the confirmation prompt stays visibly busy on screen with the main
   buttons disabled, you have just explicitly confirmed that launch (including any **Replace with** warning), editing a
   field already stops the launch, and keeping the save from falsely claiming _"your session settings changed while
   saving"_ requires extra logic across both confirmation prompts for a sequence almost nobody will hit.
   - _Limits:_ If a setting save is delayed (for instance, waiting behind a slow host request) and you navigate back to
     the search box and press Enter on an unusable recent setup while the setting is saving, the earlier confirmed
     launch still starts after the refusal shows. This is avoidable by tracking separately that the launch was withdrawn
     so the save finishes with a neutral confirmation instead of launching; the majority considers it small because
     virtually nobody will perform that sequence while watching a busy save prompt and nothing unauthorized starts,
     while the dissenting member considers the consequence serious in **Replace with** because the earlier launch
     replaces the existing session (and noted closing the launcher is disabled while saving).
5. **Cancellation message saying "because you changed the setup" after an automatic folder update — confident:** Reword
   the cancellation line neutrally to _"Launch canceled because the setup changed. Launch again when you're ready."_
   (and use the same neutral phrasing in the combined cancellation message shown when a chosen template was also
   dropped), without tracking whether you or Farhelm made the edit. Both original options—leaving the inaccurate _"you"_
   wording as is, and tracking change origins so Farhelm can show two different messages—were turned down unanimously:
   tracking who changed each field is disproportionate for a rare sleeping-host race, whereas removing _"you"_ is a
   trivial wording edit that tells the truth in every case and stays just as clear after an ordinary edit.
   - _Limits:_ The cancellation message does not name which specific setting changed. This is avoidable only by
     comparing before-and-after setups to describe the difference, and is small because almost every cancellation
     follows an edit you just made, and in the rare automatic case the updated folder is visible in the form right above
     while nothing launches.
6. **Recent setups list beside the launcher form disappearing silently — confident:** Show loading (only when loading
   takes noticeably long, so it does not flash on every opening), offline, and failed-read status—with a **Retry**
   button on failure—in the side column's **Recent** section. Because **Recent** combines setups for the selected host
   with setups for new sandboxes or containers (and any previously loaded setups that remain usable while a host
   sleeps), keep those usable setups visible while explaining when the selected host's list is incomplete, and hide the
   **Recent** section only when a clean read genuinely has no matching setups. Leaving it silently hidden was turned
   down unanimously because an offline host is everyday use and a missing list looks like lost history; putting it off
   for separate review later was turned down unanimously because the launcher already knows these states and other
   launcher fixes are already being planned.
   - _Limits:_ While a host is offline, Farhelm cannot fetch fresh history until it reconnects, so **Retry** cannot fix
     an offline connection (necessary; showing cached history for an offline host is technically avoidable with a safe
     way to confirm the host is still the same installation, and is small because you cannot launch there until it
     reconnects and the list refreshes automatically on reconnect). In a narrow window where the side column is hidden,
     users see loading, offline, or failed-read status only when searching recent setups and do not get the side
     column's **Retry** button (avoidable by also offering **Retry** in search's failure state; small because narrow
     windows hide the side column by design).
7. **Anything else needed after these launcher fixes — tentative:** All three council members unanimously and
   confidently recommend three concrete additions:
   - Fold into item 1: a recent setup that matches a search query only through the parenthetical suffix of its agent
     name (like "(Farhelm)" on a past Antigravity (Farhelm) launch in an unrelated folder) must not outrank choosing the
     agent itself, while keeping recent-setup-only searches (typing `recent:`) and setups in an actual `farhelm` folder
     ahead of the agent.
   - Show a short _"Checking Restart setup…"_ status line whenever a launch press on Grok Build 2.x or Antigravity is
     waiting for the Restart setup check (clearing it on cancellation, refusal, prompt opening, or launch), and
     investigate stopping that Restart setup check from waiting behind slow remote folder checks as long as it cannot
     overtake a setting save you just made.
   - Fold into items 3 and 6: fix the **Folder** dropdown falsely saying _"No recent folders"_ while history is loading,
     offline, or failed to load.
   - Where the council split (2–1 recommendation): leave the pre-existing **Model** search (*"No model matches"*) and
     **Model** field (zero models shown) failed-load messages for separate review rather than fixing them here (two
     members), because they come from a separate model list that this update did not cause and the form already displays
     that load failure with **Retry**; the third member recommended fixing them here too. Doing nothing beyond items 1–6
     was turned down unanimously once members saw that unrelated recent setups hijack "farhelm" + Enter after a single
     use and that these changes removed the busy indicator on a waiting launch (including destructive **Replace with**).
   - _Limits:_ Until checking Restart setup stops waiting behind slow remote folder checks, a slow host can still delay
     a launch by up to twenty seconds even with the _"Checking Restart setup…"_ status line. This is avoidable by
     allowing independent host checks to run separately without overtaking recent setting saves; one member flagged this
     remaining delay as an avoidable limit that matters on slow hosts (making item 7 tentative alongside the 2–1 split
     on **Model** messages), while the other two recommended investigating removing that wait and treated any remaining
     delay as small once explained by the status line. Under the 2–1 recommendation, a failed model-list load still
     leaves model search saying _"No model matches"_ and the **Model** field label showing zero until handled separately
     (avoidable; the majority considers it small because the form already shows the load failure with **Retry**).

## Why

1. **Q1 (`R-EYQVX`, `launcher/search.rs`, `launcher/view/search.rs`):** Demoting `Antigravity (Farhelm)` below folders
   and recent setups (`matches_only_in_parentheses` and `agents_last`) exists so typing `"farhelm"` finds a `farhelm`
   folder first. When the current mode forbids changing folders, that rationale disappears. In **Replace with**,
   `Field::Destination` is held (`held_by_row`), disabling both `Row::Folder` and `Row::Recent`; in new sandboxes or
   containers (`draft.target.is_some()`), `Row::Folder` is refused by `environment_refusal` (and is not even drawn
   disabled by `row_disabled`), while `Row::Recent` remains usable. Passing destination-lock state into `search::Inputs`
   (shared with Q2), making new-environment folder rows visibly disabled, and updating `R-EYQVX` is a small, clean
   change. Members B and C kept usable `Row::Recent` entries ahead of the agent in new environments because they are
   valid choices that can switch back to an existing host, whereas Member A also wanted the agent ahead of recent setups
   there so Enter never quietly leaves the new sandbox.
2. **Q2 (`launcher/search.rs`, `empty_message`):** Telling the user `"Type a path instead."` when `Scope::Folder` hits
   `HistoryState::{NotConnected, Failed}` directly violates the maintainer's ruling in
   `2026-12-24-messages-tell-the-truth.md` (fix every message giving impossible advice with its smallest correction).
   Reusing Q1's folder-locked flag on `search::Inputs` makes the fix nearly free. (In new sandboxes/containers, only the
   failed-read message can appear, not the disconnected-host one.)
3. **Q3 (`launcher/view/folder_list.rs`, `launcher/view/model_field.rs`, `launcher/view.rs`):** Picking a folder closes
   the dropdown while leaving focus in `launcher-folder` (`choose_folder`), reproducing the exact dead-click trap fixed
   on the Model field (`model-list-does-not-reopen.md`, 2026-12-24). Reusing `model_field.rs`'s `capture_any_mouse_down`
   reopen helper is only a few lines and avoids the Model field's half-typed-text subtleties. Members A and B also
   audited sibling dropdowns and found the Repository field has the same dead click and ignores Up/Down arrows while
   closed, so fixing it alongside Folder prevents a follow-up finding later.
4. **Q4 (`launcher/view/hook_question.rs`, `launcher/view/yolo_question.rs`, `prompt.rs`, `view.rs`):** During
   `hook_write_in_flight`, `Inline::in_flight` and `answer_saving` keep the inline prompt visibly busy with Launch,
   Reset, Undo, and Save as template disabled, and Replace with visibly greys out recent setups. Members A and C judged
   that an unrealistic sequence—explicitly clicking "Set up and launch", then navigating to the search box and pressing
   Enter on a visibly disabled recent setup mid-save instead of editing a field—does not justify new non-edit retirement
   state across both `hook_question.rs` and `yolo_question.rs` (needed because simply calling `retire_hook_answer`
   clears `hook_question` and makes `continue_launch` set `hook_setup_saved = Some(true)`, falsely claiming settings
   changed while saving). Member B countered that closing the launcher is deliberately blocked during the save, an
   ordered request queue can stretch the save behind slow host work, and Replace with can delete an existing session,
   arguing that preserving the write while retiring its launch with
   `"Restart setup saved. Press Launch when you're ready."` is worth the extra state.
5. **Q5 (`launcher/view/hook_question.rs`, `launcher/view.rs`, `request.rs`):** On an ordinary connected host,
   `draft_refusal` refuses Launch immediately while `folder_default_waiting` is true, so `PressDuringRead` can only hit
   this sequence on a sleeping resumable host that wakes and settles history during `read_hook_setup` before the user
   clicks the same agent again. All three agreed tracking change origin is unwarranted (Principle 8). Once Member B
   proposed neutral wording—changing the single shared `LAUNCH_CANCELED` constant (and its dropped-template variant) to
   `"Launch canceled because the setup changed. Launch again when you're ready."`—all three agreed unanimously: it adds
   zero state, matches the neighboring `"changed before it could launch"` wording, and follows
   `2026-12-24-messages-tell-the-truth.md`.
6. **Q6 (`launcher/view/recents.rs`, `launcher/view/history.rs`, `launcher/view/search/start.rs`, `R-CHJ9S`):** The side
   column is a primary entry point for reusing setups, and silently omitting Recent when a host is offline or history
   failed to load violates `2026-12-24-no-silent-failures.md` and Principle 5. The landed plan already built
   `host_history_state` and `environment_history_state` in `history.rs`, so surfacing loading (debounced so it does not
   flash), offline, and failed-read states with Retry—while keeping already-loaded environment/checkout rows visible and
   hiding the section only on a clean empty read—is well contained and avoids duplicate triage of
   `review_feedback_queue/history-search-says-no-match-while-unread.md`.
7. **Q7 (`launcher/search.rs`, `launcher/view/hook_question.rs`, `launcher/view/folder_list.rs`, commits `d59fb3092`,
   `f2fb8ca15`, `3e9497ad9`):**
   - **(1) Incidental parenthetical recent-setup match:** In `launcher/search.rs`, `Row::Recent` matches against
     `destination_label + harness_label + model`, and `agents_last` unconditionally demotes `Group::Harnesses` below
     `Group::RecentSetups` whenever the agent matched only in parentheses. After one `Antigravity (Farhelm)` launch (and
     for future `Codex (Farhelm)` launches), every `"farhelm"` + Enter in any other folder or new sandbox picks
     yesterday's setup instead of the agent. Reusing `matches_only_in_parentheses` so recent setups outrank the agent
     only when they match outside the agent's trailing parentheses takes ~10 lines inside Q1's exact function.
   - **(2) Silent wait behind slow remote checks:** Commit `f2fb8ca15` introduced remembered presses while
     `read_hook_setup` is in flight and removed the busy look on Launch, even though `read_hook_setup` shares an ordered
     queue with 20-second remote folder checks (`review_feedback_queue/launch-dead-during-setup-check.md`), leaving even
     a destructive Replace with launch silently armed. Showing `"Checking Restart setup…"` while
     `hook_question.press.is_some()` is tiny; Members A and C also recommended checking whether `read_hook_setup` can
     leave the slow host-check queue without breaking setting-write ordering (`R-JGR7C`), whereas Member B flagged the
     remaining 20-second delay as an avoidable limit.
   - **(3) Folder dropdown vs. Model unread-catalog messages:** Fixing `"No recent folders"` in `folder_list.rs`
     (`review_feedback_queue/folder-list-claims-no-recent-folders.md`) touches the exact files and `host_history_state`
     already being edited for Q3 and Q6. Members A and C left pre-existing model-catalog items
     (`model-search-says-no-match-after-failed-list.md` and `search-empty-message-names-missing-control.md`) in ordinary
     triage because this plan did not cause them and the Model field already displays load failures with Retry; Member B
     preferred bundling them here too.

## Where the members differed

- **Q1 (confident, settled in round 1):** All three members agreed unanimously and confidently on Option B from the
  start (do not rank unusable folders—and, in Replace with, disabled recent setups—ahead of Antigravity (Farhelm) when
  the folder cannot change). Nuance: on new sandboxes and containers, Members B and C kept usable recent setups ahead of
  the agent (since they are valid choices there), whereas Member A preferred putting Antigravity (Farhelm) ahead of
  recent setups too so Enter cannot quietly switch away from the new sandbox.
- **Q2 (confident, settled in round 1):** All three agreed unanimously and confidently on Option B from the start.
- **Q3 (confident, settled in round 1):** All three agreed unanimously and confidently on Option B from the start;
  Members A and B also identified the same dead click (and ignored Up/Down arrow keys while closed) in the Repository
  field and recommended fixing it alongside Folder.
- **Q4 (tentative, 2–1 favoring Option A):** In round 1, A and C chose Option A (confident) while B chose Option B
  (confident). Nobody moved in round 2: A and C held Option A because the inline save prompt visibly stays busy on
  screen, the user just confirmed the launch, editing a field already cancels it, and avoiding a false "settings changed
  while saving" message requires extra retirement state across both hook and YOLO saves. B held Option B—its strongest
  argument being that closing the launcher is disabled during the save, an ordered queue can stretch the save behind
  slow host work, and Replace with can delete an existing session after a refused second launch attempt.
- **Q5 (confident, settled in round 2 — script comparison corrected):** In round 1, A and C chose Option A (confident,
  rejecting change-origin tracking; A noted neutral wording would work if editing the area anyway) while B chose `other`
  (confident: reword neutrally with zero state). In round 2, A and C both moved to `other` (confident), producing
  unanimous, confident agreement on neutral `"Launch canceled because the setup changed…"` wording bundled into the
  launcher follow-ups with zero state tracking. Because all three wrote `Option: other`, the council script's
  letter-only summary reported "no majority"; reading the answers confirms full unanimous agreement.
- **Q6 (confident, settled in round 1):** All three agreed unanimously and confidently on Option C from the start.
- **Q7 (tentative, unanimous on Option B with a 2–1 sub-scope split and an avoidable limit):** In round 1, A chose
  Option A (confident), B chose Option B (confident, flagging `"Checking Restart setup…"` plus Folder and Model unread
  messages, and marking `Limits: avoidable` for the slow-host wait), and C chose Option B (confident, flagging the
  incidental `"(Farhelm)"` recent-setup ranking bug). In round 2, all three converged unanimously and confidently on
  Option B for three items—(1) fixing incidental parenthetical recent-setup ranking inside Q1, (2) showing
  `"Checking Restart setup…"` for waiting presses (with A and C also suggesting moving the read off slow host checks if
  write ordering allows), and (3) fixing the Folder dropdown's `"No recent folders"` alongside Q3/Q6. They differed 2–1
  on Model search/field unread-catalog items: A and C left those in ordinary triage (pre-existing, separate catalog,
  already shown with Retry in the form), while B included them here and kept `Limits: avoidable` on the slow-host launch
  delay.

## Members' answers

### Q1: A, first answer

#### As the user

My project folder is called `farhelm`. I'm replacing a session, or setting up a new sandbox, and want Antigravity
(Farhelm). I type "farhelm" and press Enter. Farhelm highlights a folder I can't use here and refuses it. Before this
update, Enter picked the agent. The folder isn't open to choice, so I can't have meant it.

#### Decision

Where the folder can't be changed, "farhelm" puts Antigravity (Farhelm) first again, ahead of both folders and recent
setups. Everywhere else, folders and recent setups stay first.

#### Why

Folders were put first because someone typing "farhelm" probably wants the folder. That reason disappears where no
folder can be chosen.

Demoting only the folders, or only disabled rows, isn't enough for a new sandbox or container:

- Recent setups still work there. Taking one switches back to the place it ran in, so Enter would quietly undo my
  sandbox choice.
- Contrary to the brief, folder rows aren't drawn as disabled there. They look usable and are refused only when picked.

Search needs one extra fact, whether the folder can change, and keeps its older order when it can't. That is small and
needs a sentence in the rule. Q2 needs the same fact.

#### What the user would still run into

In Replace with, a partial word that matches a host's name can still highlight that host, which can't be chosen there.
Nothing fundamental requires this. Skipping unusable rows when preselecting would remove it. It is an older, visible
case that costs one arrow key, so few users would mind.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I'm replacing an agent in a project I already have open. I type `farhelm` to choose Antigravity (Farhelm) and press
Enter. Farhelm tells me I can't change the destination. I already knew that. The folder is read-only, and the agent I
wanted is right there in the results.

I'd expect the first choice to be something I can use.

#### Decision

Plan a follow-up that puts usable matches ahead of unavailable folders and recent setups. Keep matching folders and
usable recent setups ahead of agents that match only through the words in parentheses.

#### Why

The original ranking decision makes sense when I can actually choose the folder. Giving an unusable folder priority
defeats its purpose.

Replace with also refuses every recent setup because each sets the destination. Simply moving folders down would leave
the same problem whenever a recent setup matches.

New sandboxes and containers differ. A recent setup can still be applied there, including one that takes the form back
to an existing host. Keep those choices available and clearly identify their destination.

Use the same eligibility decisions for ranking, disabled appearance and refusal. Currently new-environment folder rows
are refused when picked but don't get the same disabled appearance as held destinations. Update the ranking rule
accordingly.

#### What the user would still run into

Restart with also holds the agent fixed. When nothing matching can be chosen, show the unavailable matches and explain
why. That follows from restarting the existing conversation with its agent.

An explicit `folder:` search should still explain the restriction without choosing an agent.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I open Replace with on a running session—or start a new sandbox or container—and want to launch Antigravity (Farhelm). I
type "farhelm" in the launcher search and press Enter right away. Instead of selecting the agent, the launcher
highlights a locked folder (or, in Replace with, a locked recent setup) and immediately refuses because the destination
can't be changed here. I now have to clear the refusal and arrow past unusable rows to reach the one match that actually
works.

#### Decision

Plan a follow-up so unusable rows never rank ahead of an available agent when demoting parenthetical agent matches: in
Replace with, neither disabled folders nor disabled recent setups should outrank Antigravity (Farhelm); in a new sandbox
or container, unusable folder rows should not outrank it. Update the ranking rule to match.

#### Why

Demoting "Antigravity (Farhelm)" below folders and recent setups exists so someone searching for a `farhelm` folder gets
it on Enter. When the current mode forbids changing the folder, preselecting a guaranteed refusal ahead of an available
agent breaks keyboard flow (principles 3 and 4).

In `launcher/view/search.rs`, Replace with holds `Field::Destination`, which disables both `Row::Folder` and
`Row::Recent` (`held_by_row`). Fixing only folders would still leave Replace with preselecting a disabled recent setup
ahead of the agent. Meanwhile, in a new sandbox or container (`draft.target.is_some()`), `Row::Folder` is refused by
`environment_refusal` (and isn't even marked disabled by `row_disabled`), while `Row::Recent` remains usable. Passing
destination-lock state into `search::Inputs` (or refusing to demote enabled agents below unusable rows) is a small,
clean change in `launcher/search.rs` and `R-EYQVX`.

#### What the user would still run into

In a new sandbox or container, a usable recent setup matching "farhelm" (such as a past launch in a `farhelm` folder on
another host) can still rank ahead of Antigravity (Farhelm) and switch placement away from the new environment. That is
avoidable by keeping agents ahead of recent setups whenever a new environment is chosen, and small because recent setups
are valid, visible choices there. In Restart with, both folders and agents are locked, so refusing on Enter is
necessary.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I'm replacing a session and type `folder:api`. Farhelm says it couldn't load recent folders and tells me to type a path.
I type one, and it says I can't change the destination. I'd wonder why it suggested that. It's a small annoyance and I'd
rarely see it, because I have to search for a folder where none can be chosen while the history is also unavailable.

#### Decision

Leave out "Type a path instead." wherever the folder can't be changed. The rest of the message stays.

#### Why

The advice can't work there. The maintainer has already chosen to fix every message that gives advice that can't work,
each with its smallest correction.

On its own this is rare and harmless, and I wouldn't argue hard for it. But the fix is extremely simple, and it uses the
same fact that Q1 passes to the search. The two belong in one small change.

The brief is slightly broad. With a new sandbox or container chosen, only the "couldn't load" message can appear, not
the "isn't connected" one.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I'm replacing a session on a host that's reconnecting. I search for a folder and Farhelm tells me to type a path
instead. I look up the full path, paste it and press Enter. Now Farhelm tells me I can't change the destination.

I'd be annoyed that it sent me looking for information it knew it couldn't use.

#### Decision

Remove “Type a path instead” wherever the launcher cannot accept a different folder. Explain that the destination is
fixed in the current mode.

#### Why

The advice is useful in an ordinary New session. I can set the path while the host is disconnected and launch when it's
available again.

Replace with and Restart with refuse that action outright. A new sandbox or container also refuses an arbitrary folder,
although the disconnected-host message doesn't arise there in the same circumstances.

The maintainer has consistently favored the smallest correction that makes an error message true. The launcher already
knows whether a folder choice can apply. Use that information when composing the message.

I'd put the fixed-folder explanation first when it applies. Even a successful history read wouldn't let me change the
folder.

#### What the user would still run into

I still can't change the destination during replacement or restart, or choose an arbitrary existing folder inside an
environment that hasn't been created. Those restrictions belong to the operations themselves. The message should make
them clear before I spend time trying another path.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I'm in Replace with, Restart with, or a new sandbox or container, and I search `folder:` while the host is disconnected
or its recent folders failed to load. The launcher tells me "Type a path instead." If I follow that advice and type a
path, Farhelm immediately refuses because the folder cannot be changed in this mode. Telling me to take an action
Farhelm forbids erodes trust in its messages.

#### Decision

Plan a small follow-up to omit "Type a path instead." from both folder-search messages whenever the current launcher
mode or destination does not allow changing the folder.

#### Why

This directly follows the council's approved precedent (`2026-12-24-messages-tell-the-truth.md`): error messages should
not give advice that cannot work.

The code in `launcher/search.rs` (`empty_message`) already branches on `Scope::Folder` and
`HistoryState::{NotConnected, Failed}`. It can reuse the exact same folder-locked flag on `Inputs` that Q1 already
introduces (covering Replace with, Restart with, and new sandboxes/containers), with near-zero complexity and cost.

#### What the user would still run into

In a locked-folder mode on a connected host whose history did load, an empty `folder:` query still says "No folder
matches" rather than stating up front that folders cannot be changed. That is avoidable by reporting the folder lock for
any empty `folder:` query in locked modes, and small because few users run `folder:` there and any matching row or typed
path already explains the lock.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I pick a folder from the list, see it's the wrong one, and click the field again to choose another. Nothing opens. The
Model field in the same form does open. I'd click a few times, then type something or click elsewhere and come back.
This is an ordinary slip, and I'd notice it.

#### Decision

A click in a focused field whose list is closed opens the list again, in the Folder field and in the Repository field
too. In the Repository field, Up and Down should also reopen it.

#### Why

The maintainer already chose to fix this exact behavior for the Model field, and triage called it the most commonly met
problem in its batch. Two fields in one form shouldn't behave differently for a reason nobody could guess.

I checked the other fields with such lists. The Repository field has the same dead click. It is also worse, because Up
and Down do nothing while its list is closed. Only typing, Enter or leaving the field brings the list back. Fixing
Folder alone would leave the next review to find Repository.

The Model field's solution is a few lines and can be shared. Folder and Repository don't have the Model field's
complications with half-typed text.

#### What the user would still run into

None from this decision. Enter in the Repository field has its own reported problem in the review queue.

#### Doubts

I read the code and didn't run it. The click that picks a row must not reopen the list.

Option: B Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I pick a recent folder, notice it's the wrong checkout and click the field again. The list stays closed. I click outside
and back in, and suddenly the same click works.

I'd expect to click again to see my choices, just as I can in the Model field. Having to edit an otherwise correct path
to get the suggestions back is particularly awkward.

#### Decision

Reopen the editable Folder field's closed list on a click while it already has focus. Give the Repository field the same
behavior.

#### Why

Whether a field still happens to have focus is a poor reason for a familiar interaction to stop working. This happens
after an ordinary pick or Escape, without any unusual timing.

The Folder field already supports reopening with either arrow key or typing. The Repository field has the same missing
click behavior and even ignores arrows while its list is closed. Both use the same underlying dropdown mechanism as
Model.

Share the reopening behavior while respecting what each field edits. In particular, preserve the folder path, existing
filter and normal caret placement. Opening the list should highlight nothing and should never change the destination.

#### What the user would still run into

Clicking to position the caret after dismissing the suggestions will also reopen them. That can be mildly distracting
when editing a path. A separate dropdown button could distinguish those intentions, but it would add another control to
a crowded form. Escape already gets the list out of the way.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm in the launcher's Folder field, pick a recent folder from its dropdown (or press Escape to dismiss the list), and
then decide I want a different folder or Home. Focus is still in the Folder field, so I click inside the box to reopen
the dropdown—just as I do in the Model field right below it. Nothing happens, even if I click repeatedly, until I press
Down or click outside and back.

#### Decision

Plan a small follow-up so clicking inside the already-focused Folder field reopens its closed dropdown list, matching
the Model field.

#### Why

Picking a folder closes the dropdown while leaving focus in the Folder field (`choose_folder` in `folder_list.rs`),
reproducing the exact dead-click trap the maintainer already decided to fix on the Model field
(`model-list-does-not-reopen.md`). Two dropdown text fields in the same form should respond the same way to a click
(principles 4 and 12).

The implementation is tiny and proven: `model_field.rs` already uses `capture_any_mouse_down` with a deferred check to
reopen a closed list when the field is focused, and adding the same wrapper around `launcher-folder` in `view.rs` adds
no subtle state (unlike the Model field, `folder_focused` does not wipe text).

#### What the user would still run into

If I dismiss the Folder dropdown with Escape and then click inside the box only to move the text cursor and edit the
path, the dropdown reopens below the field. Removing that would require a separate chevron toggle rather than reopening
on click, which isn't worth the extra chrome; it is small because the dropdown floats below the input without stealing
focus or blocking editing, and typing already reopens it anyway.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I click "Set up and launch". Before the setting is saved, normally an instant, I would have to go to the command field,
move down to a recent setup that can't be used and press Enter. I can't picture doing that by accident. If I did, the
session that starts is the one I had just asked for. If I'd changed my mind, I'd close the launcher or change something,
and both already stop the launch.

#### Decision

Leave it as it is.

#### Why

It needs a very short moment and an unlikely action inside it. The result is a launch the user explicitly requested,
with the setup they were shown. Nothing they didn't agree to starts, and no work is lost beyond what they had already
accepted.

The best argument for changing it is consistency, because a refused press ends the other kinds of waiting launch. The
code change would be small. But it adds one more interaction to a part of the launcher that already has many timing
rules, and a realistic user gets nothing from it.

#### What the user would still run into

The launcher can show why a recent setup was refused and then start the earlier launch anyway. Nothing fundamental
requires this. Having the refused press also end that launch would remove it. A typical user would never meet it.

#### Doubts

A slow request to another host might stretch the save to several seconds. The unlikely action would still be needed.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I click "Set up and launch". The question stays on screen while the setting saves, and Launch looks busy. To hit this I
would have to go to the command field, move down to a recent setup that can't be used and press Enter, all before the
save ends. If I'd changed my mind, I'd close the launcher or change something, and both already stop the launch.

#### Decision

Leave it as it is.

#### Why

The session that starts is the one I had just asked for, in the form I'd seen. That includes replacing the old session,
which I'd accepted with the warning in view. The later message says only that the recent setup can't be used. It doesn't
say that my first launch was canceled.

The fix would need its own way to end a launch without an edit, plus wording for it. That is more rules in an already
intricate part of the launcher, for a sequence I can't picture anyone doing.

#### What the user would still run into

The launcher can refuse a recent setup and then start the earlier launch. Nothing fundamental requires this. Ending the
launch while keeping the save would remove it. A typical user would never meet it.

#### Doubts

A save queued behind a slow host could last several seconds. The unlikely action would still be needed.

#### What changed

My answer didn't. Member B's strongest point is that Replace with can delete the session I was looking at. But I'd
explicitly approved that moments earlier, and the screen still shows it under way. The other waiting launches differ
here, because they look as if nothing is pending. Member C is also right that the simple code change would falsely say
my settings changed while saving. My first answer called this fix small, and that was too optimistic.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I click “Set up and launch”. While the form is still there, I reconsider and try to start a recent setup instead.
Farhelm refuses it. Then the first session starts anyway.

In Replace with, that can mean the session I was looking at gets deleted after I've just been told my later choice
couldn't be used. I'd want to know exactly what was saved and whether anything is still going to start.

#### Decision

A refused Enter that would have launched a recent setup should cancel any earlier launch still waiting for a setting to
save. Finish the save, report its outcome and require a fresh launch press.

#### Why

The earlier answer was deliberate, but the later launch attempt was deliberate too. Farhelm already treats that later
refusal as withdrawing a launch waiting for a checkout or Restart setup check. The distinction between checking and
saving is invisible to me.

The timing window is narrow, but the consequence can be substantial. The launcher already separates the setting write
from permission to continue launching. Preserve that separation and make sure a failed save remains visible even after
the launch is canceled.

Apply the same rule to a pending launch after “Start, and don't ask again on this host” in the YOLO question. It has the
same problem.

#### What the user would still run into

An accepted setting write can still take effect. I explicitly requested that change, and undoing it automatically could
overwrite a later choice. A launch already submitted is beyond this cancellation rule.

Merely browsing results or attempting a choice that only fills the form shouldn't count as a new launch attempt.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I click “Set up and launch”, and the launcher stays open. After waiting, I try a recent setup instead. Farhelm tells me
it can't use that setup. Then the original session starts anyway.

I'd be particularly concerned in Replace with, where the earlier launch can delete my existing session. I'd expect a
refused second launch attempt to leave me in control of what happens next.

#### Decision

Cancel the launch half of a pending “Set up and launch” when a later launch attempt is refused. Finish the setting save
and report its actual outcome. Apply the same rule to the permanent YOLO answer.

#### Why

The original launch was authorized. The question is whether that authorization should survive a subsequent attempt to
launch something else. Farhelm already answers no during the other waits.

The save normally finishes quickly, but ordered requests can delay it behind unrelated host work. Closing the launcher
isn't an available escape during the save. The form remains editable.

Member C correctly identifies a complication. Reusing the edit path directly would falsely report that the settings
changed. Retain the pending save and record that its launch was withdrawn. The existing neutral acknowledgment, “Restart
setup saved. Press Launch when you're ready,” already fits.

#### What the user would still run into

An accepted setting change can still take effect. The user requested it, and canceling an unsubmitted launch cannot
reliably reverse a separate accepted write. A launch already submitted likewise falls outside this rule.

#### Doubts

None.

#### What changed

I underestimated the work needed to preserve truthful save feedback. That additional state is justified by the possible
replacement of an existing session. I also checked Member A's suggested escape. Closing is deliberately blocked during
the save.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I'm setting up Restart for Grok Build 2.x or Antigravity for the first time and click "Set up and launch." While Farhelm
is saving that setting—normally an instant local write—I would have to move focus back to the empty search box, arrow
down to an unusable recent setup, and press Enter on it before the save finishes. If I somehow pulled all of that off in
time, I'd see why that recent setup was refused, and then the session I had just asked "Set up and launch" to start
would launch anyway. It's hard to picture a real user doing this.

#### Decision

Leave it as is for good.

#### Why

This takes an extraordinary pileup of events: a one-time setup prompt on two specific agents, an unusually slow local
preference save, and the user deliberately navigating back to the search box to press Enter on a disabled or stale
recent setup during that narrow window. Even if it happened, the session that starts is the exact one the user just
authorized with "Set up and launch" (principle 8).

The fix also isn't as trivial as calling `retire_hook_answer` from `drop_waiting_launch`: in `hook_question.rs`,
clearing `hook_question` during `hook_write_in_flight` makes `continue_launch` set `hook_setup_saved = Some(true)`,
which falsely tells the user "your session settings changed while saving" even though the refused setup changed nothing.
Fixing it cleanly requires extra retirement state, interaction checks with `search_box.refusal` and `yolo_in_flight`,
and another spec revision—complexity not justified by the scenario (principle 7).

#### What the user would still run into

If a preference save is delayed (for instance, queued behind a slow host command) and the user navigates to the search
box and presses Enter on an unusable recent setup mid-save, the original "Set up and launch" still launches after the
refusal shows. Avoidable by tracking a non-edit retirement state on an in-flight hook save; small because almost no user
will hit this sequence and nothing unauthorized launches.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I'm setting up Restart for Grok Build 2.x or Antigravity for the first time and click "Set up and launch." The inline
prompt stays visible while saving, and the main launch and form-reset buttons are disabled. While watching that quick
save finish, I would have to move focus back to the empty search box, arrow down to a recent setup that can't be used
(which in Replace with is visibly greyed out), and press Enter on it—instead of editing a field or closing the launcher,
both of which already cancel the launch. Even if I did, the session that starts is the exact one I had just explicitly
confirmed with "Set up and launch."

#### Decision

Leave it as is for good.

#### Why

Member B's strongest point is that in Replace with the earlier launch deletes the existing session, and that checking
vs. saving looks invisible. Checking `prompt.rs` (`Inline::in_flight`) and `view.rs` (`answer_saving`) shows saving is
_not_ invisible: the inline prompt stays visibly open in its busy saving state with Launch, Reset, Undo, and Save as
template disabled, and Replace with's recent setups are visibly greyed out. Anyone reconsidering a replacement would
close the launcher or edit a field, which already cancels it.

Meanwhile, fixing this cleanly across both `hook_question.rs` and `yolo_question.rs` isn't a trivial reuse of
`retire_hook_answer`: clearing `hook_question` during a save makes `continue_launch` set
`hook_setup_saved = Some(true)`, which falsely tells the user "your session settings changed while saving." Avoiding
that requires new non-edit retirement states, keeping failed saves visible alongside `search_box.refusal`, and another
rule revision—complexity not justified by an unrealistic sequence (principles 7 and 8).

#### What the user would still run into

If a preference save is unusually delayed and the user navigates to the search box and presses Enter on an unusable
recent setup mid-save, "Set up and launch" still launches after the refusal shows. Avoidable by adding a non-edit
retirement state on in-flight hook and YOLO saves; small because virtually no user will hit this while watching a busy
save prompt, and nothing unauthorized launches.

#### Doubts

None.

#### What changed

Held Option A. Member B's Replace-with concern didn't change my mind because the user has already explicitly confirmed
the replacement on an inline prompt that visibly stays busy while saving, recent setups in Replace with are visibly
disabled, normal cancellation paths already work, and fixing both hook and YOLO saves cleanly adds real state complexity
to avoid a false "settings changed" message.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I press Enter on Grok Build. In the instant before it launches, Farhelm fills in the default folder, and I click Grok
Build again. It says the launch was canceled because I changed the setup. I might think "did I?", then look at the form
and press Launch. I had just clicked something, so the message wouldn't even seem strange.

#### Decision

Leave it as it is.

#### Why

Three things have to happen in order within a normally very short check. The outcome is safe: nothing launches in a
folder I hadn't seen, and the message tells me what to do next. Only the word "you" is wrong.

Tracking who made each change would add state to the launcher for the sake of one word. That isn't worth it.

If someone edits this message for another reason, "because the setup changed" would be true in every case and need no
tracking. I wouldn't schedule work for it.

#### What the user would still run into

A cancellation message that very occasionally blames them for a change Farhelm made. Nothing fundamental requires it,
and the neutral wording above would remove it. A typical user wouldn't meet it or be bothered by it.

#### Doubts

The maintainer has generally wanted untrue messages fixed, and the neutral wording is nearly free. I still think this
falls below the line.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I press Enter on Grok Build and then click it again. Farhelm says the launch was canceled because I changed the setup,
although Farhelm had filled in the folder itself. I'd hardly care, but I'd look for a change I never made. "Because the
setup changed" would send me to check the form, which is what I need to do.

#### Decision

Say "Launch canceled because the setup changed. Review it and launch again when you're ready." Use the same neutral
wording in the combined line that also mentions a dropped template. Don't track who made the change.

#### Why

The case is very rare and harmless, so it doesn't deserve work of its own. But other launcher edits are being planned
anyway, and this is only a wording change. It is true in every case and no less clear after an ordinary edit. A
neighboring message already says that the session's setup "changed before it could launch", so the two would match.

The maintainer chose to fix every untrue message with its smallest correction, and this is that correction.

#### What the user would still run into

The message doesn't say what changed. Nothing fundamental requires that. Comparing the two setups and naming the
difference would remove it. Few users would mind, because they have usually just made the change themselves and the form
shows the current values.

#### Doubts

None. If the other launcher follow-ups weren't happening, I'd leave it.

#### What changed

I had already said the neutral wording was right if someone was editing this area anyway. The proposal meets that
condition. Member C showed the case is even rarer than I thought, which argues against tracking but not against two
better words.

Option: other Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I press Enter on an agent, wait, and click it again because nothing seems to be happening. Farhelm says I changed the
setup. I didn't. I'd wonder whether I accidentally changed a permission or selected another folder.

I'd appreciate knowing that the launch was canceled and that I should check what the form now shows.

#### Decision

Use neutral wording for the cancellation, such as “Launch canceled because the setup changed. Review it and launch again
when you're ready.”

#### Why

The sequence is uncommon. A launch must be waiting, the default folder must settle during that wait, and another action
must make Farhelm notice the difference before the check finishes. Nothing launches with the wrong destination.

That makes tracking the origin of every change unnecessary. It doesn't justify keeping a misleading sentence when
removing two words would make it accurate.

The current cancellation path compares the draft with what it held at the press. That establishes that something
changed. It doesn't establish who changed it. The neutral wording works for ordinary edits too.

#### What the user would still run into

The message wouldn't identify exactly which setting changed. Someone who didn't see the folder update might have to look
over the form. Removing that limitation would require identifying and describing the differences between the two setups.

Most cancellations follow an edit the user just made. In the unusual automatic-update case, the current folder is
visible and no launch has gone out. I wouldn't build a detailed change explanation for that alone.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I press Enter on an agent and click it again while I'm waiting. Farhelm says I changed the setup. I might wonder whether
the second click changed something I hadn't intended.

The important information is that nothing launched and I should review the current setup before trying again.

#### Decision

Change the message to “Launch canceled because the setup changed. Launch again when you're ready.” Include it with the
other launcher follow-ups.

#### Why

The other members make a convincing case that this sequence is extraordinarily unlikely. A connected host waiting for
its default folder normally refuses the original press immediately. The automatic change requires considerably more
unusual circumstances.

That rules out investing in tracking who changed the setup. It leaves a straightforward wording correction that is
accurate for every cancellation using this message.

The maintainer's earlier decision on misleading messages favors making the smallest correction that makes them true.
This one needs no new behavior, timing rules or state.

#### What the user would still run into

The message won't identify exactly what changed. A user who missed an automatic folder update might need to inspect the
form. Identifying the particular difference would require comparing and explaining the relevant settings.

That limitation is small. Almost every cancellation follows an edit the user just made, and the exceptional case still
leaves the current setup visible.

#### Doubts

None.

#### What changed

The sleeping-host explanation makes the case for a dedicated fix even weaker than I initially thought. Member A's
suggestion to use neutral wording when editing the launcher is exactly the opportunity available here. I'd take it.

Option: other Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I'm starting a session on a sleeping host that can wake on demand, press Enter on Grok Build 2.x or Antigravity while
Farhelm is still checking its Restart setup, and in that brief moment the sleeping host happens to wake, connect, and
update the default folder automatically from history—and I then click that exact same agent button again before the
setup check finishes. Farhelm safely cancels the launch because the folder changed, but says "because you changed the
setup" even though Farhelm updated the folder. I can barely imagine this happening in practice, and nothing wrong
launches.

#### Decision

Leave it as is for good.

#### Why

Checking `request.rs` (`draft_refusal`) shows this cannot even happen on an ordinary connected host: while waiting for
the default folder (`folder_default_waiting`), Launch is refused immediately and never stored as a `PressDuringRead`. It
requires four unlikely events in exact order: a sleeping resumable host, Grok Build 2.x or Antigravity, the host waking
and settling its launch history during the quick setup-setting read, and the user clicking the same already-chosen agent
button again before the read returns.

Even then, Farhelm does the safe thing—canceling the launch rather than starting in an unseen folder—and the only flaw
is blaming "you" in the cancellation line. Under principle 8, this four-way race with a harmless wording quirk does not
justify extra state or code churn.

#### What the user would still run into

In that rare four-way timing sequence, the safe cancellation notice says "because you changed the setup" instead of
attributing the change neutrally. Avoidable by refreshing `PressDuringRead::draft` when `settle_folder_default` updates
the folder (mirroring `draft_at_pick` in `view.rs`), letting `launch_after_read` emit the neutral setup-changed message;
small because virtually nobody will encounter it and nothing wrong starts.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I press Enter on Grok Build 2.x or Antigravity while Farhelm is still checking its Restart setup. On a sleeping host
that happens to wake and update the default folder automatically right then, clicking that same agent again safely
cancels the launch—but tells me it was canceled "because you changed the setup," even though I didn't change anything.
Using neutral wording ("because the setup changed") tells the truth in that rare case and reads just as clearly when I
did make an edit.

#### Decision

Change the cancellation line to neutral wording—"Launch canceled because the setup changed. Launch again when you're
ready."—bundled into the launcher follow-up, with no new change-tracking state.

#### Why

In Round 1, I rejected Option B because tracking who caused each draft change is not worth the complexity for a rare
four-way sleeping-host race. Member B's neutral wording removes that tradeoff completely: `LAUNCH_CANCELED` in
`launcher/view.rs` is a single shared constant (and all existing tests assert against the constant rather than a
hardcoded string). Removing "you" is a one-line, zero-complexity edit that makes the message accurate for both automatic
updates and user edits, matching principle 8 ("unless the fix is extremely simple") and
`2026-12-24-messages-tell-the-truth.md`.

#### What the user would still run into

The cancellation line still doesn't name which specific field changed. Removing that would require diffing draft
snapshots to describe the difference; it is small because almost all cancellations follow the user's own edit, and in
the rare automatic case the updated folder is visible in the form right above.

#### Doubts

None.

#### What changed

Changed from Option A to `other`. Member B's insight—that neutral wording fixes the untrue claim in one line with zero
tracking state, bundled into the launcher follow-ups we are already scheduling—eliminates the complexity objection that
drove my Round 1 answer.

Option: other Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I usually start work by picking one of my recent setups beside the form. Today my host is offline, or its history failed
to load, and the Recent section is simply missing. I'd think Farhelm forgot my setups, and I might rebuild one by hand.
I'd want it to say that the host isn't connected, or that loading failed, with a way to try again.

#### Decision

Show the reason where the recent setups would be: the host isn't connected, or loading failed, with Retry. Show a
loading line only if loading takes noticeably long. A host that really has no recent setups still shows no section.

#### Why

An offline host is ordinary, and this list is a main way to start a session. Templates in the same column already
explain themselves, and so does the search now. The maintainer has settled the principle twice: messages should be true,
and failures shouldn't be silent. Another triage round would only ask it again.

The launcher already knows each of these states, so this is mostly display plus Retry, and one rule needs a sentence.
The Folder dropdown has the same fault: it says "No recent folders" when the history wasn't read. That is a separate
queue item, and one change should fix both.

#### What the user would still run into

While a host is offline, its earlier setups are explained but not listed. Nothing fundamental requires that, because
Farhelm keeps this history itself. Listing them would take a safe way to tell that the host is still the same
installation. Few users would mind, since they can't launch there until it reconnects.

#### Doubts

A loading line that flashes on every opening would be worse than none.

Option: C Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I open New to repeat yesterday's setup. Templates are there, but Recent has disappeared. I don't know whether I picked
the wrong host, Farhelm forgot my history, or I should wait.

I might spend time recreating the setup, including its model and permissions, when all I needed was another attempt to
load it.

#### Decision

Show loading, disconnected and failed-read status beside the form, with Retry for failed reads. Keep any usable recent
setups visible and explain when the list is incomplete.

#### Why

The side column is where I normally discover and reuse setups. Requiring me to know about `recent:` before I can find
out what happened defeats that purpose.

There are two independent histories. Launches into new environments can still be available when the selected host is
offline. Some previously loaded checkout setups can also remain usable while that host sleeps. A blanket message saying
no setups are available would be wrong.

The launcher already distinguishes the read states for search. Reuse those facts, retaining the existing protection
against late answers from a previous host. Retry should refresh the missing history without resetting the form, moving
focus or replacing a folder the user has chosen.

Keep the Recent heading absent when a successful read genuinely has no matching rows.

#### What the user would still run into

Farhelm cannot establish fresh history for a disconnected host until it reconnects. Retry cannot fix an unavailable
connection. Explain that distinction and refresh automatically when the host returns.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

I open the launcher for a host that is offline, reconnecting, or whose launch history failed to load, and look at the
side column where my recent setups normally sit above Templates. The Recent section has vanished completely with no
explanation, while Templates in the same column clearly reports when it can't load. I have no way to tell whether my
history was lost, is still loading, or failed—and after a failure, no Retry button to recover without closing and
reopening the dialog.

#### Decision

Plan a follow-up to show loading, offline, and failure status—with a Retry button on failure—in the side column's Recent
section, matching search and Templates, while still keeping the section hidden when history loaded cleanly and has no
matches.

#### Why

An offline or reconnecting host is an everyday state, and silently hiding a user's recent setups leaves them guessing
whether their history is gone (principle 5 and `2026-12-24-no-silent-failures.md`). Leaving this back in the review
queue (Option B) only defers a clear, already-investigated gap for duplicate triage when this plan already built the
exact state tracking needed (`host_history_state` and `environment_history_state` in `history.rs`) and we are already
planning launcher follow-ups.

The fix is well contained in `launcher/view/search/start.rs`, `recents.rs`, and `history.rs` (adding a retry trigger on
`LaunchHistory`, updating `R-CHJ9S` to distinguish unread history from zero matches, and ensuring loaded new-environment
setups still appear alongside a host-offline/failed note).

#### What the user would still run into

In a narrow window where the side column is hidden, the status and Retry button aren't shown there; users see the status
only via `recent:` search and still must reopen the launcher or switch hosts to retry. That is avoidable by also
exposing Retry in search's failure state, and small because narrow windows hide the side column by design. Separately,
the Folder dropdown still says "No recent folders" when history is unread, which is already tracked in the review queue.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I use the launcher as before: search, pick a model, press Enter. The changes match what I'd expect. The one other thing
I might notice is pressing Launch on Grok Build or Antigravity while another host is slow. Nothing shows that my press
is waiting, and then the session starts.

#### Decision

Nothing more is needed beyond the follow-ups in Q1, Q2, Q3 and Q6.

#### Why

I looked through the plan, the report and the commits for anything not raised here:

- **The silent wait after Launch** is already in the review queue with a proposed fix. It needs a slow host at the same
  moment and ends by itself, so ordinary triage is the right place.
- **"farhelm" choosing an earlier setup when no folder matches** follows from the approved order. It only fills in the
  form and doesn't launch, so a wrong pick is visible and easy to change.
- **Enter in Replace with now replacing the session** was approved by the maintainer, and it uses the warning shown at
  the press.
- **The five changed rule texts** describe existing behavior or the fixes made here. I found nothing in them that
  changes a decision.

The Repository field's dead click and arrow keys weren't in the report. I put them in Q3, where they belong.

#### What the user would still run into

The silent wait described above. Nothing fundamental requires it, and a line such as "Checking Restart setup" would
remove it. It concerns two agents and needs a slow host, so a typical user would rarely see it.

#### Doubts

I read the code and the test reports but ran nothing.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I ran Antigravity (Farhelm) in project A yesterday. Today I'm setting up project B, type "farhelm" to choose that agent
and press Enter. My folder, model and permissions change to yesterday's. Typing "claude" just picks Claude.

Separately, I press Enter on Grok Build while a host is slow. Nothing shows that my press counted, and up to twenty
seconds later a session starts.

#### Decision

- **(1) Include it.** A recent setup comes before the agent only if something other than "(Farhelm)" in its agent's name
  matches, such as its folder.
- **(2) Include it.** Show "Checking Restart setup…" while a press waits, and stop this check from waiting behind slow
  hosts.
- **(3) Include the Folder dropdown only**, as part of Q6. Leave the model messages in ordinary triage.

#### Why

- **(1)** This would happen daily to anyone who uses that agent. Folders and setups were put first for people looking
  for something called "farhelm", and an unrelated setup isn't that. It belongs in the Q1 change. If both kinds of setup
  match, the one that matches by its own words must come first.
- **(2)** This update removed the only sign of the wait. Launch used to look busy, and now it looks unpressed while a
  launch is pending. In Replace with, that launch also deletes the old session. The maintainer has called waiting for
  something unknown in the background "extremely infuriating", even once or twice.
- **(3)** The Folder dropdown reads the same history as Q6. The model messages come from a different list, this update
  didn't cause them, and the form already shows that failure with Retry.

#### What the user would still run into

Until triage, a model search can say "No model matches" after the list failed to load. Nothing fundamental requires
that, and the queue item describes the fix. The form shows the real error, so few users would be misled for long.

#### Doubts

Reading the Restart setting independently could let it overtake a save made just before. That should at worst ask an
unnecessary question, but the plan must check it.

#### What changed

I moved from A to B. Member C is right about (1), and I was wrong to dismiss it as easy to undo: it replaces several
choices at once and recurs. On (2), I rechecked the change and found that it removed the busy look, so this is partly a
consequence of the update and not only an old queue item.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I press Enter on Grok Build while a remote folder is being checked. The launcher looks unchanged. I can't tell whether
my key was ignored or whether a session might still start. That's especially uncomfortable in Replace with.

I also expect the folder dropdown and model search to tell me when their suggestions couldn't be loaded.

#### Decision

Show when a launch is waiting for the Restart setup check. Include the outstanding misleading folder and model messages
in the follow-up, using the existing review items.

#### Why

The newly remembered press can survive a noticeable wait. The Restart setting read shares an ordered queue with folder
checks, which can wait up to twenty seconds for a host. The launcher deliberately leaves the button looking available
and records the press without showing anything. A short “Checking Restart setup…” status would make the pending action
clear. Clear it on cancellation, refusal, a question opening or submission.

The Folder dropdown still says “No recent folders” while history is loading, unavailable or filtered to zero matches.
Model search can still report no match after a failed catalog read, and the Model field can show a misleading zero
count. The related queue items should be updated against the landed behavior.

I'd retain the approved priority for usable recent setups matching `farhelm`. The result identifies the setup, and
accepting a typed search result only fills the form. `harness:farhelm` remains an unambiguous shortcut.

I found no further decision needed on the report's rule clarifications, release wording or unrelated validation
leftovers.

#### What the user would still run into

A slow folder check could still delay launch. Separating independent reads would reduce that avoidable wait, but
requires checking ordering against pending setting writes.

#### Doubts

Whether showing progress alone is enough for users who regularly work with slow hosts.

Option: B Confidence: confident Limits: avoidable

### Q7: B, final answer

#### As the user

Yesterday I used Antigravity (Farhelm) in one project. Today I open New in another project and type `farhelm` to choose
the same agent. Enter brings back yesterday's folder, model and permissions. If I had chosen a new sandbox, I could even
find myself back on an existing host.

I'd also want to know when a launch is waiting and whether Farhelm actually managed to read the suggestions it's showing
me.

#### Decision

Include all three additions. Correct the ranking of unrelated recent setups, show when a launch is waiting for Restart
setup, and fix the misleading Folder and Model messages.

#### Why

1. **Ranking.** A recent setup matching only through its agent's parenthetical suffix has no stronger claim to the query
   than the agent itself. Put genuine folder and setup matches first, then the agent, then those incidental matches.
   Preserve explicit `recent:` searches. Fold this into Q1 and revise the ranking rule.
2. **Pending launch.** A slow folder check can delay the setting read by twenty seconds. Show “Checking Restart setup…”
   while a launch press is remembered. Keep the existing queue item for any further work on request ordering.
3. **Unread suggestions.** Extend Q6's history feedback to the Folder dropdown. Distinguish an unread model catalog from
   a genuine miss or zero models, using the existing queue items. The landed Model field already reports failed family
   lookups on Enter.

I see no further decision needed on the rule clarifications or landing notes.

#### What the user would still run into

An unrelated slow request can still delay launch. Removing that delay requires separating independent requests while
preserving ordering with relevant saves. Users working on slow hosts could reasonably find that bothersome even with
progress feedback.

#### Doubts

None.

#### What changed

Member C changed my mind about ranking. I had treated every matching recent setup as equally relevant. Repeating the
agent's suffix supplies no evidence that the user wants yesterday's destination or permissions restored.

Option: B Confidence: confident Limits: avoidable

### Q7: C, first answer

#### As the user

I don't have a folder named `farhelm`, and I use Antigravity (Farhelm) as my agent. Yesterday I ran it in
`/src/project-a`. Today I'm working in `/src/project-b`, open New session (which defaults to `/src/project-b`), type
"farhelm" to pick the agent Antigravity (Farhelm), and press Enter. On my first-ever use that picked the agent; from the
second use onward, Enter picks yesterday's recent setup instead and silently overwrites my folder, model, and
permissions with `/src/project-a`—even yanking me off a new sandbox back to an old host—simply because yesterday's setup
also carries "(Farhelm)" in its agent label. Typing "claude" or "codex" never does this.

#### Decision

Fold one additional fix into the Q1 ranking follow-up: a recent setup that matches a search query only through the
parenthetical suffix of its agent name (like "(Farhelm)" on a past Antigravity (Farhelm) launch in an unrelated folder)
must not rank ahead of choosing the agent itself. Nothing else from the plan or landing notes needs new action.

#### Why

The report flagged "'farhelm' and an earlier setup" as an open question not covered by Q1–Q6. In `launcher/search.rs`,
`Row::Recent` matches against `destination_label + harness_label + model`, and `agents_last` pushes `Group::Harnesses`
below `Group::RecentSetups` unconditionally whenever the agent matched only in parentheses. That means any past
Antigravity (Farhelm) launch (and future `Codex (Farhelm)` launches) hijacks `"farhelm"` + Enter in unrelated
folders—and even in new sandboxes after Q1 fixes folders—defeating the intent of ranking `farhelm` folders and
`farhelm`-folder setups first (principle 13). Reusing the parenthetical-match check so recent setups outrank the agent
only when they match outside the agent's trailing parentheses is a small addition to the Q1 follow-up.

Everything else in the report needs no new follow-up: the five rule-text refinements preserve existing decisions, the
four related gaps are already in the review queue, the extra YOLO-saving guard is harmless, changelog naming belongs to
release curation, and launcher docs update in the next refresh.

#### What the user would still run into

None. Recent setups for unrelated folders that used Antigravity (Farhelm) remain listed right below the agent row under
Recent setups, matching how typing "claude" lists Claude above recent Claude setups, while setups in a `farhelm` folder
still rank ahead of the agent.

#### Doubts

Someone who wants `"farhelm"` to launch their last Antigravity (Farhelm) setup regardless of folder would prefer leaving
the current ranking alone, though that is inconsistent with every other agent name in search.

Option: B Confidence: confident Limits: none

### Q7: C, final answer

#### As the user

Three remaining rough edges directly affect ordinary use of what just landed:

1. After using Antigravity (Farhelm) once, typing "farhelm" and pressing Enter in another folder (or a new sandbox)
   stops picking the agent and instead overwrites my current folder, model, and permissions with yesterday's unrelated
   setup, just because its agent label contains "(Farhelm)".
2. Pressing Enter or Launch on Grok Build 2.x or Antigravity while a slow remote folder check is running leaves the
   launcher looking completely unresponsive for up to twenty seconds before suddenly launching or replacing the session.
3. Opening the Folder dropdown on an offline host, while loading, or after a failed read still falsely says "No recent
   folders."

#### Decision

Include (1), (2), and the Folder dropdown part of (3) in the launcher follow-ups, and leave the Model search/field
unread-catalog queue items in ordinary triage:

- Fold into Q1: a recent setup matching a query only through its agent's parenthetical suffix must not outrank the agent
  itself.
- Follow up on PR 7: show a short "Checking Restart setup…" status while a remembered press is waiting, and move the
  preference read off slow remote host-check queuing if write ordering allows.
- Fold into Q3/Q6: make the Folder dropdown report loading, offline, and failure states instead of "No recent folders."

#### Why

- **(1) Include**: Directly caused by PR 8 and untracked anywhere else. Members A and B note that search only fills the
  form rather than launching, but silently overwriting the user's folder, permissions, or new-sandbox placement on every
  `"farhelm"` + Enter after their first Antigravity (Farhelm) use (and future `Codex (Farhelm)`) breaks the intent of
  `R-EYQVX` and takes ~10 lines in Q1's exact function (`launcher/search.rs`).
- **(2) Include**: PR 7 just introduced the silently armed press (including destructive Replace with), and
  `read_hook_setup` shares the ordered queue with 20-second remote folder checks (`launch-dead-during-setup-check.md`).
  Showing progress while `hook_question.press.is_some()` is tiny and eliminates the silent armed launch; decoupling from
  host checks can be assessed without breaking write ordering (`R-JGR7C`).
- **(3) Split**: We are already editing `folder_list.rs` (Q3) and wiring `host_history_state` into the launcher UI (Q6),
  so fixing `"No recent folders"` (`folder-list-claims-no-recent-folders.md`) fits right in. By contrast,
  `model-search-says-no-match-after-failed-list.md` and `search-empty-message-names-missing-control.md` are pre-existing
  catalog/control-wording items outside Q1–Q6 and should stay in ordinary triage.

#### What the user would still run into

Until ordinary triage covers the remaining catalog-failure queue items, a failed model-list load still makes model
search say "No model matches" and the Model label show "0" (avoidable; small because it only occurs after a failed load
where the form already shows the error with Retry). If write-ordering constraints keep `read_hook_setup` on the ordered
queue, a slow remote folder check can still delay launch briefly, now explained by the status line (small).

#### Doubts

Someone wanting stricter scope could leave (2) in `review_feedback_queue/` for ordinary triage since it is already
tracked there, though it directly finishes PR 7's silent armed press.

#### What changed

Kept Option B and expanded it to adopt Member B's (2) and Members A and B's Folder-dropdown half of (3), while holding
firm on (1) and leaving the unrelated Model unread-catalog queue items in ordinary triage. Member B's point about a
silently armed Replace with waiting up to 20 seconds behind a folder check is compelling and directly caused by PR 7,
and fixing `"No recent folders"` reuses the exact history state and files we are already changing in Q3 and Q6.

Option: B Confidence: confident Limits: small
