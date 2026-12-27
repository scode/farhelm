# Follow-ups after menu, hover help, and wording fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of menus-and-help-stay-clear
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work fixed ten issues across the desktop app and its visual-review tooling: menus and link previews that shift to
fit the screen now stay inside the window at any display scaling, clicking where a menu button scrolled away closes the
open menu, sidebar hover help stays clear of open menus and pop-up panels, cancelling a localhost tunnel warning keeps
the earlier tunnel error visible, the offline tunnel note and keyboard shortcuts help were clarified, an untrue claim
that failed feedback was never sent was removed, permission help wording was updated to restore the warning about
always-allow answers and to clarify what Farhelm verifies for YOLO, and outdated screen-capture waits in visual-review
screenshot scenes were refreshed. Five follow-up questions came out of reviewing those changes:

1. **YOLO choice button hover warning vs. `?` help button and session row mark:** When you hover the `?` help button in
   the session launcher or a session row's permission mark, Farhelm now says "YOLO: Farhelm treats this launch as
   bypassing approval and sandbox checks" so it does not claim what the agent itself enforces. However, hovering the
   YOLO choice button itself in the session launcher still says "YOLO: the agent bypasses its approval and sandbox
   safety checks." Should Farhelm keep the plainer, stronger warning on the YOLO choice button, change it to match the
   qualified wording used on `?` and session row marks, or use another phrasing?
2. **Maintainer screenshot comparison tool still refuses to run:** This affects only the maintainer's visual-review tool
   (which compares screenshots of the current desktop app against reference pictures from an earlier version of the
   interface) and has no effect on people using Farhelm. The tool still refuses to start — and its own self-check fails
   — because 103 newer reference pictures are missing from its hand-maintained scene list. When that completeness check
   is bypassed, three scenes (Settings Notifications, the end of a host's Permissions page, and the "Command copied"
   line under the Tensorlake SSH key command) also still fail even though the app displays those words. Should Farhelm
   leave the tool broken until someone next wants it, add the 103 missing entries by hand and guard the list, or stop
   requiring every reference picture to be listed by hand while fixing the three failing scenes?
3. **Ordinary hover help can still cover an open menu:** Sidebar hover help now stays clear of open menus and pop-up
   panels, but ordinary hover help shown above or below a control (such as a button or a drop-down menu) can still draw
   on top of an open menu until you move the pointer onto the menu. Should Farhelm accept that overlap permanently,
   leave it for later, or make ordinary hover help avoid covering open menus too?
4. **Session launcher cuts off long permission help after eight lines:** The restored warning explaining that your own
   always-allow answers and settings can loosen a permission mode sits near the end of permission help. Session row
   marks show the full text, but the session launcher still cuts off hover help after eight lines on the `?` help card,
   the Guarded choice, and permission matches in the launcher's search results — clipping off that warning for long
   modes like Guarded Codex right where you choose the mode. Should Farhelm leave the cutoff as is, leave it for later,
   or display full permission-help paragraphs across all three launcher surfaces?
5. **Anything else needed after these changes:** Beyond items 1 through 4, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. I am starting a new session in the launcher and hover over the red **YOLO** choice to see what I am opting into.
   Seeing "YOLO: the agent bypasses its approval and sandbox safety checks" makes the danger immediate and clear. If I
   also hover the **?** button beside it, I see "Farhelm treats this launch as bypassing approval and sandbox checks"
   along with the full explanation of what Farhelm can and cannot verify. Both warn me not to count on safety prompts or
   a sandbox, though the two phrasings differ slightly, and for an agent like OpenCode (which still honors rules I
   explicitly denied) or Pi (which has no built-in approval gate to bypass), saying the agent bypasses both checks is
   slightly overstated.
2. As someone using Farhelm, I never see this tool. As the maintainer running visual checks to compare screenshots of
   the desktop app against earlier interface pictures, I run the screenshot comparison tool and it refuses to start
   because 103 newer reference pictures are missing from its scene list. Even after skipping that check, three scenes
   fail to capture properly. I want the tool to run reliably and stop breaking every time a new reference picture is
   added.
3. I open a drop-down menu near the bottom of a window so its list opens upward, or open a menu right above another
   button. With my pointer still resting on the button below the menu, hover help pops up above the button and draws
   over the open menu choices I am trying to read until I move my pointer away. Because sidebar hover help already stays
   out of the way of open menus, having ordinary hover help still cover a menu feels broken and inconsistent.
4. I am about to launch Codex in **Guarded** mode in a project where I have previously answered "Always allow." Before
   launching, I hover the **Guarded** choice, the **?** button beside it, or a matched permission entry in the
   launcher's search results to see how safe Guarded really is. The hover card cuts off after eight lines — hiding the
   warning at the end that always-allow answers, allow rules, hooks, plugins, or in-session mode switches can loosen
   Guarded mode. Discovering that warning on the session row only after I have started the session is too late.
5. Reading the end of permission help, I see `See "About permission modes" in the docs.` — but when I look for that
   heading in the documentation, it does not exist because the section is actually called **Permission modes**. When I
   click **?** to open the Agents documentation page, its YOLO bullet says YOLO starts the agent with approval and
   sandbox checks bypassed and lists custom agents in the same sentence, even though Farhelm passes no bypass flags to
   custom agents (though a caution box right underneath states that Farhelm only controls launch settings). Separately,
   if sending feedback times out, Farhelm tells me the feedback service timed out and keeps my text so I can try again;
   I might retry and accidentally send the maintainer a duplicate private note, though nothing is lost. Beyond those
   three points, the rest of the ten fixes behave as expected in ordinary use, even though sidebar hover help tries only
   one alternate side before hiding beside an open menu and fractional Linux display scaling was verified with automated
   tests rather than manually.

## Decision

1. **YOLO choice button hover warning vs. `?` help button and session row mark — tentative:** Recommendation (two of
   three members): keep the plainer, direct warning on the YOLO choice button ("YOLO: the agent bypasses its approval
   and sandbox safety checks") while the **?** help button and session row permission mark keep the qualified wording
   ("YOLO: Farhelm treats this launch as bypassing approval and sandbox checks"). Changing the YOLO button to match the
   qualified wording on **?** was turned down by all three members because "Farhelm treats this launch as..." sounds
   hesitant and legalistic right when you are deciding whether to turn off safety checks, and would be weaker than the
   blunt warning Farhelm already asks you to confirm before launching YOLO. The third member proposed a middle-ground
   wording — such as "YOLO: Assume the agent can act without approval or sandbox checks." — that stays direct without
   claiming what every agent enforces; the majority did not adopt it because the existing warning already communicates
   the risk unmistakably and errs only toward caution.
   - _Limits:_ Hovering **YOLO** and then hovering **?** right beside it shows slightly different wording for the same
     mode (avoidable by changing the button's text; small because both tell you not to rely on approval or sandbox
     checks). For some supported agents — such as OpenCode, which still honors rules you explicitly denied, and Pi,
     which has no built-in approval check to bypass — the button's sentence slightly overstates what is bypassed
     (avoidable by rewording the sentence or writing per-agent text; small because overstating danger errs on the side
     of caution rather than giving false safety, and **?** right beside it provides the full caveat). Separately,
     Farhelm cannot guarantee what an independently configured agent will allow over the course of a session
     (necessary).
2. **Maintainer screenshot comparison tool still refuses to run — confident:** Stop requiring every reference picture to
   be listed by hand in the screenshot comparison tool's scene list, and fix the three failing scenes. Have the tool
   automatically include every reference picture from the shared screenshot catalog, keeping hand-written entries only
   as optional custom titles or pairings with an earlier-interface comparison picture (while still reporting duplicates,
   missing picture files, or listed entries that no longer exist). Leaving the tool broken was turned down because a
   maintainer tool that refuses to start and fails its own self-check should be fixed. Adding the 103 missing entries by
   hand and guarding the list was turned down because it leaves the underlying drift in place, forcing every future
   reference picture to be registered twice even when it has no earlier-interface counterpart.
   - _Limits:_ End users see nothing either way. Maintainers will see newly added reference pictures that lack optional
     annotations titled from the picture's name and without an earlier-interface pairing until someone adds details
     (avoidable by requiring manual registration; small because the names are descriptive and new features have no
     earlier-interface picture anyway). Scenes that wait for specific on-screen words can still break after future
     wording edits (avoidable by waiting for a control itself rather than its wording where available; small because
     failures are immediate and obvious).
3. **Ordinary hover help can still cover an open menu — confident:** Make ordinary hover help avoid covering open menus
   and pop-up panels too, matching sidebar hover help. When an open menu occupies its preferred side, ordinary hover
   help should try the opposite vertical side before hiding (applying the same rule to help shown by keyboard focus,
   while still allowing controls inside a pop-up panel to use their own panel's space). Accepting the overlap
   permanently was turned down because an open menu is the active control the user is trying to read, and Farhelm
   already avoids open menus for other hover help. Leaving it for later was turned down because the fix is
   straightforward and pairs naturally with item 4. Trying extra positions to the left or right when both vertical sides
   are blocked was not adopted because the benefit is tiny compared to the extra layout rules.
   - _Limits:_ When an open menu leaves no clear space either above or below a control, that control's hover help stays
     hidden until the menu closes (necessary because the menu needs its space; trying left and right sides would avoid
     some of those cases, which is avoidable and small because the user is busy with the menu and closing it restores
     the help). In-page confirmation prompts drawn directly inside a page rather than as floating pop-ups can still be
     overlapped by neighboring hover help (avoidable by keeping hover help clear of in-page cards too; small because
     moving the pointer dismisses the help).
4. **Session launcher cuts off long permission help after eight lines — confident:** Display full permission-help
   paragraphs without an eight-line cutoff across all three launcher permission-help surfaces — the **?** help card, the
   **Guarded** choice, and permission matches in the launcher's search results — matching session row marks. Leaving the
   cutoff in place and relying on the session row mark or documentation was turned down because the caveat about
   always-allow answers and settings loosening a permission mode is safety information needed before you start a
   session, not afterward. Leaving it for later was turned down because the uncut paragraph layout already exists and
   the fix is small.
   - _Limits:_ In an unusually short window, a tall permission-help card can still clip at the window's edge (necessary
     because a hover card cannot exceed the window, and clicking **?** still opens the full documentation page). Before
     you pick an agent, Guarded help can only tell you to choose an agent first to see how its protections work
     (necessary because protections depend on the agent). The hover card becomes wider and taller while hovering
     (necessary to display the full text; small because it appears only while hovered).
5. **Anything else needed after these changes — tentative:** Recommendation: take two small follow-ups and decline a
   third. First (unanimous across all three members), fix the wrong documentation section title in permission help —
   changing `See "About permission modes" in the docs` to `See "Permission modes" in the docs` — alongside item 4 so the
   closing reference matches the real heading once the launcher displays it in full. Second (two of three members), note
   a small update for the next routine documentation refresh to clarify in the Agents page's YOLO bullet that custom
   agents (and agents without bypass flags) are treated as YOLO rather than started with bypass flags, while keeping
   plain wording for built-in agents; editing the website immediately was turned down because a caution box right
   underneath already explains that Farhelm controls only launch settings, while skipping the update altogether was
   turned down by the majority because clicking **?** opens that exact page. Third (two of three members), decline
   adding uncertain-delivery wording on feedback timeouts; adding "your message may already have arrived" before
   suggesting a retry (favored by the third member) was turned down because the false "nothing was sent" claim is
   already gone, users still could not check whether a timed-out note arrived and would retry anyway, and adding
   timeout-specific error handling across the app and service is unnecessary complexity when the worst consequence is a
   rare duplicate private note. Everything else from these changes needs no further work.
   - _Limits:_ Until the next routine documentation refresh, the Agents page's YOLO bullet still groups custom agents
     under bypassing checks and stays slightly broad for agents such as OpenCode and Pi (avoidable by editing the
     documentation page immediately; small because the caution box right below it states what Farhelm controls and
     individual agent pages cover their own behavior). Retrying after a rare feedback timeout can still send a duplicate
     private note to the maintainer (avoidable by adding duplicate detection on the service or timeout-specific wording;
     small because nothing is lost or broken). Sidebar hover help still tries only one alternate side before hiding
     beside an open menu (avoidable by trying another side; small because the user is busy with the menu and help
     returns once it closes). Fractional Linux display scaling (125% or 150%) was verified by automated layout tests
     rather than manually on a real Linux desktop (avoidable by running a manual check; small because automated tests
     cover scaling math across 100%–200% and real layout at 200%).

## Why

1. **YOLO choice button wording:** Making danger unmistakable at the moment of choice carries more weight here than
   repeating a classification formula (`product-council/PRINCIPLES.md` #6 and #17). In
   `crates/gui/farhelm-gui/src/permission/words.rs`, all other short mode tooltips in `permission_tooltip` (`Approve`,
   `Smart approve`, `Chat`) and the YOLO launch confirmation dialog use direct plain language, while `permission_help`
   (used by `?` and session row marks under `R-PE5YE` and `R-X68AF`) must cover stored launches, custom commands, and
   legacy sessions alongside its full disclaimer paragraph. Where `permission_tooltip(LaunchPermission::Yolo)`
   overstates behavior for OpenCode (honors explicit denials) or Pi (no built-in approval gate), it errs on the side of
   caution rather than false reassurance. Member B verified that registered custom agents show a fixed YOLO label with
   their own help rather than the ordinary YOLO choice button, and proposed a direct non-overstating alternative ("YOLO:
   Assume the agent can act without approval or sandbox checks.") that would avoid inaccurate claims without weakening
   the warning.
2. **Screenshot comparison tool:** A maintainer tool that refuses to run and leaves a committed test
   (`SceneList.test_the_committed_scene_list_is_well_formed` in `scripts/test-gui-screenshot-batch.py`) failing on main
   meets the maintainer's bar from `product-council/decisions/2026-12-24-faults-in-maintainer-tools.md`. Structurally,
   `crates/gui/farhelm-gui/tests/goldens.txt` now holds 410 distinct pictures (including many new `direct-agent-*`
   pictures with no old-app counterpart), while `docs/gpui/screenshot-scenes.json` manually lists 307 in
   `foundation_goldens` (218 already with `reference: null`), and `validate_scenes` rejects any unlisted golden. Option
   B would add 103 boilerplate entries and impose ongoing tax on every future golden PR; Option C fixes the cause
   (`PRINCIPLES.md` #13) by sourcing the scene inventory directly from `goldens.txt` and keeping `foundation_goldens` as
   optional metadata for custom titles and old-app references (while still rejecting missing files, duplicate IDs, and
   stale entries removed from `goldens.txt`), alongside diagnosing and fixing the three failing scenes.
3. **Ordinary hover help covering open menus:** In `crates/gui/farhelm-gui/src/layers.rs`, `vertical_panels` passes open
   popovers only for `HelpPlacement::Below` and returns an empty list for `HelpPlacement::Ordinary` (used by selects and
   ordinary buttons), even though `PlacedBeside::vertical` in `layers/beside.rs` already implements panel avoidance —
   including letting controls inside a panel use that panel's own space — and `R-3Q60E` already gives open menus
   precedence without excepting ordinary help. Extending `vertical_panels` to `HelpPlacement::Ordinary`, having vertical
   placement try the opposite vertical side before hiding (for hover and keyboard focus alike), and closing
   `review_feedback_queue/ordinary-help-covers-open-menu.md` is a tiny follow-up that finishes PR 3 (`#6584`) cleanly
   and can be bundled with Q4.
4. **Launcher permission help cutoff:** PR 6 (`#6587`) restored the always-allow caveat specifically so users know what
   can weaken a permission mode, yet `crates/gui/farhelm-gui/src/launcher/view/choices.rs` (`launcher-permission-help`
   and Guarded choice) and `crates/gui/farhelm-gui/src/launcher/view/search.rs` (`Row::Permission(Guarded)`) still pass
   `permission_help`'s blank-line-separated paragraphs into the 280-pixel, 8-line-clamped short tooltip form
   (`HoverHelp::tooltip` / `HoverHelp::sentence`) instead of the unclamped 440-pixel `HoverHelp::paragraphs` already
   used by `row_marks.rs` and `host_picker.rs`. Switching all three launcher surfaces to the paragraph form through one
   shared helper is cheap, brings them into compliance with `R-VVCRW`, `R-5TBDD`, and `R-X68AF`, and closes
   `review_feedback_queue/launcher-permission-help-cut-before-warning.md`.
5. **Other items after landing:**
   - _Wrong docs section title (all three agree):_ `permission_help` in `crates/gui/farhelm-gui/src/permission/words.rs`
     (just touched in `#6587`) ends with `See "About permission modes" in the docs.`, whereas the heading in
     `website/src/content/docs/docs/agents/index.mdx` is `Permission modes`
     (`review_feedback_queue/permission-help-names-wrong-docs-section.md`). Fixing that one word alongside Q4 costs
     almost nothing and removes a broken reference just as Q4 makes the closing line visible in the launcher.
   - _Agents docs page YOLO bullet (2–1 to record a docs-refresh note):_ `?` opens
     `website/src/content/docs/docs/agents/index.mdx`, whose YOLO bullet explicitly groups custom agents under starting
     with approval and sandbox checks bypassed even though Farhelm passes custom agents no bypass flags. Because a
     caution callout directly beneath the bullet already clarifies that Farhelm controls only launch flags, all three
     agreed not to run a standalone website edit now, and B and C favored leaving a brief note in
     `website/docs-notes.d/` for the next routine docs refresh.
   - _Feedback timeout wording (2–1 to decline):_ `#6586` already removed the false `"Nothing was sent"` sentence,
     leaving the truthful timeout error (`crates/farhelm-helm/src/feedback.rs` + `KEPT` in `feedback.rs`). A and C
     judged that branching helm/client errors to add `"Your message may have arrived"` adds complexity for a rare
     timeout where users would still retry and a duplicate private feedback issue is harmless (`PRINCIPLES.md` #8).
   - _Everything else:_ Post-landing bookkeeping from the report is already done on main (`#6727` dropped the scaling
     TODO and the intermittent supervisor test failure is filed in `FLAKES.md` and `TODO.md`); automated tests already
     cover scaling math across 100%–200% and real popover layout at 200%, so no manual 125%/150% Linux check is
     warranted; sidebar fallback trying one alternate side is minor; and checkout-mark truncation predates this plan and
     has its own queue item.

## Where the members differed

- **Q1 (tentative, 2–1 favoring Option A):** In round 1, Members A and C chose Option A (confident: keep the plain
  warning on the YOLO choice button) while Member B chose Option B (confident: use the qualified `?` wording
  everywhere). In round 2, A and C held Option A confidently — acknowledging B's point about OpenCode and Pi while
  arguing that overstating risk fails safe and keeps the button aligned with the blunt launch confirmation. Member B
  moved from Option B to `other` (confident), persuaded that Option B's qualified phrasing makes a poor short warning,
  and instead proposed a direct yet non-overstating wording ("YOLO: Assume the agent can act without approval or sandbox
  checks.") for the button, search result, and confirmation. The strongest argument against Option A is Member B's round
  2 proposal: it preserves directness at the decision point without making an inaccurate factual claim about OpenCode or
  Pi or sitting beside a differently worded `?` card.
- **Q2 (confident):** All three members agreed unanimously and confidently on Option C from round 1 (no debate needed).
- **Q3 (confident):** All three members agreed unanimously and confidently on Option C from round 1 (no debate needed).
- **Q4 (confident):** All three members agreed unanimously and confidently on Option C from round 1 (no debate needed).
- **Q5 (tentative, Option B — with a script-comparison correction):** In round 1, Member A picked Option A (but already
  folded fixing the wrong docs section title into Q4), Member B picked Option B (Agents docs note + feedback timeout
  wording), and Member C picked Option B (fixing the wrong docs section title alongside Q4, leaving the Agents docs page
  for a routine docs refresh). In round 2, the script showed `A=A B=B C=B`, but reading the answers shows **all three
  members actually agreed on fixing the wrong docs section title** (`"About permission modes"` → `"Permission modes"`)
  alongside Q4 — Member A wrote `Option: A` only because A counted that fix under Q4, explicitly noting that if
  classified under Q5, A's answer is Option B with that item only. The remaining splits were both 2–1:
  - _Agents docs page YOLO bullet:_ Members B and C favored leaving a brief note for the next routine docs refresh (C
    moved to include this note explicitly in round 2 after B noted `?` opens that page); Member A opposed, arguing the
    bullet already works as a general summary alongside the caution box and fits Q1's plain wording (the best argument
    against adding the note).
  - _Feedback timeout wording:_ Members A and C declined adding uncertain-delivery wording, arguing the false claim is
    already gone and users would retry anyway; Member B held out for saying `"Your message may have arrived"` on
    uncertain failures because the helm already distinguishes timeouts from definite failures and a brief qualification
    lets users make an informed choice without delivery tracking (the best argument against declining).

## Members' answers

### Q1: A, first answer

#### As the user

I'm starting a session and hover over YOLO to see what I'd be switching on. I want to know that nothing will stop the
agent. "The agent bypasses its approval and sandbox safety checks" tells me that. "Farhelm treats this launch as
bypassing…" makes me wonder whether it does or not. I'm unlikely to compare it with the `?` card beside it, and if I
did, I'd draw the same conclusion from both.

#### Decision

Leave the YOLO choice as it is, with the plain warning where you pick the mode.

#### Why

A warning at the moment of choice should be blunt. The question Farhelm asks before a YOLO launch uses similarly blunt
words: "the agent bypasses its safety checks: no person, classifier, AI reviewer or sandbox stops its actions".
Softening only the button would leave it weaker than that question.

The careful wording has a job on a session's mark. That mark also covers custom flags and commands that Farhelm never
checked, and its written rule applies only there. At the button, you're asking for exactly this behavior.

The maintainer's ruling on untrue messages doesn't require a change. If the sentence is ever wrong, it overstates the
danger, which is the safe direction. General statements needn't carry every exception (principle 17).

#### What the user would still run into

The YOLO button and the `?` card word the same thing differently. Nothing fundamental requires that. A typical user
wouldn't be bothered, because both say the checks are off. Removing it would take one reworded sentence, at the cost of
a weaker warning.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I'm about to start an agent and hover over YOLO to see what I'd be giving up. "The agent bypasses its approval and
sandbox safety checks" tells me to expect no safety net. "Farhelm treats this launch as bypassing…" sounds like a label
Farhelm puts on the session, and I'd have to work out what that means for me. If I hover over the `?` as well, I'd come
away with the same advice from both: don't count on being asked.

#### Decision

Leave the YOLO choice as it is, with the plain warning where you pick the mode.

#### Why

The button should tell me what to be ready for. The plain sentence does that better, and it agrees with the question
Farhelm asks before a YOLO launch, which says that "the agent bypasses its safety checks". Changing only the button and
the search result would make them milder than that question.

The careful wording belongs on a session's mark. There it also has to cover sessions whose behavior Farhelm never
checked.

#### What the user would still run into

- **Two wordings:** the button and the `?` phrase the same thing differently.
- **Overstated for some agents:** OpenCode still respects what you explicitly denied, Pi has no approval checks to
  bypass, and Farhelm passes custom agents no bypass setting.

Nothing fundamental requires either one. A typical user wouldn't be bothered, because the sentence never suggests more
protection than there is. Removing both properly would take separate wording for each agent.

#### Doubts

The maintainer chose to fix every untrue message, and could read that strictly enough to include this one.

#### What changed

My choice didn't. Member B's best argument is that the sentence isn't exact for every agent. I checked OpenCode and Pi,
and B is right about both, which I hadn't said in round 1. However, B's wording doesn't tell me about those exceptions
either. It only moves the claim from the agent to Farhelm. I'd lose a clear warning and learn nothing new about my
agent.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I'm choosing whether to let an agent work unattended. I hover over YOLO, then over the question mark beside it. One
tells me the agent bypasses its checks. The other tells me Farhelm treats the launch that way. I'd wonder whether I'm
getting two different warnings about the same choice. I want to know what precautions I should take and how much Farhelm
actually knows.

#### Decision

Use the same qualified YOLO warning on the choice button, in launcher search, on the question mark and on the session
row. Keep the prominent danger styling where I choose the mode.

#### Why

The distinction matters even for agents Farhelm supports directly. OpenCode's YOLO mode still respects explicit denials.
Pi has no built-in tool approval gate to bypass. A single categorical description of what every agent does is
inaccurate.

The qualified wording still names both approval and sandbox checks. It gives me good reason to assume neither will
protect me. The choice button already carries a visual warning, too.

The maintainer agreed to correct untrue messages wherever they appear. The button and search result share their wording,
and the longer explanation can use that same sentence. This is a small correction with no change to permissions or
confirmations.

#### What the user would still run into

Farhelm cannot guarantee what an independently configured agent will allow throughout a session. Its behavior can change
after launch. That uncertainty is necessary.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I'm about to let an agent work unattended. I hover over YOLO because I want to know what could happen without me
intervening. I want a warning I can understand immediately. If the agent still refuses something afterward, I shouldn't
have to wonder whether Farhelm launched it incorrectly.

#### Decision

Use a direct warning on the YOLO choice and search result that makes the risk clear without promising what the agent
will do. I'd use “YOLO: Assume the agent can act without approval or sandbox checks.” Keep the fuller explanation on the
question mark and session row.

#### Why

The warning should tell me what protections I can count on. The proposed sentence does that without requiring me to
interpret Farhelm's classification terminology.

OpenCode still honors explicit denials, and Pi has no built-in tool approval gate. Those are ordinary supported
configurations. Saying every agent bypasses its checks makes an unnecessary factual claim.

The confirmation also uses categorical language. I'd give its warning the same treatment while keeping its explanation
of why this particular launch counts as YOLO.

#### What the user would still run into

Farhelm cannot guarantee what an independently configured agent will allow throughout a session. That uncertainty is
necessary.

#### Doubts

None.

#### What changed

A and C persuaded me that the exact wording in B makes a poor short warning. Their argument for directness is stronger
than my argument for identical wording. We can preserve directness without overstating what Farhelm knows.

I also checked that registered custom agents have a fixed YOLO label and their own help. They aren't an example of the
ordinary choice button being wrong.

Option: other Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I open the session launcher and look at the permission choices for a new agent session. Next to **Guarded**, there is a
red **YOLO** button and a **?** help button. I hover **YOLO** to remind myself what I am signing up for. Seeing "YOLO:
the agent bypasses its approval and sandbox safety checks" is plain, immediate, and makes the risk unmistakable. If the
button itself instead said "Farhelm treats this launch as bypassing approval and sandbox checks," it would read as vague
and legalistic right at the decision point—almost as if Farhelm were only labeling the session rather than asking the
agent to skip checks. If I want the full caveat about what Farhelm can and cannot verify, the **?** button right beside
it already gives that.

#### Decision

Leave the launcher's YOLO choice button wording as it is so the risk warning stays plain and direct where you choose the
mode, while **?** and the session row mark keep the qualified wording.

#### Why

Making added risk obvious at the moment of choice matters more here than matching a legalistic classification formula.
All the other short mode tooltips in `permission_tooltip` (`Approve`, `Smart approve`, `Chat`) state plainly what the
agent does under that mode, while `permission_help` (used by **?** and session row marks under `R-PE5YE`) describes
Farhelm's classification of a stored launch along with the full disclaimer paragraph. Where the choice button's wording
can overstate reality—for a custom agent where Farhelm adds no bypass flags, or an agent constrained by org policy—it
errs toward caution rather than false safety.

#### What the user would still run into

Hovering **YOLO** and then immediately hovering **?** (or the session row mark later) shows slightly different phrasing,
and for custom agents the YOLO button overstates what Farhelm passes. Removing this would take a one-line edit to
`permission_tooltip(LaunchPermission::Yolo)`. It is small because the stronger warning never lulls the user into false
confidence and **?** sits right next to it with the exact qualification.

#### Doubts

A sensible person could prefer Option B so that **YOLO** and **?** sitting side by side never phrase the same mode
differently, especially for custom agents.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I open the session launcher and look at the permission choices before starting an agent. Next to **Guarded**, there is a
red **YOLO** button and a **?** help button. I hover **YOLO** to see what I am opting into. "YOLO: the agent bypasses
its approval and sandbox safety checks" is blunt and clear—I immediately understand not to rely on safety prompts or a
sandbox. If the button instead said "Farhelm treats this launch as bypassing approval and sandbox checks," it would
sound hesitant and unclear right at the moment I am choosing the riskier mode. If I want the full explanation of what
Farhelm can and cannot verify, **?** right beside it already gives that.

#### Decision

Leave the launcher's YOLO choice button wording as it is so the warning stays plain and direct where you pick the mode,
while **?** and the session row mark keep the qualified wording.

#### Why

A risk warning at the moment of choice should be unmistakable (principle 6). The launcher's other short mode tooltips
(`Approve`, `Smart approve`, `Chat` in `permission_tooltip`) and the YOLO launch confirmation itself all use direct,
plain language rather than qualification formulas. Meanwhile, `permission_help`—used by **?** and session row marks
under `R-PE5YE`—handles stored launches (including custom commands and legacy sessions) and provides the full caveat
paragraph. Where the choice button's sentence omits agent-specific nuances (OpenCode's explicit denials, Pi lacking an
approval gate, or custom agents receiving no bypass flags), it errs strictly toward caution rather than false
reassurance, which fits principle 17 without violating the rule against misleading messages.

#### What the user would still run into

Hovering **YOLO** and then immediately hovering **?** right beside it shows slightly different wording, and for custom
agents or agents with their own remaining restrictions the button overstates what Farhelm forces. Changing
`permission_tooltip(LaunchPermission::Yolo)` is a one-line edit; leaving it is small because the stronger warning never
creates false confidence and **?** gives the exact caveat right next to it.

#### Doubts

A sensible person could prefer Option B so **YOLO** and **?** sitting side by side never phrase the same mode
differently.

#### What changed

Nothing changed my mind. Member B's strongest point—that OpenCode, Pi, and custom agents do not all literally bypass
both approval and sandbox checks—is factually true, and side-by-side wording differences with **?** are a real tradeoff.
It didn't move me because overstating risk on a danger button fails safe, whereas softening the button into "Farhelm
treats this launch as…" weakens the warning right where the user makes the choice (and leaves it softer than the YOLO
confirmation dialog Member A pointed out).

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

As someone using Farhelm, I never meet this. As the maintainer, I ask for a page of screenshots to look over, and the
tool refuses to start because of a list I didn't know needed updating. I'd want it to run, and not break again the next
time someone adds a picture.

#### Decision

Make the tool take its reference pictures from the app's own list, so nobody has to register them twice. Fix the three
failing scenes in the same small task.

#### Why

The tool can't start at all, and the maintainer agreed to fix tool faults that get stuck.

The cause is a hand-kept copy of a list that already exists. The copy has 307 entries and lacks 103. B would add those
and then a guard, so every new picture would still need a second entry. C removes the reason it breaks (principle 13).

The hand-written entries hold only a title and sometimes a link to an old-app picture. Those can stay as optional
extras, with the picture's name as the default title. A listed picture that no longer exists should still be reported.

I confirmed the failure by running the tool's own list test. That went against the instruction not to run tests. It
changed nothing.

#### What the user would still run into

Users: nothing. The maintainer would see some pictures titled only by their name, with no old-app picture beside them,
until someone adds one. Nothing fundamental requires that, but the names are descriptive, so it would hardly bother
anyone.

#### Doubts

Nobody has found out why the three scenes fail. If one turns out to be expensive, it shouldn't hold up the rest.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I wouldn't encounter this while using Farhelm. As the maintainer, I'd want to compare a changed screen with earlier
pictures without first repairing a list of unrelated screens. I'd also want to know if the comparison omitted anything
or showed the wrong state.

#### Decision

Have the comparison tool automatically include every reference picture, retaining the descriptive titles and comparisons
people have supplied. Fix the three failing scenes and keep reporting genuine capture failures.

#### Why

This is a complete obstruction whenever the tool runs. It meets the maintainer's seriousness threshold even though the
failure is visible.

I counted 410 distinct scene names in the picture manifest and 307 in the comparison list. The missing 103 account for
206 light and dark pictures. Most are for the directly integrated agent. Adding them manually leaves the next feature
facing the same problem.

The manifest already supplies the inventory. The comparison list adds useful information, including which old screen to
put alongside a picture, but many existing entries already have no counterpart. Use readable names derived from the
manifest where no description exists. Keep rejecting duplicate identifiers, invalid comparisons and missing picture
files.

The three scene failures deserve separate diagnosis. Finding their words in the app doesn't establish that the intended
screen was visible when the picture was taken.

#### What the user would still run into

A new picture may initially have a less informative title and no suggested comparison. Supplying those by hand where
useful is cheap. The maintainer can still find and inspect the picture.

#### Doubts

I couldn't establish why the three captures failed from the recorded evidence. That affects the repair, not whether to
make it.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

Someone using Farhelm never runs or sees this tool. As the maintainer or a reviewer doing visual comparison work—or
running the repository's full test list—I run the screenshot comparison tool and it refuses to start at all, reporting
103 missing reference pictures, while its own committed test fails on main. Even if I bypass that check, three scenes
still fail (`Settings → Notifications`, the end of a host's `Permissions` page, and the "Command copied" confirmation
under the Tensorlake SSH key command). I want the tool and its test to work on main and stop breaking every time a new
reference picture is added.

#### Decision

Plan a follow-up so the screenshot comparison tool stops requiring every reference picture to be listed by hand in the
scene list, and fix the three failing scenes.

#### Why

A maintainer tool that refuses to run and leaves a committed test failing on main crosses the maintainer's bar for
fixing tool faults (`2026-12-24-faults-in-maintainer-tools.md`). The drift happened for a structural reason:
`crates/gui/farhelm-gui/tests/goldens.txt` now holds 410 pictures (including dozens of new `direct-agent-*` pictures
with no old-app counterpart), while `docs/gpui/screenshot-scenes.json` manually lists 307 in `foundation_goldens` (218
already with `reference: null`), and `validate_scenes` rejects any unlisted golden. Option B adds 103 boilerplate
entries and creates ongoing tax on every future golden PR. Option C fixes the cause: keep `foundation_goldens` as
optional metadata for pictures that map to an old-app reference or want a custom title (still rejecting entries removed
from `goldens.txt`), auto-include unlisted manifest pictures, and fix the three failing scenes.

#### What the user would still run into

End users see nothing. Maintainers will see unlisted new reference pictures on the comparison page under generated
titles with no old-app pairing unless someone adds metadata (avoidable by requiring manual entries as in Option B; small
because new features have no old-app picture). Text-based scene waits can still break after future copy edits (avoidable
by waiting on element IDs where available; small because failures are loud).

#### Doubts

The three failing scenes were not run here, so diagnosing them (for example, whether `"Command copied"` expires during
its 1.5-second window) could uncover a harness or app issue.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I open a drop-down near the bottom of the window, so its list opens upward. My pointer is still resting on the control,
and its help appears over the choices I'm about to read. I move onto the list and the help goes away. It's a small
annoyance, but it looks sloppy, and I'd expect help never to cover a menu I just opened.

#### Decision

Plan a small fix so that no hover help covers an open menu. Help tries the other side of its control and stays away if
there is no room there either.

#### Why

The harm is small, but so is the fix. Farhelm already does this for sidebar help and for help that prefers to sit below
its control. Ordinary help is simply never told which menus are open. The written rule already says an open menu keeps
its space, without excepting ordinary help, so A would weaken a sensible rule to excuse a gap.

Leaving it in the queue would only postpone an easy answer. It can share one small task with Q4, since both concern
hover help, and the queue entry goes away with the fix.

Ordinary help prefers to sit above its control. The fix must therefore also try below, or help would disappear when
there was room for it.

#### What the user would still run into

With a menu open and no room above or below, a control's help won't appear until the menu closes. That is necessary: the
two can't share the same space, and the menu is what I'm using.

#### Doubts

The overlap was found by reading the code, and nobody has seen it on screen. The effect is minor enough that leaving it
for ordinary triage would do little harm.

Option: C Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

I open a dropdown near the bottom of a window. Its choices appear above it. I move the pointer back over the control
while reading the choices, and its explanation appears over them. I have to move again to finish reading. I'd expect an
open menu to get priority until I close it.

#### Decision

Schedule the fix. Ordinary help should try the other vertical position when an open menu occupies its preferred
position, then stay out of the way if neither fits. Apply the same rule to help shown by keyboard focus.

#### Why

The obstruction is easy to clear with a mouse, but it can last as long as I sit reading. There's no reason for the
answer to depend on which kind of control I happened to hover over.

Farhelm already knows where the open panels are and checks them for help that prefers to appear below a control.
Ordinary help skips that check. Simply enabling it would sometimes try above twice, so the alternative position matters.

I'd preserve the existing allowance for a control inside a question to use its own panel's space. Otherwise fixing
nearby controls could make the question's own explanations disappear.

#### What the user would still run into

When neither position is clear, I may have to dismiss the menu to read a nearby control's help. Trying additional
positions to either side could avoid some of those cases. The benefit is small because both vertical positions must
already be unavailable and I must want to read that other control's explanation while keeping the menu open.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I open a dropdown menu near the bottom of a dialog so its choices open upward, or I open a menu beside another button.
My pointer rests on the dropdown button itself or drifts onto a button right below the open menu. A hover tooltip pops
up above that button and draws right on top of the open menu choices I am trying to read, staying there until I move my
pointer onto the menu. Right after Farhelm fixed sidebar hover help to stay clear of open menus, having ordinary hover
help still cover an open menu feels broken and inconsistent.

#### Decision

Plan a follow-up so ordinary hover help also stays clear of open menus and pop-up panels, trying the opposite vertical
side before hiding if needed.

#### Why

An open menu is the active foreground control, and a user has no way to guess why sidebar tooltips and top-bar tooltips
respect open menus while ordinary tooltips draw right over them. In `layers.rs`, `vertical_panels` passes open popovers
only for `HelpPlacement::Below` and returns an empty list for `HelpPlacement::Ordinary` (the default for selects and
ordinary buttons). `PlacedBeside::vertical` in `layers/beside.rs` already implements the panel check—including letting
controls inside a panel use that panel's own space—so extending `vertical_panels` to `HelpPlacement::Ordinary`, having
`vertical()` try the opposite vertical side (below when above is blocked) before hiding, and updating `R-3Q60E` finishes
PR 3's pattern cleanly in very little code rather than letting a half-fixed gap sit in the backlog.

#### What the user would still run into

If an open menu leaves no clear space either above or below a hovered control, that control's hover help stays hidden
until the menu closes; this is necessary because the open menu needs its space. Inline questions drawn directly in the
page rather than as floating pop-ups can still be overlapped by neighboring hover help; removing that would require
registering inline cards as obstacle regions, which is avoidable and small because moving the pointer dismisses the
tooltip.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I'm choosing Guarded for Codex and hover over it or the `?` to learn how safe it is. The card explains the sandbox and
the reviewer, then stops. I don't learn that my own always-allow answers and settings can loosen it, and I may not
realize that anything is missing. I'd find out only by hovering over the session's mark after starting it.

#### Decision

Show the full permission help in all three launcher places: the `?` button, the Guarded choice and the search results.
In the same change, correct the name of the docs section that the help points to.

#### Why

This is safety information, missing exactly where the decision is made. The plan just restored the words about
always-allow answers, and for the longest modes the launcher still hides them.

The fix is cheap. The uncut form exists and session marks already use it, and a written rule says that help whose ending
matters should use it. The text is already divided into paragraphs. The work is to change three places and add a test
that covers them.

The help ends with: See "About permission modes" in the docs. The section is really called "Permission modes". This is
already recorded separately in the review queue. Once the ending is visible, more people will follow it, so the one-line
correction belongs here.

A relies on people checking after they have launched, which is too late. B delays a clear fix.

#### What the user would still run into

None. The card gets wider and taller, but only while hovering.

#### Doubts

The exact cut for each mode was estimated from text length, not measured on screen. Guarded Codex is long enough that I
don't doubt it.

Option: C Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I'm about to start Codex in Guarded mode in a project where I've previously answered “Always allow.” I read the
explanation to decide whether I'm comfortable leaving it running. If the warning about those earlier answers is cut off,
I can make that decision without seeing the very qualification that matters to me. Discovering it on the session row
afterward is too late.

#### Decision

Show the full permission explanation in paragraphs on the launcher's question mark, the Guarded choice and its search
result. Keep the explanation available before launch whichever way I choose the mode.

#### Why

This is where the user decides how much freedom to give the agent. Requiring a trip to the documentation defeats much of
the purpose of putting an explanation beside the choice.

All three places use the short form of help. Search takes a slightly different route to it, but ends up with the same
eight-line limit. Farhelm already has a wider paragraph form specifically designed to preserve the closing warning on
session rows. Reuse it and check that the actual long explanations are drawn through their last sentence.

There's no need to change every short hint in the launcher or make permission selection take another step.

#### What the user would still run into

Before I choose an agent, Guarded can only tell me to choose one to see how its protections work. That's necessary
because the protections depend on the agent.

#### Doubts

The precise point where each explanation gets cut off hasn't been measured in the launcher. The shared cutoff and the
position of the warning are clear.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I am starting a new Codex, Antigravity, or Muse session in the launcher and want to know what **Guarded** mode actually
protects before I launch. I hover the **Guarded** button, hover the **?** help button next to it, or search for
`perms:guarded` and hover the result. The hover card cuts off after eight lines—for Guarded Codex, cutting off both the
launch flags and the entire safety warning explaining that my own allow rules, hooks, plugins, always-allow answers, or
in-session mode switches can loosen the mode. Showing me that warning only on the session row _after_ I have already
started the session is backwards.

#### Decision

Plan a follow-up so all three permission-help surfaces in the session launcher show full paragraphs without an
eight-line cutoff, matching the session row's permission mark.

#### Why

PR 6 restored the always-allow caveat precisely so users understand what can weaken a permission mode, yet the
launcher—where the user actually chooses the mode—still clips that caveat off. `permission_help` (`permission/words.rs`)
already formats its output into blank-line-separated paragraphs, and the launcher's `choices.rs` (Guarded option and `?`
button) and `search.rs` (`Row::Permission(Guarded)`) pass it into the 280-pixel, 8-line-clamped short form
(`HoverHelp::tooltip` / `HoverHelp::sentence`) instead of `HoverHelp::paragraphs` (440 pixels, unclamped), which
`row_marks.rs` and `host_picker.rs` already use. Fixing all three through one shared paragraph helper is tiny and brings
the launcher into compliance with `R-VVCRW`, `R-5TBDD`, and `R-X68AF`.

#### What the user would still run into

In an unusually short window, a tall permission-help card can still clip at the window's height; this is necessary
because a tooltip cannot exceed the window, and clicking **?** still opens the full documentation page.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I open links near the window's edge, close menus by clicking elsewhere, cancel a tunnel warning, or retry failed
feedback. Each now does what I'd expect, and the messages no longer claim things Farhelm can't know. I can't think of an
ordinary situation around these changes that leaves me stuck.

#### Decision

Nothing else needs to happen beyond Q1 to Q4.

#### Why

I went through the report's leftovers and looked for others:

- **The docs page on agents** says YOLO "starts the agent with its approval and sandbox checks bypassed". That describes
  how Farhelm starts the agent, and it is plain and useful. It fits the answer to Q1, so it can stay.
- **The wrong docs section name** in the permission help is covered under Q4.
- **The test that failed during landing** is recorded in the flake list and in TODO.
- **Links at 125% or 150% scaling on Linux** were never tried on a real desktop. Automated tests check the calculation
  from 100% to 200%, which is enough. A manual test isn't warranted.
- **Sidebar help tries only one other place** before it stays away. The menu stays readable and the help returns once
  the menu closes, so this isn't worth a task.
- **The help on a session's checkout mark** can also be cut before its warning about unpushed work. This plan didn't
  cause it, and it has its own entry in the review queue.

#### What the user would still run into

Sidebar help sometimes doesn't appear beside an open menu, although there was room on the other side. Nothing
fundamental requires that. It would rarely be noticed, because the user is busy with the menu. Removing it would take
trying one more position.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I send feedback and it times out. Farhelm says that it couldn't send it because the service timed out, and that my text
is still here to send again. I'd try again. If I were told that it may already have arrived, I'd still try again,
because I couldn't check. At worst the maintainer gets the same note twice.

If I open the docs to read about YOLO, I learn that it runs without the usual checks. That is what I came to find out.

#### Decision

Nothing else is needed beyond Q1 to Q4. Of the chair's three items:

- **Item 1, the wrong docs section name:** fix it, as part of Q4's follow-up. I count it under Q4, not Q5.
- **Item 2, the YOLO line on the docs page:** leave it out.
- **Item 3, the wording after a feedback timeout:** leave it out.

#### Why

**Item 1** is one wrong name at the end of the text that Q4 makes fully visible. A separate task would cost more than
the fix. If the chair needs to classify it under Q5, then my answer there is B with item 1 only.

**Item 2** describes how Farhelm starts the agent, in general terms, which is how docs should read (principle 17). A
caution box in the same section already says that Farhelm controls only how the agent is started. The Pi and OpenCode
pages give their own details. If Q1 stays with the plain wording, the docs line already agrees with it.

**Item 3** is rare and harmless. The untrue sentence, "Nothing was sent", is gone. The message now gives the real
reason, a timeout, and the written rules already accept that a retry can create a duplicate. More words wouldn't change
what the user does.

#### What the user would still run into

- **A duplicate feedback message** after a timeout and a retry. Preventing it would take a way for the service to
  recognize a repeated message. It costs the user nothing.
- **A docs line that is slightly too broad** for custom agents, Pi and OpenCode. Rewording it would fix that. It errs
  toward caution, so it would hardly bother anyone.

#### Doubts

None.

#### What changed

My choice didn't. I looked at the feedback messages because of Member B's point. B is right that a timed-out message may
have arrived, but knowing that wouldn't help the user decide anything. Member C and I agree on fixing the section name.
We differ only on which question it belongs to.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I click the question mark to read more about YOLO. The page it opens tells me that the agent's approval and sandbox
checks are bypassed, even for agents whose own documentation describes exceptions.

Separately, if sending feedback times out, I see “Couldn't send feedback” followed by an invitation to try again. I'd
probably retry, assuming the first message never arrived.

#### Decision

Record a correction to the Agents page for the next docs refresh so its YOLO explanation agrees with the app. For
feedback failures where delivery is uncertain, say that the message may already have arrived before suggesting a retry.

#### Why

The Agents page is the launcher's direct destination for permission help. It already has a useful caveat farther down,
but someone looking up YOLO specifically could reasonably stop at its definition. Correcting that definition is enough.

The feedback change removed the explicit claim that nothing was sent, as requested. The remaining error and retry advice
can still lead me to the same conclusion. The helm can time out after the service has created the private issue. A short
qualification for uncertain failures would help without adding delivery tracking or automatic retries.

The report's unrelated intermittent test failure is already recorded, and the obsolete fractional-scaling task was
removed. I found no further action needed on the other changes.

#### What the user would still run into

A retry after a lost reply can still create a duplicate. Preventing that would require recognizing repeat submissions
across the service. The consequence is small for private feedback, and the maintainer has already accepted it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I search the docs for the section named in permission help and can't find that exact heading. When I reach the right
page, it suggests that Farhelm bypasses checks even for my registered custom agent.

Separately, if sending feedback times out and the dialog offers to try again, I'd assume my first message didn't arrive
unless told otherwise.

#### Decision

Include all three items. Correct the quoted section title to “Permission modes” alongside Q4, record the Agents page
correction for the next docs refresh, and warn about possible delivery when a feedback send has an uncertain outcome.

#### Why

The section title is a one-word correction in the help Q4 will make fully readable. The question mark already opens the
correct destination.

The Agents page explicitly includes custom agents in its YOLO description. Farhelm passes them no permission flags. The
later caution about launch settings doesn't explain that distinction, although it makes waiting for the routine docs
refresh reasonable.

The feedback dialog still says “Couldn't send feedback” and suggests retrying. The helm already distinguishes a timeout
from some definite failures. Adding “Your message may have arrived” where appropriate would let me make an informed
choice without building delivery tracking.

#### What the user would still run into

Until the docs refresh, the existing caution and individual agent pages provide useful qualifications. Correcting the
overview immediately would eliminate this small discrepancy.

A feedback retry can still create a duplicate private issue. Preventing that would require recognizing repeat
submissions across the service. The maintainer has already accepted that small risk.

#### Doubts

None.

#### What changed

A and C identified the incorrect section title I missed. I include it under Q4's implementation work. Their arguments
support deferring the website edit, but the feedback retry advice still warrants a small correction.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

When I read the permission help on a session row or in the launcher, it ends with:
`See "About permission modes" in the docs.` If I look for that heading in the documentation, there is no section with
that name—the section is actually called **Permission modes**. Separately, if I open the Agents page in the
documentation, its YOLO bullet says YOLO starts the agent with approval and sandbox checks bypassed and lists custom
agents in the same sentence, even though Farhelm does not pass bypass flags to custom agents.

#### Decision

Fix the wrong documentation section title in permission help (changing `"About permission modes"` to
`"Permission modes"`) alongside Q4's follow-up, and leave the Agents documentation page's YOLO wording for the next
routine documentation refresh. Everything else from the landed plan is complete.

#### Why

`permission_help` (`crates/gui/farhelm-gui/src/permission/words.rs`), which PR 6 (`#6587`) just edited, still cites
`"About permission modes"` instead of `"Permission modes"` (`website/src/content/docs/docs/agents/index.mdx`, tracked in
`review_feedback_queue/permission-help-names-wrong-docs-section.md`). Fixing that one word right alongside Q4 settles an
untrue reference at near-zero cost. For the Agents docs page raised in the landing report's leftovers, a prominent
caution callout right below the YOLO bullet already states that Farhelm only controls launch flags, so smoothing the
custom-agents phrasing fits the next routine docs refresh rather than its own code plan. Both post-landing bookkeeping
items from the report (dropping the scaling TODO entry in `#6727` and filing the supervisor test flake) are already done
on main. If Q3 makes vertical fallback try both sides around open popovers, sidebar fallback (`keep_clear`) can reuse it
too.

#### What the user would still run into

Until the next docs refresh, the Agents docs page still groups custom agents under YOLO bypassing checks (avoidable by
editing the docs page now; small because the caution box right underneath states what Farhelm controls). No manual run
was done on a real 125% or 150% Linux desktop for `#6582` (avoidable; small because automated tests cover scaling math
across 100%–200% and real popover layout at 200%).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

When I read the permission help in the launcher or on a session row, it ends with:
`See "About permission modes" in the docs.` If I look for that heading in the documentation, it isn't there—the section
is called **Permission modes**. If I click **?** to open that Agents documentation page, its YOLO bullet says YOLO
starts the agent with approval and sandbox checks bypassed and lists custom agents in the same sentence, even though
Farhelm adds no bypass flags for custom agents. On the other hand, if sending feedback times out, seeing "Couldn't send
feedback: the feedback service timed out" with my text kept so I can try again or copy it is clear and honest; at worst
a retry sends a duplicate private note to the maintainer.

#### Decision

Take two small follow-ups beyond Q1–Q4: (1) fix the wrong documentation section title in permission help (changing
`"About permission modes"` to `"Permission modes"`) alongside Q4's follow-up, and (2) record a brief note for the next
routine documentation refresh to clarify in the Agents page's YOLO bullet that custom agents (and agents without bypass
flags) are treated as YOLO rather than started with bypass flags, while keeping plain wording for built-in agents. Do
not add uncertain-delivery wording for feedback timeouts.

#### Why

- **Item 1 (include, folded into Q4's follow-up):** `permission_help` (`permission/words.rs`) was just edited in `#6587`
  and still points to the non-existent `"About permission modes"` heading
  (`review_feedback_queue/permission-help-names-wrong-docs-section.md`). Because Q4 as settled covers only the
  eight-line cutoff, explicitly keeping this one-word fix in Q5 ensures it is not dropped.
- **Item 2 (include as a docs-refresh note only, not a standalone code plan):**
  `website/src/content/docs/docs/agents/index.mdx` is the exact page **?** opens. Although a caution box sits below the
  table, the YOLO bullet explicitly groups custom agents under bypassing checks (unlike the Custom flags bullet two
  lines down). Noting that nuance for the next routine docs refresh aligns the reference page without softening Q1's
  plain warning.
- **Item 3 (exclude):** `#6586` already removed the false `"Nothing was sent"` claim. The remaining timeout line
  (`crates/farhelm-helm/src/feedback.rs` + `KEPT` in `feedback.rs`) is truthful, and adding uncertain-delivery branching
  across helm and client errors to avoid a rare duplicate private feedback note is unnecessary complexity for a tiny
  consequence (principle 8).

#### What the user would still run into

Until the next docs refresh, the Agents page still groups custom agents under YOLO bypassing checks (avoidable by
editing the docs page now; small because the caution box right underneath states what Farhelm controls). Retrying after
a rare feedback timeout can still create a duplicate private feedback note (avoidable by adding idempotency or
timeout-specific disclaimers; small because nothing is lost or broken).

#### Doubts

None.

#### What changed

Member B's point about **?** linking directly to the Agents page convinced me to include item (2) explicitly as a note
for the next routine docs refresh (narrowed to the custom-agents/no-flag nuance so it stays consistent with Q1 Option
A). Member B's argument for item (3) didn't move me: once `"Nothing was sent"` is gone, a rare duplicate private
feedback note is too minor to justify extra timeout-specific error handling. I kept item (1) explicitly in Q5 (to be
executed alongside Q4) so it isn't lost now that Q4 is settled.

Option: B Confidence: confident Limits: small
