# Follow-ups after keeping folders tied to their machine

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of folders-stay-with-their-machine
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Folders chosen from host history or from a template naming both host and folder now stay tied to their machine
(including with Managed checkout), leaving New container or New sandbox restores the user's typed folder, stale red
folder marks clear on reconnect, hidden characters are spelled out in New session's folder field and the session name
field of "Replace with", broken new-environment templates are refused at Save, and cloned plain-command sessions no
longer pre-tick Approvals. Four follow-up questions came out of reviewing what landed:

1. **Hidden and direction-changing characters in New session's own session name field:** New session's folder field and
   the session name fields in "Clone" and "Replace with" all spell out invisible and direction-changing characters while
   editing, but New session's own session name field still shows them raw. Should Farhelm leave New session's name field
   raw or change it to spell out those characters too?
2. **Keeping Approvals ticked after switching to another agent with the same default:** Save as template now ticks
   Approvals only when the user chose a permission level rather than leaving the agent's default untouched. Farhelm
   clears an agent's default permission level when you switch agents so one agent's default (such as YOLO) does not
   carry over to another. Because Guarded happens to be Codex's default, clicking Guarded on Codex and then switching to
   Claude (whose default is also Guarded) drops the record that you chose Guarded and falls back to Claude's identical
   passive default—so Guarded stays visibly selected, yet Save as template opens with Approvals unticked. Should Farhelm
   leave this as it is, or plan a follow-up so an explicit click on an approvals level stays ticked across a switch to
   another agent with the same default?
3. **Binding recent setup and search result clicks to machine identity:** The review noted a brief timing window where
   clicking a recent setup or search result while a host switched to a replacement machine with identical history might
   apply the folder to the new machine. Should Farhelm leave that timing window as it is or plan a follow-up to bind
   recent setup and search result entries to machine identity?
4. **Anything else needed now that this has landed:** Does anything else in what landed need a fix or follow-up?

## As the user

1. I paste a session name copied from a chat or issue—or apply a saved template—into New session, and it carries an
   invisible or direction-changing character. The folder box right above it and the same name box in "Clone" and
   "Replace with" spell it out as `<U+200B>`, yet New session's name box hides it completely, leaving me confused when
   backspacing stalls or search cannot find the session later.
2. My last session ran in YOLO, so New session opens on YOLO. I pick Codex, deliberately click Guarded to turn off YOLO,
   then decide to use Claude instead. Guarded stays visibly selected the entire time, so I click Save as template
   expecting Guarded to be saved. Because Approvals starts unticked, if I do not catch it the saved template omits
   approvals and later quick launches inherit YOLO again.
3. I click a recent setup or search result for a remote project right as the host is replaced by a different machine
   whose history happens to contain the same path. I want Farhelm to notice the row came from the previous machine and
   refuse to apply it.
4. I launch from a template that names both a host and a folder, and the launch fails, leaving the New session form open
   with its fields still filled in. While I handle other things, I replace the machine behind that host. Back in the
   open form, Farhelm warns me to choose the host or folder again and refuses to launch. Yet if I click Save as template
   on that open form, Farhelm lets me save a new template with both the replacement host and the old machine's folder
   ticked—creating a template that can later start work in a same-named folder on the wrong machine with no warning.

## Decision

1. **Hidden characters in New session's name field — confident:** Spell out invisible and direction-changing characters
   while editing in New session's session name field, matching "Clone", "Replace with", New session's folder field, and
   the template editor (so an unedited name keeps its original characters). Also check whether New session's
   conversation ID field should show hidden characters the same way unless there is a deliberate reason to keep it raw.
   - _Limits:_ Typing or pasting a literal code such as `<U+200B>` into the editable name field is interpreted as that
     character rather than literal text (avoidable only by adding an escaping convention or remembering which `<U+...>`
     codes Farhelm displayed versus what the user typed; small because ordinary session names rarely contain that
     notation and every other editable launcher field already works the same way).
2. **Keeping Approvals ticked across a same-default agent switch — tentative (recommended):** Plan a follow-up so that
   when a chosen safe approvals level (such as Guarded) survives a switch to another agent that shares the same default
   and keeps that level on screen, Save as template keeps Approvals ticked, while passive defaults stay unticked, a
   switch that changes the displayed level clears the tick, and an agent's built-in YOLO default never carries over.
   Whether a level restored from "Clone" or "Restart with" should also keep the tick across a same-default switch—or
   only hand-clicked choices should—is a minor design choice left open for that follow-up. Keeping the current rule was
   considered because the checkbox is visible before saving, but turned down because forgetting a visible Guarded choice
   makes the result depend on click order and fails toward YOLO.
   - _Limits:_ Switching through an agent that changes the displayed approvals level and then switching back still
     requires selecting the level again (avoidable by remembering discarded choices per agent; small because the changed
     level is visible on screen, moving to a more dangerous level raises a warning banner, and remembering discarded
     choices could restore a permission the user thought they had left behind). An unticked Approvals row still does not
     spell out in the Save as template panel that later launches will fall back to the last-used approvals level
     (avoidable and already tracked as a separate wording improvement; small here).
3. **Machine identity on recent setup and search result clicks — confident:** Leave as is and do not plan a follow-up.
   Recent-setup and search-result rows shown on screen already remember which machine they came from and refuse a click
   if the host has switched to a different machine, even when the replacement machine has an identical entry.
   - _Limits:_ Pressing Enter on a typed search without first using the arrow keys to select a row—right as a
     replacement machine's identical history finishes loading—or holding the mouse button down across an entire host
     replacement and history reload before the list updates on screen could still fill the form from an identical entry
     on the replacement machine (avoidable by locking the default search row and cancelling a held mouse button whenever
     the host's machine changes; small because it requires rare simultaneous timing coincidences and only fills the form
     without launching). Clicking a row right as it disappears during a host replacement simply cancels the click
     without explaining why (avoidable by remembering cancelled clicks after a row disappears; small because the user
     only has to pick again).
4. **Anything else — confident:** Plan a follow-up so Save as template applies the same machine-change check as Launch
   when an open form's folder belongs to a previous machine, preventing the mismatched replacement host and old folder
   from being saved together until the user re-chooses the host or folder (or unticks one of them). A Save as template
   panel that was already open before the machine changed keeps the original machine identity and folder it captured (so
   later launches still detect that the host moved to another machine). Nothing else in what landed needs action beyond
   items 1 and 2.
   - _Limits:_ A template that names only a folder (with no host) starts in that folder on whichever machine the user
     chooses, and cloning a sandbox or container session whose environment can no longer be identified falls back to an
     existing host (necessary, because Farhelm lacks machine or environment identity in those cases). If the host and
     folder came from two separate templates, or the user typed the folder path by hand, replacing the host does not
     raise a machine-change warning (avoidable only by guessing that independent choices belong together or blocking
     intentional cross-machine paths; small because it also requires the host to be replaced while the form is open).
     Older broken templates (missing a container or sandbox recipe, or carrying the wrong folder for a new sandbox)
     remain in the list and fail at launch until edited, and after a host reconnect a red mark for a permission-denied
     folder only reappears if launch is refused again (both avoidable—by marking templates in the list and having
     background folder checks test permissions—but small because launch refuses with a clear reason).

## Why

1. In `crates/gui/farhelm-gui/src/launcher/view/shown_text.rs`, `Input::spelling` explicitly keeps `Self::Name` raw in
   New mode while using `Spelling::Editable` in `Clone`, `ReplaceWith`, New's folder field, and (since #6325) the
   template editor. Older templates, direct pastes, and allowed invisible characters such as variation selectors can
   still enter New's name field unseen. Removing the mode guard on `Self::Name` reduces special-casing and aligns with
   the maintainer's 2026-12-24 rulings ("Fix all" and "Keep showing them"). Member A also noted `Self::Conversation` is
   the only other raw entry in that table and would benefit similarly unless there is a specific reason to leave it raw.
2. Leaving Approvals unticked after `Codex → click Guarded → switch to Claude` makes Save as template depend on click
   order (clicking Guarded before picking Claude keeps the tick; picking Codex first clears it) and fails in the unsafe
   direction toward a remembered YOLO session. The underlying rule (`R-8RFZD`, preventing an agent's default YOLO from
   bleeding across agents) does not require forgetting a chosen Guarded level that remains visibly selected after the
   switch. In `crates/gui/farhelm-gui/src/launcher/draft.rs`, `reconcile` clears `permissions_chosen` whenever the held
   permission matched the previous agent's default; because Clone and Restart with also set `permissions_chosen`,
   members outlined two clean implementation variants without weakening `R-8RFZD`: either preserve `permissions_chosen`
   when Guarded survives on screen (letting restored Guarded sessions keep the tick too, per A and B), or replace the
   boolean `permissions_chosen` with a three-state provenance enum (unset, restored, hand-chosen) so only hand-clicked
   defaults survive the switch (per C).
3. Inspection of `crates/gui/farhelm-gui/src/launcher/view/search/start.rs` and `search.rs` shows the brief's premise is
   outdated: #4684 (`6a3db5996c`) already binds drawn recent-setup clicks
   (`SetupSource::Recent(Some(Install::of(host)), setup_key)`) and drawn search-result clicks (`SearchChoice` carrying
   `history_install: Some(Install::of(host))`) to machine identity, and `take_start_choice` / `take_drawn_search_row`
   reject clicks if `Install::of(host)` changed even for identical entries (covered by
   `enter_on_a_withdrawn_empty_pane_recent_cannot_launch` and `enter_refuses_a_folder_from_the_previous_installation`).
   Moreover, clearing old history while requesting replacement history introduces a redraw frame that drops any pending
   mouse-down on the old row. Only vanishingly rare micro-edges remain (Enter on a typed query without arrowing, or
   holding mouse-down across a full replacement and async reload with no redraw).
4. Checking `crates/gui/farhelm-gui/src/launcher/view/save.rs` (`open_save_panel`) and `templates/save.rs`
   (`Candidate::from_draft`) confirms that while Launch checks `draft.folder_installation_moved(&hosts)`, Save as
   template reads the host's current install identity and the draft's old folder separately and pre-ticks both. A
   waiting failed form whose host changed machines can therefore save a permanent template pairing the old folder with
   the replacement machine, bypassing `folders-stay-with-their-machine`'s guarantee (`R-YX48Z`, `R-EJQPF`). Carrying
   `folder_installation_moved` into the Save as template path is a few lines and a test (with A noting that refusing to
   open `open_save_panel` with the existing explanation is the smallest fix, while B and C also allow saving other
   fields if the user unticks either host or folder). All eight landed commits (`69b47a855` through `f963f2156`)
   otherwise meet their goals cleanly, and agents cannot create or edit recipe/environment templates
   (`recipe_template_refusal` in `agent_requests.rs`).

## Where the members differed

- **Q4:** All three members agreed unanimously and confidently on Option B from round 1. Member A additionally suggested
  checking whether the conversation ID field should receive the same spelling treatment unless there is a reason it
  stays raw.
- **Q5:** In round 1, A (confident) and B (unsure) chose Option B while C chose Option A (confident), noting that
  `permissions_chosen` is shared with cloned sessions and worrying about adding a third flag for one visible checkbox
  click. In round 2, after the chair verified that `permissions_chosen` is also set on Clone and Restart with, C moved
  to Option B (confident) while B remained unsure on Option B—making the option unanimous (3–0) but tentative overall.
  Members still differed on scope within Option B: A restricted preservation to safe Guarded choices (allowing cloned
  Guarded sessions to keep the tick too), B preferred preserving any chosen or restored level that survives a
  same-default switch, and C preferred a three-state provenance enum so only hand-clicked defaults survive while cloned
  defaults still untick. The best argument against changing it (C's round-1 view, acknowledged by B's doubt) is that the
  Approvals checkbox is visible in Save as template before saving and a user's click on one agent may not have been
  meant for a different agent.
- **Q6:** All three members agreed unanimously and confidently on Option A from round 1 after independently confirming
  in the code that drawn recent-setup and search-result clicks already verify machine identity.
- **Q7:** In round 1, A and C chose Option A (confident) while B spotted the Save as template bypass and chose Option B
  (confident). In round 2, after the chair confirmed Save as template does not check
  `folder_installation_moved(&hosts)`, both A and C moved to Option B (confident), making it unanimous. Within Option B,
  A preferred the smallest fix (declining to open Save as template with the existing warning until host or folder is
  re-chosen), whereas B and C also allowed saving the remaining template fields if the user unticks either host or
  folder. The best argument against fixing it (noted by A) is that the sequence is rare—requiring a failed form left
  open across a host replacement followed by saving despite the on-screen warning.

## Members' answers

### Q4: A, first answer

#### As the user

I paste a session name from a chat or web page into New session, and it carries an invisible character. The name looks
normal, but later searching for it may not find it. I'd rarely hit this and would be only mildly bothered. I would be
puzzled that the folder box shows such characters while the name box doesn't, and that the same name box shows them in
Clone.

#### Decision

Show hidden and direction-changing characters in New session's name box, as the other boxes do. Do the same for the
conversation ID box, the only other one left out.

#### Why

The harm is small, but so is the fix. The launcher has one table saying how each box shows its text, and these two are
the only raw entries. Clone and Replace with already use the same name box with the spelling on, so this removes an
exception.

The maintainer chose "Fix all" for hidden text and wanted the spelling kept while editing. The finding named only the
folder and Replace with's name, which is why New's name was left out. I found no reason for keeping it raw.

A pasted conversation ID with an invisible character would probably fail to resume with nothing visibly wrong, so the
same change helps there.

#### What the user would still run into

- Typing `<U+200B>` literally as a name means the character, not the text. Removing this would need a way to escape the
  spelling. Small, because almost nobody names a session that, and the other boxes already work this way.

#### Doubts

I didn't find a stated reason for the conversation ID box being raw. If there is one, change only the name.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I paste a session name from an issue or apply a template somebody prepared for me. It looks like `release-review`, but
contains an invisible character. I only discover that when I see the saved session elsewhere or try to find it again.

I would expect New, Clone and Replace with to show me the same name in the same way.

#### Decision

Spell out invisible and direction-changing characters in New's session name, including pasted and template-supplied
names. Keep them visible while editing and preserve the original value when untouched.

#### Why

The source confirms that New explicitly uses a different display rule from Clone and Replace with. The template editor's
newer restrictions reduce the number of ways hidden characters can arrive, but older templates and direct pastes remain
relevant.

The existing shared display and editing functions already handle these characters. Extending their use to New is
straightforward and follows the maintainer's decision to keep spellings visible after an edit.

It also prevents the confusing experience of seeing an invisible character identified in the template editor and then
watching it disappear when the template fills New.

#### What the user would still run into

Typing or pasting the exact spelling `<U+200B>` into the editable name would stand for the corresponding character.
Editing a loaded name containing that literal text can have the same effect.

Distinguishing literal spellings would require an escaping convention or tracking which spellings Farhelm inserted. I
would keep the existing convention across these fields. Someone deliberately naming a session after a Unicode character
could notice it, but ordinary project names seldom contain that exact notation.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I open New session and paste a session title copied from an issue, chat message, or pull request—or I apply a template
that includes a session name. If the text contains an invisible or direction-changing character, New session's folder
field right above it spells it out as `<U+200B>` or `<U+202E>`, and Replace with's and Clone's session name fields do
too. Yet New session's own session name field hides those characters completely. I can't tell why the cursor stalls when
backspacing, text can reorder misleadingly, or launch fails because of a character I cannot see. I expect the session
name field to behave the same way everywhere in the launcher.

#### Decision

Fix New session's session name field so it spells out invisible and direction-changing characters while editing,
matching Clone, Replace with, New session's folder field, and the template editor.

#### Why

Leaving New session's name field raw is a gap with no user-facing rationale: Clone, Replace with, New's folder, command
fields, custom flags, edited prompts, and (since #6325) the template editor all spell hidden characters out immediately.
Templates saved before R-MHSFN—and even current templates containing allowed characters like variation selectors—can
still load invisible characters into New's name field unseen.

Closing this gap is tiny and actually reduces complexity: in `launcher/view/shown_text.rs`, `Input::spelling` currently
has a mode guard restricting `Self::Name` to `Clone` and `ReplaceWith`. Removing that guard makes `Self::Name` uniformly
`Spelling::Editable`, aligning with the maintainer's "Fix all" and "Keep showing them" rulings and fixing the pattern
rather than leaving an arbitrary exception.

#### What the user would still run into

- Typing a literal code like `<U+200B>` into New's session name field will be interpreted as that character. Avoidable
  only by keeping two meanings for codes, which the maintainer already rejected for every other editable launcher field;
  small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

New session opens on YOLO because I used it last. I pick Codex, click Guarded, then decide on Claude. It still says
Guarded. I choose Save as template and may not notice that Approvals is unticked. Later the template starts in YOLO,
because a template without approvals uses whatever I used last. I chose Guarded and never changed my mind.

#### Decision

If I clicked an approvals level and the new agent still shows that level, it stays my choice and Approvals stays ticked.
If the switch changes the level, it is no longer my choice.

#### Why

The rule about defaults exists so that one agent's default YOLO doesn't follow me to another agent. It shouldn't erase a
click on a level that is still on screen.

Today the result depends on order. Clicking Guarded and then picking Claude keeps the tick. Picking Codex, clicking
Guarded and then picking Claude loses it. No user could guess why.

The failure also leans the unsafe way. A saved Guarded protects me, while a missing one can become YOLO.

The fix is tiny: drop one condition where the switch decides whether the mark survives, and adjust the rule text.
Launching doesn't change, because only Save as template reads this mark. A level nobody clicked still starts unticked.

#### What the user would still run into

- Switching to an agent whose default differs can still replace my level and clear the tick. Carrying Guarded across
  would change the agent-switch rule itself. Small, because the new level shows, and a move to a more dangerous one
  raises a red banner with Undo.

#### Doubts

Many hosts ask before a YOLO launch, which softens the harm. An unticked Approvals row also doesn't say what the
template will use instead. That is queued separately.

Option: B Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

New session opens on YOLO because I used it last. I pick Codex, click Guarded, then decide on Claude. It still says
Guarded. I choose Save as template and may not notice that Approvals is unticked. Later the template can start in YOLO,
because a template without approvals uses what I used last.

#### Decision

If Guarded was chosen and the new agent still shows Guarded, Approvals stays ticked. If the switch changes the level, it
is unticked. A YOLO that was only the previous agent's default still isn't carried over.

#### Why

The rule about defaults exists so that YOLO doesn't follow me from an agent that starts that way. Forgetting a chosen
Guarded that is still on screen serves nothing, and it fails in the unsafe direction.

It also depends on order. Clicking Guarded before picking any agent keeps the tick, while clicking it after picking
Codex loses it.

No third marker is needed. Among current agents, those that share a YOLO default either offer only YOLO or are Goose,
which doesn't offer Guarded. So keeping the mark for Guarded alone covers every real click. It is one condition and a
rule edit, and launching doesn't change.

A cloned Guarded session would also stay ticked after such a switch. That's fine: the maintainer already has Clone start
ticked, and the level hasn't changed.

#### What the user would still run into

- Switching to an agent without my level replaces it and clears the tick. Remembering it per agent would remove this,
  but could bring back a level I had left. Small, because the new level shows, and a more dangerous one raises a banner.

#### Doubts

A future agent with several modes and a YOLO default would need this looked at again.

#### What changed

C and the chair's fact corrected my fix. I had said to drop the condition entirely. That would also tick YOLO when a
cloned Pi session is switched to Goose, although nobody chose it. Limiting it to Guarded avoids that. C's "one visible
click" doesn't persuade me, because missing it can later mean YOLO.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I deliberately choose Guarded, then decide Claude would suit the task better than Codex. Guarded stays selected
throughout. When I save the setup, I expect my choice to be included.

If I overlook the unticked box, a later quick launch could inherit YOLO from an unrelated session. On a host where I
have disabled confirmation, I might never see that change before the agent starts.

#### Decision

Keep Approvals ticked when I explicitly chose the level and the new agent has the same default. Leave it unticked when I
never chose a level or the switch actually changes it.

#### Why

There is a meaningful difference between seeing Guarded and choosing Guarded. Switching agents without changing the
displayed level gives the user no indication that Farhelm has forgotten their choice.

The existing switching rule has a good reason. An agent that defaults to YOLO must not carry that default into an agent
that normally starts Guarded. Keep that rule for determining the launch permission. Remembering an explicit choice for
the save checklist when both defaults agree does not require weakening it.

The checklist should also explain that excluding Approvals leaves later launches free to use a remembered setting.

#### What the user would still run into

Switching through an agent that cannot keep the chosen level and then switching back would require choosing it again.
Remembering discarded choices separately for each agent would remove that inconvenience, but could also restore a
permission the user thought they had left behind. The changed level is visible.

#### Doubts

A user might reasonably intend their choice only for the first agent. The visible checkbox lets them express that, but
the existing rule is defensible too.

Option: B Confidence: unsure Limits: small

### Q5: B, final answer

#### As the user

New opens with YOLO remembered from an earlier launch. I choose Codex, explicitly select Guarded, then switch to Claude.
Guarded stays selected throughout.

I save this setup expecting Guarded to be included. If I overlook the unticked checkbox, a later quick launch could use
YOLO again, potentially without asking me.

#### Decision

Keep Approvals ticked when a deliberately chosen or restored approvals level survives a switch to another agent with the
same default. A passive default stays unticked, and a switch that changes the level clears the tick.

#### Why

The purpose of clearing an agent's default is to prevent an unwanted permission from crossing to another agent. That
protection should remain intact.

The checklist answers a separate question about whether the displayed choice belongs in the saved template. The
maintainer already decided that a recorded permission restored through Clone counts as the user's choice. I would apply
that reasoning consistently when the displayed level survives a switch, including for Restart with and recent setups.

This avoids adding another flag to distinguish hand-clicked choices from restored ones. It changes checklist behavior
without changing which permission the launcher selects.

#### What the user would still run into

Switching through an agent that changes the level, then switching back, would require choosing it again. Remembering
discarded choices separately could restore a permission the user thought they had left behind. The change is visible
when it happens.

#### Doubts

Whether a restored default should survive an agent switch is a genuine judgment call.

#### What changed

C correctly identified that the simpler change also affects clones. I think that is desirable given the maintainer's
earlier decision. A's example also shows why the order of choosing Guarded and choosing an agent should not matter.

Option: B Confidence: unsure Limits: small

### Q5: C, first answer

#### As the user

In New session, I have Codex selected (whose default approvals level is Guarded), I explicitly click Guarded, then I
switch to Claude (whose default is also Guarded), and I open Save as template. Approvals starts unticked, even though I
clicked Guarded earlier. If I want Approvals included in the template, the checkbox is right in front of me in the Save
as template list and takes one click to tick.

#### Decision

Leave this as it is: switching agents drops the previous agent's default approvals level, so the new agent's default
starts unticked in Save as template until chosen on that agent or ticked in the checklist.

#### Why

The whole point of the approvals-checkbox rule is that a passive agent default should not silently become a template
edit, and the switching rule (`R-8RFZD`) intentionally drops a permission matching the previous agent's default so
defaults do not bleed across agents.

Remembering a click on the old agent's default across an agent switch has a real design cost. `AgentChoices` already
tracks two separate permission flags (`permissions_explicit` for escalation and `permissions_chosen` for Save as
template). Simply keeping `permissions_chosen` when defaults match would break the cloned-session case: cloning a normal
Guarded Claude session sets `permissions_chosen`, and switching to Codex or Goose must not tick their default.
Distinguishing "hand-clicked default" from "cloned/restored default" would require a third provenance state just for a
narrow sequence whose consequence is one visible checkbox click.

#### What the user would still run into

- Clicking an agent's default approvals level by hand and then switching to another agent with the same default leaves
  Approvals unticked in Save as template, requiring one click to include it. Avoidable by adding a third
  permission-provenance flag, but small because it is rare, visible before saving, and takes one click.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

My last session was YOLO, so New session opens on YOLO. I pick Codex, deliberately click Guarded to turn off YOLO, then
decide to use Claude instead. Guarded stays visibly selected the whole time. When I open Save as template, Approvals is
unticked. If I do not catch that, the saved template omits approvals and later launches in YOLO whenever my last session
was YOLO. Worse, clicking Guarded before picking Claude keeps Approvals ticked, while picking Codex first loses it.

#### Decision

Plan a follow-up so that when the user explicitly clicks an approvals level and switches to another agent that keeps
that same level on screen, Approvals stays ticked in Save as template—while a cloned or restored session's default still
unticks across an agent switch.

#### Why

Member A's YOLO-to-Guarded scenario shows this is not a harmless quirk: losing a deliberate click on Guarded makes the
result depend on click order in a way no user could guess, and fails toward YOLO instead of the safer choice.

As the chair verified, simply dropping the default check in `draft.rs::reconcile` would also keep `permissions_chosen`
set when a cloned default session (like a Guarded Claude clone) switches to another agent with the same default.
Refining `AgentChoices::permissions_chosen` from a `bool` into a three-state provenance value (unset, restored from a
launch, or hand-chosen) avoids adding a third flag while keeping hand-clicked choices intact when
`after.permissions == held` and preserving the existing switch rule (`R-8RFZD`) for restored defaults.

#### What the user would still run into

- Switching to an agent whose default actually changes the displayed level still clears the tick, and switching back
  requires clicking the level again. Avoidable only by remembering per-agent discarded choices, which could surprise
  users; small because the changed level is visible on screen.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. In Round 1 I underestimated the realistic scenario where a user clicks Guarded to
leave a remembered YOLO default, then switches Codex → Claude and silently loses that safety choice in Save as template.
Refining `permissions_chosen` into a three-state enum addresses the chair's verified clone edge cleanly without
weakening `R-8RFZD`.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I can't come up with a realistic situation. A host entry would have to become another machine, and that machine's
identical history would have to arrive, in the instant between my seeing a row and clicking it.

#### Decision

Do nothing. Clicking a recent setup or search result already checks that the host is still the machine that offered it.

#### Why

The brief is out of date or mistaken here. In the current code, each drawn row for a host's recent setup or saved folder
remembers the machine it came from. A click compares that with the host's machine now. If they differ, Farhelm refuses,
even if the new machine offers an identical row. The same holds for a row picked with the arrow keys, and a test covers
an identical setup on a replacement machine.

This check for search results dates from November (#4684), before the plan landed. The landing reviewer's note about a
remaining gap doesn't match what I read. Option B would build something that exists.

#### What the user would still run into

- Typing a search and pressing Enter on the preselected result, without using the arrows, takes the result as it stands
  at that moment. The same swap in that instant could bind the folder to the new machine. Remembering the machine for
  that row too would remove it. Small, because it needs a machine swap and an identical history between one screen
  update and one key press.

#### Doubts

I read the code and didn't run it.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I click a recent setup for a remote project. The host has just been replaced, and the replacement happens to have a
project at the same path. I would be alarmed if Farhelm treated my click as choosing that other project. I would rather
pick again.

#### Decision

Keep the current behavior. Refuse a choice that belonged to the previous machine, even if the replacement offers an
identical setup or folder. I found that protection already in place.

#### Why

The brief overlooks two checks in `launcher/view/search.rs`. A recent setup's selection includes the installation that
offered it. A search result from host history also records that installation. Both click handlers check the recorded
choice against the current one before applying it.

I also checked what happens if the list redraws between pressing and releasing the mouse. The visual row identifier can
indeed be identical on the replacement machine. But the launcher removes the old history while drawing the frame that
requests the new history. There is an intervening frame without the row, which drops its pending mouse press.

The existing tests cover identical replacement history for keyboard choices and a click before redraw on a withdrawn
setup. Adding another copy of the machine identity would address no failure I could establish.

#### What the user would still run into

A click interrupted by the row disappearing can do nothing. The user must click again. An explanation for every
cancelled mouse press would require tracking the gesture beyond the row's lifetime. This seems unnecessary for a
replacement coinciding with a click.

#### Doubts

None. I would reconsider if a path appeared that replaced the history without an intervening redraw.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

I am in New session looking at a host's recent setups or typing in the command box to pick a saved folder or setup. If
that host entry silently switches to a different machine at the exact moment I click a row, I don't want Farhelm to
apply that folder to the new machine just because the new machine happens to have the same path or setup. I want Farhelm
to notice the row came from the old machine and refuse it.

#### Decision

Leave this as it is and do not plan a follow-up: clicking a recent setup or search result already binds to the specific
machine identity and refuses identical entries on a replacement machine.

#### Why

Checking the code shows the brief's premise is mostly outdated—this protection already landed in #4684 (`6a3db5996c`).
In `launcher/view/search/start.rs`, drawn recent-setup clicks capture
`SetupSource::Recent(Some(Install::of(host)), setup_key)` and `take_start_choice` checks `Install` before applying. In
`launcher/view/search.rs`, drawn search-result clicks capture `SearchChoice::new` (storing
`history_install: Some(Install::of(host))` for host folders, recent setups, and history models), and
`take_drawn_search_row` rejects any click if `Install::of(host)` changed, even with identical entries. Both are already
covered by tests (`enter_on_a_withdrawn_empty_pane_recent_cannot_launch` and
`enter_refuses_a_folder_from_the_previous_installation`).

Only two vanishingly rare micro-edges remain: (1) holding the mouse button down across a full host retarget and async
replacement history reload with zero intermediate frames drawn (since `recent_id` and folder row IDs omit `Install`),
and (2) pressing Enter on a typed search query without arrowing right after a replacement machine's identical history
has loaded. Neither launches anything—both only fill the form—so closing them is not worth added state.

#### What the user would still run into

- Pressing Enter without arrowing on a typed search query, or holding mouse-down through an entire host replacement and
  history reload without a redraw, could fill the form from an identical entry on the replacement machine. Avoidable by
  hashing `Install` into row element IDs and snapshotting the default search row per frame, but small because it
  requires multiple unlikely coincidences and never launches on its own.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I look at New container, change my mind, and my folder is still there. A host I use gets replaced, and Farhelm stops me
before starting in a same-named folder on the new machine. Both are what I'd expect. Trying things in other orders, I
found nothing else that would trip me up.

#### Decision

Nothing more beyond Q4 and Q5.

#### Why

The plan fixed all eleven problems as decided. The remaining notes in its report are deliberate choices or minor.

The website doesn't mention the new refusals, but nothing on it is wrong, and the app explains them when they happen.
The next docs refresh can cover it.

Q6 needs no work, so it shouldn't become a leftover task either.

#### What the user would still run into

- A template that names a folder but no host starts in that folder on whichever machine I've chosen. Necessary, because
  the template never said which machine it meant.
- If the host and folder come from two different templates, there is no machine check. Adding one would mean guessing
  that they belong together. Small, because it also needs the host to be replaced while the form is open.
- Older templates with no recipe, or with the wrong folder for a new sandbox, are still listed and fail at launch.
  Marking them in the list would remove this. Small, because the launch is refused with a reason and editing repairs the
  template.

#### Doubts

The change of machine behind a host was only simulated in tests, never tried with two real machines.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

A launch from my template fails, and the form waits. Meanwhile I point that host at a new machine. Back at the form,
Farhelm tells me to choose the host or folder again before launching. I press Save as template instead, and it saves the
new machine with the old folder. Later that template can start an agent in a same-named folder holding other work, with
no warning.

#### Decision

While that warning applies, Save as template should decline with the same explanation until I choose the host or folder
again. Nothing else is needed.

#### Why

This is rare. It needs a host replaced while a form is open, then a save despite the warning on screen, then the same
path existing on the new machine. Alone, that would argue for leaving it.

But the fix is extremely simple. Launch already has the check, and Save as template already has a place where it
declines to open and says why. It is a few lines and a test.

The result also lasts. The template pairs the two permanently, so the protection this plan built is gone for every later
launch.

A save panel that was already open needs no work. It keeps the machine and folder it had when it opened, and those
belong together.

#### What the user would still run into

- A template with a folder but no host starts on whichever machine I choose. Necessary, because it never said which
  machine it meant.
- A folder I typed myself isn't tied to a machine, so replacing the host raises no warning. Tying it would mean asking
  about folders I may want on both. Small, because it also needs the host replaced while the form is open.

#### Doubts

I read the code and didn't run the sequence. Someone could reasonably call this too rare to bother with.

#### What changed

I moved from A to B. Member B found a way around the machine check that I had missed, and the code supports it: saving
reads the host's current identity and the folder separately. I'd build less than B suggests, because the open panel is
already safe. C's answer doesn't consider this path.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I launch from a template that specifies a host and folder. The launch fails while I am doing something else. Before
returning to the form, I replace the machine behind that host.

Farhelm warns me to choose the host or folder again before launching. But I can still save the form as another template,
with the old folder and the replacement host both ticked. Later that template could start work on the wrong machine
without the warning.

#### Decision

Apply the same machine-change warning when saving a template from a form whose chosen folder belongs to the previous
machine. Let me choose the host or folder again, or deliberately leave the conflicting choice out.

#### Why

A saved template can outlive the warning that would have stopped an immediate launch.

The launcher retains the original machine alongside a folder chosen from history or supplied by a template naming its
host. Launch checks that association. Save as template instead reads the host's current identity and the draft's folder
separately. Its checklist can include both without checking their original association.

The existing comparison can identify this situation. Preserve that information when opening the checklist, and prevent
saving the mismatched pair. A save panel already opened before the change should retain the original machine it
captured.

This is a separate problem from a click landing during a redraw. A failed form can wait while the user manages their
hosts.

#### What the user would still run into

A deliberately portable template containing only a folder cannot establish which machine the user meant. It must use the
chosen launch host. Requiring a machine for every folder would remove useful template combinations.

#### Doubts

I established the save path by reading the source. I did not reproduce the full sequence in the running app.

Option: B Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

I launch from a template specifying a host and folder. The launch fails after I have moved on. Before returning to the
form, I replace the machine behind that host.

Farhelm warns me to choose the host or folder again before launching. Yet I can save another template with the old
folder and replacement machine both ticked. Later that template could start work in the wrong project without warning.

#### Decision

Prevent Save as template from pairing a folder known to belong to the previous machine with its replacement. Let me
choose the host or folder again, or deliberately exclude one of them from the template.

#### Why

A saved template can outlive the warning that stopped the original launch.

The launcher already remembers which installation supplied the folder and compares it with the current host. Save as
template takes the current host identity and the draft's folder separately. The checklist can therefore save a
combination that Launch correctly refuses.

Use the existing comparison when preparing the checklist and retain the result until the user resolves the conflict. A
checklist opened before the replacement should keep the original identity it captured.

This requires no unfortunate timing during a click. A failed form can wait while the user manages their hosts.

#### What the user would still run into

A deliberately portable template containing only a folder cannot identify the machine the user intended. It must use the
chosen launch host. Requiring every folder to name a machine would prevent useful template combinations.

#### Doubts

None.

#### What changed

The chair confirmed the missing save check. A and C established that the listed fixes meet their goals, but neither
addressed this additional route by which a folder can lose its association with the original machine.

Option: B Confidence: confident Limits: necessary

### Q7: C, first answer

#### As the user

With this plan landed, a folder taken from a host's history or from a template naming both host and folder stays tied to
its machine even after checking Managed checkout, leaving New container or New sandbox brings back my typed folder
instead of resetting to home, a stale red folder mark clears on reconnect, applying a template or undoing an approval
escalation stops filtering the folder list, hidden characters show in New's folder and Replace with's name, broken
new-environment templates are refused at Save, clone templates drop their numeric suffix, and cloned command sessions no
longer pre-tick Approvals. Nothing else looks broken or missing beyond the items already separated into Q4–Q6.

#### Decision

Take no further action on `folders-stay-with-their-machine` beyond Q4–Q6.

#### Why

All eight PRs (`69b47a855` through `f963f2156`) implement the agreed fixes cleanly and match the approved rule changes.
`folder_aside` handles entering, switching between, and leaving new environments as well as permission Undo;
`launched_folder` clears stale folder marks cleanly on reconnect; and agents cannot create or edit recipe/environment
templates (`recipe_template_refusal` in `agent_requests.rs`), so PR 7 has no agent-command parity gap like Q1. The
landing report's only other leftover—website docs not yet mentioning the new refusals or folder restoration—does not
leave anything false on the site and needs no separate follow-up.

#### What the user would still run into

- A template naming only a folder (with no host) cannot bind to a machine, and cloning an environment session whose
  environment can no longer be identified falls back to an existing host. Both are necessary because Farhelm lacks that
  identity.
- After a host reconnect, a red mark for a permission-denied folder only returns if a launch is refused again, because
  advisory checks test existence rather than permissions. Avoidable by extending advisory checks, but small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I try to launch from a template that names both a host and a folder, and the launch fails and stays waiting in a form.
Before I return to it, the host entry is replaced by a different machine. Farhelm warns me to choose the host or folder
again before launching, and refuses Launch. Yet if I click Save as template on that same form, Farhelm opens the
checklist with both the replacement host and the old machine's folder pre-ticked—letting me save a new template that
silently pairs the old folder with the new machine and launches there later with no warning.

#### Decision

Plan a follow-up so Save as template applies the same machine-change check when a form's folder belongs to a previous
machine, refusing to save the mismatched host and folder together until the user re-chooses the host or folder (or
unticks one of them).

#### Why

Checking `launcher/view/save.rs` (`open_save_panel`) and `templates/save.rs` (`Candidate::from_draft`) confirms Member
B's finding: Launch checks `draft.folder_installation_moved(&hosts)`, but Save as template reads the host's _current_
install identity and the draft's old folder separately and pre-ticks both. That lets a waiting failed form launder a
blocked folder onto a replacement machine's identity, directly bypassing `folders-stay-with-their-machine`'s core
guarantee (`R-YX48Z`, `R-EJQPF`).

Closing this is small: carry `folder_installation_moved` into `Candidate` / `SavePanel` (or check it in
`open_save_panel`) so the mismatched host-and-folder pair cannot be saved together without first re-choosing the host or
folder, while still letting a user save other fields if they untick one of the two.

#### What the user would still run into

- A template that names only a folder (with no host) still binds to no machine, and cloning an environment session whose
  environment cannot be identified still falls back to an existing host. Both are necessary because Farhelm lacks that
  identity.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member B spotted a real bypass of the plan's core machine-binding guarantee that I
missed in Round 1, and checking `launcher/view/save.rs` and `templates/save.rs` confirmed that Save as template never
checks `folder_installation_moved(&hosts)` and pre-ticks both the replacement host and the old folder.

Option: B Confidence: confident Limits: necessary
