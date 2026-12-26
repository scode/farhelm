# What is left to do about Antigravity question forms?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of direct-agent-antigravity-questions
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Antigravity (Farhelm) sessions can now show structured question forms in place of the prompt editor instead of falling
back to plain chat. Five questions came out of reviewing what landed:

1. **Real Antigravity and Mac verification.** Everything was tested on Linux against a scripted stand-in, and the
   desktop app's underlying user-interface library was also upgraded just before this landed. Should we verify by hand
   in ordinary Mac use, add an opt-in automated test that calls the real Antigravity agent, or plan a dedicated
   verification pass?
2. **Line breaks in suggested answers.** Today a suggested default answer containing a line break gets the whole form
   declined with a "hidden characters" warning. Leave it alone, plan a follow-up, or fix it now?
3. **Un-dimmed blocked buttons and duplicated safety delay.** Both permission requests and question forms ignore clicks
   and keys for 0.4 seconds after appearing (and while an approval dialog is open), using two separate copies of that
   timing logic. Because the two copies already drifted, question forms still leave Submit, Decline, and Cancel question
   looking bright and clickable even while they ignore clicks. Leave them separate, plan a follow-up to unify them and
   dim/explain blocked buttons, or fix it now?
4. **Three silently-skipping host install/uninstall tests.** Unrelated to forms, three automated tests for installing,
   updating, and uninstalling Farhelm on a host silently skip and report pass whenever the built binary path is not
   passed explicitly. Leave it, plan a fix, or fix it now?
5. **Anything else in the report.** Does anything else raised by the report or landing notes need action?

## As the user

1. On my Mac, I ask Antigravity to give me a structured choice and want to know that the real agent sends working forms
   and that Mac keyboard navigation, clicks, and input methods behave properly with the upgraded desktop interface.
2. Antigravity asks me to edit a two-line commit message suggestion in a multi-line box. Instead of showing the form,
   Farhelm declines the entire question for "hidden characters" even though I can type line breaks into that box myself.
3. I finish a form and click Submit on the review screen, or an approval dialog opens at the top of the window while my
   form is open. Today Submit, Decline, and Cancel question look bright and clickable yet silently do nothing.
4. I rely on Farhelm to update hosts without breaking running sessions and to uninstall cleanly; silently skipping those
   checks risks letting a broken release slip through.
5. I spend several minutes writing a long answer in a batch of questions, then quit the app or hit an unexpected
   interruption that withdraws the question, and lose the paragraph I wrote.

## Decision

1. **Real Antigravity and Mac verification (confident): try it by hand on a Mac in one or two turns of normal use with a
   freshly started agent** (covering a single choice with typed input and a multi-step batch with review), without
   adding an automated real-agent test yet. Automated testing was turned down because a live model can choose plain chat
   and a Linux test cannot check Mac UI or keyboard/mouse behavior. A future Antigravity update could send an
   unsupported form shape until noticed in daily use (avoidable with recurring live tests, small because refusals are
   visible and chat fallback keeps working).
2. **Line breaks in suggested answers (confident): fix it now in a small PR.** Allow ordinary line breaks in suggested
   default answers for multi-line plain-text fields (keeping tabs, stray carriage returns, and other invisible
   characters rejected everywhere, and keeping line breaks rejected on single-line fields such as dates, email
   addresses, and web addresses). Tabs remain rejected because the editor can draw them nearly invisibly (avoidable by
   changing editor rendering, small), and genuinely invisible characters still decline the form (small).
3. **Safety-delay duplication and button dimming (tentative — recommend fixing now):** all three members agree to share
   the 0.4-second timing and automatic redraw behavior between permission requests and question forms, and use it to dim
   Submit, Decline, and Cancel question until ready and show "Answer the approval above first" when an approval dialog
   holds them back. Two members favor a small direct fix PR now because the design is already settled from permission
   requests; the third favors a small planned follow-up because changing working permission-approval safety checks and
   form visuals benefits from the full review gate. Fast clicks within 0.4 seconds are still ignored (necessary), and
   unrelated approval dialogs still block forms until answered (avoidable only by checking whether the dialog actually
   covers the form on screen, small).
4. **Silently-skipping host install/uninstall tests (confident): fix them now in a small PR** so ordinary runs find or
   build the Farhelm binary automatically and fail loudly instead of silently passing when it is missing. Machines
   lacking systemd or passwordless SSH still cannot run live host tests (necessary).
5. **Anything else (tentative — recommend asking the maintainer about persistent unsent drafts):** two members (both
   unsure) propose a planned follow-up for the maintainer to decide whether unsent writing in prompts and form answers
   should survive quitting the app, full connection resets, or unexpected withdrawals (without ever auto-sending). The
   third member opposes saving unsubmitted drafts to disk (citing Farhelm's existing rule that unsent prompt drafts
   clear on app quit or full connection reset) and says nothing beyond Q3's dimming and blocked-reason fix is needed.
   Losing Undo history across a brief disconnect while keeping text intact is a limit of the desktop text box (avoidable
   by storing separate undo history, small). Garbled questions that Farhelm cannot read, and a buggy agent reusing an
   old question's request number right after an answer is sent, are necessary limits of how the agent communicates.

## Why

- On Q1, earlier live trials already showed real Antigravity sends forms and accepts answers once advertised; what is
  unproven is the finished Mac desktop app on the upgraded UI toolkit, which only a manual Mac try checks.
- On Q2, multi-line plain-text fields (`format: None`) already use `TextInputState::new_composer` and render `\n`
  visibly in the review screen and history row; rejecting `\n` in `elicitation.rs` (`read_text` and
  `questions_inconsistent`) contradicts the rule's rationale. Keeping `\t` and standalone `\r` rejected avoids nearly
  invisible rendering in GPUI Kit.
- On Q3, commit `d05fe1a72` (#6073) added `ticker::after` wake-up redraws, dimmed buttons, and "Answer the approval
  above first" to `RenderedAsk` right after question forms landed, while `view/question_dock.rs` got none of them—so the
  two copies have already drifted into a live user-visible bug.
- On Q4, `debug_farhelm()` in `crates/farhelm-helm/src/provisioning.rs` assumes the pre-Rust-1.100.1 `target/debug/deps`
  layout and causes three install/update/uninstall tests to print `SKIPPED` and exit green.
- On Q5, session switches and ordinary stream reconnects keep unsent form answers, while quitting the app, resetting the
  helm connection, or withdrawing a question discards them—matching `R-KD04V`/`R-F8PMQ` for prompt drafts and avoiding
  disk storage of unsubmitted text, but still risking lost multi-paragraph writing.

## Where the members differed

- **Q4:** All three agreed from the start to fix the three skipping tests immediately.
- **Q1:** Member C initially favored adding an opt-in drift test (`unsure`) because `elicitation.rs` uses a strict
  schema allowlist; in round 2 C joined A and B on trying by hand on a Mac first.
- **Q2:** Member B initially favored a small plan to cover restored forms and line endings; in round 2 all three
  converged on fixing it now (A and B also proposed normalizing `\r\n`, while C preferred `\n` only).
- **Q3:** In round 1, Member A wanted to leave the copies separate, B wanted a planned follow-up, and C wanted an
  immediate fix. Once round 2 verified that `#6073` had already caused user-visible drift on `main`, A and B moved to
  Option C (fix now) while C moved to Option B (small plan because it touches `RenderedAsk` and goldens).
- **Q5:** Member A initially said nothing else needed action, then joined B (`unsure`) in round 2 on proposing a
  maintainer-decided follow-up for recovering unsent writing across quit/reset/withdrawal; C held that Farhelm's
  existing non-persistent draft rule should stand and only the Q3 visual parity gap needs fixing.

## Members' answers

### Q1: A, first answer

#### As the user

I'm working in an Antigravity (Farhelm) session on my Mac. The agent needs a choice from me, so a form appears over the
empty prompt. I pick with the arrows, maybe type a line, and submit. I'd care if keys went to the wrong place, dictation
or an input method misbehaved, or the form never came up. I'd notice any of those the first time.

#### Decision

Try it by hand on a Mac now, as the start of ordinary daily use: one multiple-choice question and one with several parts
and some typing. Don't add an automated test, and don't hold the feature back.

#### Why

What's unproven is mostly how it feels and behaves on a Mac, and an automated agent test wouldn't show that. Whether the
agent asks through forms is less open than the brief suggests. In the earlier trials, the real Antigravity sent forms
once it was told they were supported, and it accepted the answers. What's missing is the finished Farhelm working with
it.

If it goes wrong, the usual result is a refused form with a visible reason, or a question in plain chat. An automated
test costs vendor usage on every run, and daily use covers the same ground. It becomes worthwhile if forms prove
unsteady or an Antigravity upgrade breaks them.

#### What the user would still run into

- A Mac-only fault could appear in the first real use. Nothing fundamental requires that, but the short try removes most
  of the risk, so it's small.
- A later Antigravity version could send forms Farhelm refuses. The user is told each time. Small.

#### Doubts

The try has no date. It should happen before the next stable release.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I'm in an Antigravity (Farhelm) session on my Mac and the agent asks me to choose. I pick an option, perhaps type a
sentence, and send it. If keys, clicks or dictation misbehave, I'd notice at once. If a later Antigravity version sends
a form Farhelm can't show, I'd see a line saying the question was declined and why. That would annoy me, but it wouldn't
be hidden.

#### Decision

Try it by hand on a Mac now, in one or two turns with a newly started agent: one choice with a written answer, and one
batch that ends in the review. Don't add an automated real-agent test yet.

#### Why

The open question is how the finished feature behaves on a Mac, and only the hand try answers that. Real Antigravity
already sent forms and accepted answers in the earlier trials.

Forms break visibly, and someone about to use this every day would see it quickly. An automated test spends usage on
every run, and it can fail just because the agent chose to ask in chat.

#### What the user would still run into

- An Antigravity update could make Farhelm decline forms until it is fixed. An automated test might catch that sooner,
  but only if someone runs it after the update. The user is told each time and can still answer in chat. Small.

#### Doubts

If forms prove unsteady, or many people come to rely on them, the test becomes worth its cost.

#### What changed

My answer hasn't. C is right that Farhelm accepts only a strict set of form features, so an update could get every form
declined. That is the best argument for a test. But each refusal is announced, so daily use reveals the same thing. I
took B's point about starting a fresh agent and including a batch.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I ask Antigravity to give me a choice of approaches before it starts work. I expect to pick one, add a qualification,
and see the agent carry on with both parts of my answer. If it asks in ordinary chat instead, I might never realize the
new feature isn't working. If pressing Enter sends an unfinished answer while I'm composing text, I'd be considerably
more bothered.

#### Decision

Try it by hand on a Mac now, with permission to spend one or two real turns. Include a choice with a written answer and
a batch of questions with a review. Leave automated live testing for later.

#### Why

The earlier live trials established that Antigravity offered forms and understood the answers. The scripted tests
exercise Farhelm's handling of those exchanges, including reconnects and interrupted turns. The missing evidence is
whether the finished pieces work together on the machine where they'll be used.

A short trial can cover that, including clicking, typing, composing text and checking what the agent actually received.
Start a fresh agent, since an existing one retains its original capabilities.

An automated live test would spend usage repeatedly and could fail simply because the agent chose to ask in chat. It
would still leave the Mac interaction untested.

#### What the user would still run into

A later Antigravity update could break forms without a test catching it. A recurring live check could catch some such
changes earlier. The chat fallback and visible refusal notices make this a tolerable risk initially.

#### Doubts

Repeated failures to get a form, or a vendor change that breaks an established exchange, would justify revisiting
automation.

Option: A Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I ask Antigravity to offer three approaches, pick one and add a qualification. I want to see that the agent understood
both answers. If it asks in ordinary chat instead, I might never realize that forms aren't working. If pressing Enter
sends an unfinished answer while I'm composing text, I'd be considerably more bothered.

#### Decision

Try it by hand on a Mac now, with permission to spend one or two real turns. Include a choice with a written answer and
a batch of questions with a review. Leave automated live testing for later.

#### Why

Earlier live trials established that Antigravity offered forms and understood the answers. Scripted tests exercise
Farhelm's handling of those exchanges. The missing evidence is whether the finished pieces work together on the Mac,
including clicking, typing and composing text.

Start a fresh agent, since an existing one retains its original capabilities. Check what the agent actually received.

An automated live test would provide useful evidence after upgrades, but it could also fail because the agent chose to
ask in chat. It would still leave the Mac interaction untested.

#### What the user would still run into

An upgrade could introduce a form Farhelm refuses. A recurring live check could catch some such changes earlier. The
visible refusal notice and the maintainer's imminent daily use make this a tolerable risk initially.

#### Doubts

A demonstrated incompatibility would make recurring testing considerably more attractive.

#### What changed

C identified a concrete reason an upgrade could break forms. The strict acceptance rules strengthen the case for
automation, but a successful automated example would still cover only the particular form the agent produced. I'd first
establish how reliably that example can be elicited.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I open an Antigravity (Farhelm) session on my Mac and the agent wants to ask me a multiple-choice question. Because
neither the real Antigravity agent nor a Mac has been tested with the finished forms—and the desktop app's UI toolkit
was just upgraded too—I could hit a broken first impression: the agent might not send a form at all, might send a
slightly different shape that Farhelm declines, or Mac typing, mouse clicks, and input methods might misbehave. Later,
an Antigravity update could quietly change its form format and break forms again. I want a quick real try on a Mac now,
and I want future Antigravity updates checked so breakage doesn't surprise me mid-session.

#### Decision

Try question forms by hand right away on a Mac in one or two turns of normal use, and add an opt-in automated real-agent
test that checks Antigravity's live form handling when the drift suite is run.

#### Why

A short manual try on a Mac is the only way to check Mac keyboard, mouse, input-method, and upgraded UI-toolkit behavior
alongside live negotiation, and it fits naturally into the Mac walkthrough already planned.

Adding an opt-in drift test (`drift/` alongside `acp_base` and `acp_mid_turn_prompt`, run only via
`scripts/run-harness-drift.py`) matches Farhelm's established pattern for Antigravity (Farhelm) and for Claude/Muse
question dialogs in `screen_status`. It matters especially here because `elicitation.rs` enforces a strict schema
allowlist: any new JSON Schema keyword Antigravity adds in an update will cause Farhelm to decline every form wholesale.
Because drift tests are opt-in, they spend no usage in normal runs.

#### What the user would still run into

Automated drift tests run on Linux without the desktop UI, so Mac-specific regressions still depend on manual use
(nothing fundamental prevents Mac UI automation, though it is heavy for an experimental feature; manual daily use makes
this small). Also, a live model can occasionally answer in plain chat instead of using a form, so the drift test prompt
must be written carefully.

#### Doubts

Antigravity (Farhelm) is still experimental, and the maintainer is about to daily-drive it on a Mac anyway; a sensible
person could choose A and skip writing a drift test unless real Antigravity proves unsteady or the feature leaves
experimental status.

Option: B Confidence: unsure Limits: small

### Q1: C, final answer

#### As the user

I open an Antigravity (Farhelm) session on my Mac and ask it to give me a structured choice. Because neither the
finished form flow with the real Antigravity agent nor a Mac has been tried yet—and the desktop app's UI toolkit was
just upgraded—I want a quick real try on a Mac right away to make sure the form opens, clicks, typing, and input methods
work cleanly. I wouldn't want extra automation holding this up while the feature is still experimental.

#### Decision

Verify question forms by hand right away on a Mac in one or two turns of normal use (including a single screen with
typing and a multi-step batch with review), and leave automated real-agent testing out for now.

#### Why

Earlier live trials already showed that real Antigravity sends forms and accepts answers once advertised; what is
genuinely untested is the finished desktop app on a Mac with the new UI toolkit, which a Linux drift test cannot check
anyway.

Adding an opt-in drift test now also differs from `acp_base` and `acp_mid_turn_prompt`: those drive deterministic
protocol steps, whereas asking a model to invoke a structured form can fail merely because the model chooses plain chat
instead. Meanwhile, if a future Antigravity upgrade adds an unsupported schema keyword to a form, `elicitation.rs` fails
safely and visibly with a refusal notice rather than silently breaking sessions. Daily Mac use will catch that while the
feature stays experimental, and automation can be added later if forms prove unsteady.

#### What the user would still run into

A future Antigravity update could change its form shape and cause Farhelm to decline forms until noticed in daily use.
An opt-in drift test could catch some of those earlier, at the cost of recurring vendor usage and prompt fragility;
because refusals are visible and chat fallback keeps working, this is small.

#### Doubts

The manual Mac try should happen before the next stable release so a Mac-only UI or input bug doesn't ship unnoticed.

#### What changed

I moved from Option B (`unsure`) to Option A (`confident`). Members A and B convinced me that because earlier trials
already checked live form exchange, the real gap is Mac and toolkit feel (which a Linux test misses), and an
LLM-prompted form test risks flaking on plain-chat replies for a still-experimental feature whose refusal failure mode
is already visible and safe.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

The agent asks "What should the commit message be?" and suggests a title, a blank line and a short description. I'd
expect to see that text, edit it and submit. Instead I get a notice that the question was declined because of hidden
characters, and the agent carries on without me. I'd be annoyed, because a line break isn't hidden, and I never got to
answer.

#### Decision

Show the form, with the suggested text on several lines, whenever the field accepts several lines. Keep refusing
characters the user really can't see. Make this a small fix now, without a separate plan.

#### Why

The rule exists so that nobody sends text they couldn't see. A line break in a multi-line box is visible. That box
already lets the user type line breaks, so Farhelm refuses from the agent what it accepts from the user.

I found no sign that Antigravity sends such suggestions. The recorded trials mention no suggested answers at all, so
this may be rare. But the fix is very small: the same check in two places, a test and a sentence in the rule. Farhelm
already allows line breaks and tabs in a session's first message. Tabs should be allowed here too if the box shows them
properly.

#### What the user would still run into

- A suggestion with truly invisible characters still declines the form. A few combined emoji contain one. Farhelm could
  show such characters visibly instead, but a typical user is unlikely to meet this in a suggested answer. Small.

#### Doubts

Waiting for evidence is defensible. I prefer the fix because it costs so little and the failure takes a decision away
from the user.

Option: C Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

The agent suggests a commit message with a title, a blank line and a paragraph, and asks me to adjust it. Today the
question is refused because of "hidden characters" and the agent goes on without me. I'd be baffled, since I can type
the same lines into that box myself.

#### Decision

Fix it now in a small change. Show suggested answers with line breaks wherever the box takes several lines. Treat
Windows line endings as ordinary line breaks. Keep refusing tabs, stray carriage returns and all other hidden
characters, and keep refusing line breaks in one-line fields.

#### Why

The rule protects people from sending text they couldn't see, and a line break in a multi-line box is visible.

B's concerns are real but fit in one small change. Windows line endings can be converted once, when the form arrives, so
the box, the review, the saved form and the answer all hold the same text. The check on restored forms needs the same
exception. Tests should cover blank lines and a restored form. None of this leaves a design question that needs a plan.

#### What the user would still run into

- A suggestion containing a tab, such as a snippet of code, still gets the whole question declined. A tab can draw
  almost no gap in this box, so the user might not see it. Showing it clearly would take work on the text box. Rare in a
  suggested answer, so small.
- Other invisible characters still decline the form. Small.

#### Doubts

I found no sign that Antigravity sends such suggestions, so this may rarely matter.

#### What changed

I dropped my suggestion to allow tabs. C was right, and the text box's own notes say a tab can be nearly invisible. From
B I took the Windows line endings and the restored forms. I still prefer the immediate fix.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I ask the agent to propose a commit message and let me edit it before proceeding. It suggests a subject and a paragraph
explaining the change. Instead of seeing the suggestion, I get a warning about hidden characters and the agent continues
without my answer. I'd find that baffling. I can type the same two paragraphs into an answer myself.

I found no evidence that Antigravity has actually offered this particular kind of suggestion.

#### Decision

Plan a small follow-up allowing ordinary line breaks in suggested answers wherever the field accepts several lines. Keep
rejecting hidden characters and line breaks in single-line fields.

#### Why

The reason to reject a suggested answer is that I might send something I couldn't see. A displayed line break in a
multiline editor doesn't have that problem. Rejecting the entire question also deprives me of all its other choices.

Farhelm already distinguishes unrestricted text from dates, addresses and other single-line values. The change needs to
cover both incoming forms and forms restored after a supervisor restart. It should verify that the editor, review,
submitted answer and history agree, including on blank lines and conventional Windows line endings. Leave the general
protection against invisible and direction-changing characters intact.

That is a bounded change worth making, but there's no demonstrated interruption to current work that calls for an
immediate fix.

#### What the user would still run into

A form containing genuinely unsafe defaults would still be declined. Supporting those would require an unmistakable way
to inspect and edit the exact hidden content. I see little reason for an ordinary suggested answer to need it.

#### Doubts

The uncertain part is how often the improvement would be used.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

Antigravity suggests a commit message with a subject, a blank line and a paragraph explaining the change. Instead of
seeing it and getting to edit it, I get a warning about hidden characters and the agent continues without my answer. I'd
find that baffling. I can type the same paragraphs into the answer myself.

#### Decision

Fix this now in a small PR. Accept ordinary line breaks in multiline plain-text suggestions, including Windows-style
line endings. Keep rejecting standalone carriage returns, tabs, other hidden characters and line breaks in single-line
fields.

#### Why

The protection exists to prevent sending something the user couldn't see. A line break displayed in a multiline editor
meets that requirement.

Accept `\n` directly and convert each `\r\n` pair into one `\n` before validating the resulting suggestion. Apply the
same rule when restoring a pending form. Keep the general unsafe-character check unchanged. Test editing, review,
submission and history against the resulting text, including blank lines and length constraints.

That is a sufficiently narrow change to make directly.

#### What the user would still run into

A suggestion containing tabs or invisible formatting characters can still cause the entire form to be declined.
Supporting those safely would require making their presence unmistakable in the editable field. The recorded examples
contain no such defaults, and there's little evidence that ordinary suggestions depend on them.

#### Doubts

None.

#### What changed

A and C persuaded me that the necessary checks fit comfortably into a small PR. C's observation about how the editor
displays control characters also gives a good reason to distinguish paired Windows line endings from standalone carriage
returns and to leave tabs out.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

Antigravity asks me to review or tweak a short multi-line note, commit message, or description in a plain text box, and
pre-fills a two-line suggested answer. Instead of showing the form so I can edit and submit it, Farhelm declines the
entire form and prints a warning that the agent's suggested answer contained "hidden characters." The agent continues
without my input, leaving me confused and worried about a security issue that wasn't there, even though I can freely
type multiple lines into that very box myself.

#### Decision

Allow ordinary line breaks in suggested default answers for multi-line plain text fields, while keeping carriage
returns, tabs, and all other hidden or control characters rejected everywhere and keeping line breaks rejected on
single-line formatted fields like dates, emails, and addresses. Fix this now in a small follow-up PR.

#### Why

Plain text form fields (`format: None`) already render in a growing multi-line editor (`TextInputState::new_composer`),
and the review screen and answered history row already display line breaks visibly via `layout_lines`. Rejecting `\n`
there contradicts the rule's own rationale—stopping invisible or reordered text—and produces a false "hidden characters"
warning.

Keeping `\r` and `\t` rejected matters: GPUI Kit renders lone `\r` literally rather than as a line break and can
collapse `\t` to a near-zero gap. The fix is two tiny predicates in `elicitation.rs` (`read_text` and
`questions_inconsistent`), a unit test, and a one-sentence clarification in the supervisor contract—simple enough to fix
immediately rather than waiting to get burned or opening a full plan.

#### What the user would still run into

A suggested default using Windows-style `\r\n` line endings would still be declined (avoidable by normalizing `\r\n`,
though Unix ACP agents emit `\n`, so small). A very tall multi-line default scrolls inside the capped text box just like
a long wrapped paragraph, so the user has to scroll to read every line before submitting; on multi-step forms, the
review screen shows it in full.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

Antigravity asks me to edit a short commit message or multi-line note in a plain text box and suggests two lines
separated by a blank line. Today Farhelm declines the entire form with a warning about "hidden characters," and the
agent moves on without my answer—even though I can freely type multiple lines into that exact box myself.

#### Decision

Allow ordinary Unix line breaks in suggested default answers for multi-line plain text fields, while keeping carriage
returns, tabs, and all other hidden or control characters rejected everywhere and keeping line breaks rejected on
single-line formatted fields (dates, emails, addresses). Fix this now in a small follow-up PR without a separate plan.

#### Why

Plain text fields (`format: None`) already use a growing multi-line editor (`TextInputState::new_composer`), and the
review screen (`dock_prose`) and answered history row (`question_body`) already split and render `\n` visibly via
`layout_lines`. All that rejects `\n` is the same `is_presentation_unsafe` check in two places in `elicitation.rs`
(`read_text` for incoming forms and `questions_inconsistent` for restored checkpoints), plus one sentence in the
supervisor contract and a unit test.

Exact character scope should be `\n` only: in `text_input.rs`, GPUI Kit's 2-space tab stops can draw `\t` as almost zero
width (so tabs do not reliably show, answering Member A's condition), and GPUI Kit leaves `\r` as a literal character at
line end rather than a clean break while normalizing `\r\n` would silently rewrite the agent's suggestion. Because
downstream editor, review, and history rendering already support `\n`, a full plan (Option B) is unnecessary overhead.

#### What the user would still run into

A suggested default with `\r\n` endings or tabs is still declined (avoidable by normalizing `\r\n`, though Unix ACP
agents emit `\n`, so small). A tall multi-line default scrolls inside the capped text box like any long wrapped
paragraph; multi-step forms show it in full on the review screen.

#### Doubts

None.

#### What changed

Held Option C and sharpened the character scope from the code. Member B's strongest argument for a separate plan (Option
B) is making sure incoming forms, restored checkpoints, review, history, and `\r\n` agree, but checking `transcript.rs`
and `text_input.rs` confirms review and history already handle `\n` and `\r`/`\t` should stay rejected, leaving only a
two-line predicate fix in `elicitation.rs`.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I'm typing when a permission request or a question appears. I want the key already on its way to do nothing. Both do
that today, after the same short wait. I couldn't tell whether they share code, and I wouldn't care. I can't think of a
situation where joining them changes anything for me.

#### Decision

Leave both as they are, and don't plan work for this. If someone later changes how the wait works, they should join the
two then.

#### Why

The two are less separate than the brief says. Both already use the same 0.4-second setting and the same test for
whether something is covering them. What exists twice is a few lines that note when each came into view and check
whether enough time has passed. So the likeliest ways to drift apart, a different delay or a different idea of
"covered", are already prevented.

The two also differ for good reasons. A form can be minimized, and its wait restarts when the review screen appears. A
permission request does neither. Joining them would mean changing working approval code, where a mistake could approve a
command by accident, for no visible gain.

Codex and Claude sessions are meant to use these same two surfaces, so they shouldn't need a third copy.

#### What the user would still run into

None

#### Doubts

If a third surface ever needs the same wait, one shared version becomes worthwhile.

Option: A Confidence: confident Limits: none

### Q3: A, final answer

#### As the user

I finish the last question, the review appears, and I press Submit straight away. Or I press it while an approval dialog
is open elsewhere in the window. The button looks ready, but nothing happens and nothing tells me why. I'd think Farhelm
had frozen. Permission requests already handle this properly, so the difference would seem arbitrary.

#### Decision

Fix it now in one small change. Submit, Decline and Cancel question look unavailable until they work, and become
available by themselves when the short wait ends. While an approval dialog holds them back, the form says "Answer the
approval above first", as permission requests do. Both use one shared version of the wait.

#### Why

A button that looks ready and silently does nothing is a failure the user isn't told about. The maintainer has already
had the same problem fixed for permission requests and chose those words, so the design is settled.

Share only the part that notes when something came into view, when the wait is over, and when to redraw. Keep the
separate checks of which request or which review is on screen, because they protect different things. That limits the
change to the approval code, whose tests must keep passing. Choosing options, moving between steps and minimizing stay
available throughout.

#### What the user would still run into

- A press during the first 0.4 seconds is still ignored. That is necessary, since Farhelm can't tell a deliberate press
  from a stray one.
- An approval dialog holds back the form even when they don't overlap. This follows the maintainer's rule for permission
  requests, and the form now says so. Small.

#### Doubts

The brief dimming at each new review should be checked by eye on a Mac.

#### What changed

I was wrong that nothing visible was at stake. I checked, and forms neither dim these buttons nor explain the block,
while permission requests do both. The copies have drifted apart, which removes my main argument. I prefer C's timing to
B's because the visible fault exists today and the design is already decided.

Option: C Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I press Enter to finish the last question and immediately press it again. I want a chance to read the review before
anything goes out. Equally, when I come back from another window, I don't want the click that brought me back to approve
a command.

I'd also expect a button that looks ready to work when I press it. Today a form can look ready while it's still ignoring
my answer.

#### Decision

Plan a small follow-up to share the safety delay and show when the form's irreversible actions become available, as
approval requests already do. Keep navigation and editing responsive throughout.

#### Why

The two implementations already share the duration, the test for whether the window is active and uncovered, and much of
what resets the delay. The remaining duplication concerns when something was actually shown and when enough time has
elapsed.

There is already a visible difference. Approval buttons dim during the delay and arrange to redraw when it expires. Form
buttons check the delay when activated but look available throughout. The earlier council decision about approval
buttons applies equally here.

Share that timing and presentation behavior. Keep the separate checks that establish which permission option was visible
and which form or review is current. Those protect different things. Test both before changing working approval code.

#### What the user would still run into

A deliberate fast second press can still be ignored. Removing that inconvenience would weaken protection against an
indistinguishable accidental press. A visible indication makes retrying straightforward.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I reach the review screen and immediately press Enter. Nothing happens, although Submit answers looks ready. Another
time an approval for a different session appears above my form, and again the buttons look available but do nothing. I'd
wonder whether Farhelm had stopped responding.

#### Decision

Fix this now in a small PR. Give forms and approvals the same safety delay and visible indication of readiness. When an
approval blocks a form, explain that it has to be answered first.

#### Why

The duration and the checks for whether the window is active and uncovered are already shared. The behavior has
nevertheless diverged. Permission requests dim their buttons and arrange to redraw when the wait ends. Forms still
advertise actions they will ignore.

Share the timing, reset and redraw behavior. Use it to dim Submit, Decline and Cancel question until available, and give
the blocking explanation in the footer, hover text and spoken names. Keep editing and navigation responsive.

The two surfaces still need their own checks for what the user actually saw. Preserve those checks and test stale
clicks, held keys, reconnects, covering dialogs and the transition to review.

#### What the user would still run into

A deliberate fast second press can still be ignored because it is indistinguishable from an accidental one. An unrelated
approval can still delay submission. Allowing simultaneous responses would require revisiting the maintainer's existing
decision about approvals taking precedence.

#### Doubts

None.

#### What changed

I previously favored planning this work. The confirmed divergence and the existing approval implementation make a direct
fix more compelling. A's concern about changing working approval code is valid, which is why I'd share only the common
behavior and preserve each surface's separate safeguards.

Option: C Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm answering a question from Antigravity. I finish the last step, move to the review screen, and immediately click
Submit answers—or an approval dialog from another session pops up at the top of Farhelm while my question form sits open
at the bottom. Today, Submit, Decline, and Cancel question stay bright and look ready to click, and hovering says they
will send my answer, yet clicking them or pressing Enter silently does nothing. I wouldn't know whether Farhelm froze or
why the buttons stopped working.

#### Decision

Unify the 0.4-second safety delay between permission requests and question forms right away in a small direct fix, and
use that shared guard to give question forms the same dimmed-until-ready buttons and "Answer the approval above first"
feedback that permission requests already have.

#### Why

The two copies have _already_ drifted apart on `main`. Right after question forms landed (`66f4bfc9c`), commit
`d05fe1a72` (#6073) added three things to `RenderedAsk` in `view.rs`: a wake-up redraw timer (`ticker::after`) when the
0.4-second pause ends, dimmed buttons while `!ask_ready`, and the "Answer the approval above first" line, tooltip, and
spoken name while an approval dialog waits. `Dock` in `view/question_dock.rs` got none of them: it still uses a bare
`shown_at` cell with no redraw wake-up and dims buttons only for `dock.sending || !self.is_live()`.

Extracting a small shared guard helper (timestamp, redraw deadline, drawing counter, disarm/arm) fixes a live
silent-ignore bug and stops the next guard change from splitting them again. `RenderedAsk` already has thorough unit
tests covering every cover, redraw, and stale-press case, keeping the risk of touching approval code low.

#### What the user would still run into

Clicking or pressing Enter during the 0.4-second pause still won't submit (necessary—that is the safety guard). An
approval dialog from an unrelated session still holds up submitting a question form until answered, following the
maintainer's settled rule for permission requests (avoidable only by checking geometric overlap, small). Dimming
Submit/Decline/Cancel for 0.4 seconds on new forms and review transitions should be checked by eye on a Mac so it feels
crisp rather than sluggish.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I'm answering an Antigravity question form. I click Next to reach the review screen and immediately click Submit
answers, or an approval dialog from another session opens at the top of Farhelm while my form sits open at the bottom.
Today, Submit, Decline, and Cancel question stay bright and look clickable, and hovering promises they will send my
answer, yet clicking them or pressing Enter silently does nothing.

#### Decision

Plan a small follow-up to share one 0.4-second safety-delay core between permission requests and question forms, and use
it to dim Submit, Decline, and Cancel question until ready (redrawing automatically when the pause ends) and explain
when an approval dialog holds them back, while keeping form navigation and editing responsive.

#### Why

The chair verified on `main` that the two copies have already drifted in user-visible behavior: commit `d05fe1a72`
(#6073) added the `ticker::after` wake-up redraw, dimmed buttons while unavailable, and the "Answer the approval above
first" notice/tooltip/spoken name to `RenderedAsk` in `view.rs`, while `Dock` in `view/question_dock.rs` got none of
them. Leaving them separate (Member A's Option A) leaves a live silent-ignore bug on `main` and invites the same split
next time.

Sharing the presentation-timestamp, redraw-deadline, and drawing-counter core fixes that while keeping each surface's
distinct rules separate (per-option visibility for permission requests; review reset and live navigation/editing for
question forms). Moving to a small follow-up plan (Option B) over a direct fix PR (Option C) fits the real scope: like
#6073 itself, this touches security-sensitive `RenderedAsk` approval code, `CONTRACT/direct-agents.md`, tests for both
surfaces, and question-dock visuals/goldens, so it benefits from Farhelm's spec-compliance and independent code review
gate.

#### What the user would still run into

A deliberate fast click or Enter within 0.4 seconds is still ignored (necessary—that is the safety guard). An approval
dialog from an unrelated session still blocks submitting a question form until answered, matching the maintainer's
settled rule for permission requests (avoidable only by checking geometric overlap, small). The brief dim moment on new
forms and review transitions should be checked by eye on a Mac.

#### Doubts

None.

#### What changed

I moved from Option C to Option B. Member B's point about carefully testing and reviewing changes to working
approval-guard code—and the fact that bringing `question_dock.rs` to full #6073 parity touches `RenderedAsk`, product
contracts, and visual goldens just like #6073's own small plan—makes a small planned follow-up safer than an informal
direct PR.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I add a new machine, update it, or uninstall Farhelm from it. I expect that to work, and I expect an uninstall to clean
up properly. I'd never see these tests. I'd see a release where setting up a host is broken, or where uninstalling
leaves things running, because the check that should have caught it did nothing and reported success.

#### Decision

Fix it now as a small change, so that these tests find the built program again. When it really is missing, they should
fail and say how to build it, rather than count as passed.

#### Why

Setting up and removing hosts are core promises, and a mistake there affects someone's machine. A check that says
"passed" without running is worse than none, because people rely on it. It has already misled someone: one recent report
explained the skip as the program not being built yet.

The cause is narrow. All three tests look for the program in one fixed place relative to themselves, through one shared
lookup. The release process still tests setup on another Linux system, and it names the program explicitly, so this
isn't a total blind spot. But that comes late and doesn't replace these tests.

There is no design question here that needs a plan.

#### What the user would still run into

None

#### Doubts

I ran nothing, so the new folder location comes from the landing report. Failing loudly means that anyone running only
this group of tests must build the program first. If that proves too annoying, finding the program is the essential
half. The tests should still skip on a machine that lacks the system service they need.

Option: C Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I update Farhelm on a host while I have work running there. I expect the session to survive. When I uninstall it, I
expect the running pieces to stop cleanly. I'd care a lot if an update broke either behavior, even though I'd never see
the test results that should have caught it.

#### Decision

Fix the tests now in a separate small PR. Ordinary runs intended to verify these operations should use the current build
automatically and fail visibly if they cannot obtain it.

#### Why

The three tests exercise something valuable with a real program, including updating a host with a running session and
stopping a live terminal during uninstall. The later sandbox work demonstrated that all three can run successfully when
given the program explicitly.

The brief overstates what's established about Rust. The tests assume a particular directory layout, but the sandbox
report also describes a run where the program hadn't been built. They print `SKIPPED` before returning successfully, so
the ordinary pass count conceals the distinction.

Fix both problems at their source. Have the relevant test setup ensure the program is built and supply its location from
the build result. Preserve the explicit override for environments needing a different build. Verify that a missing
required program produces a failure and that all three tests actually execute.

#### What the user would still run into

Some machines lack a running service manager or usable SSH. Those tests genuinely need that infrastructure. Report such
omissions distinctly, and require execution where the test environment promises those facilities.

#### Doubts

I couldn't establish that the compiler upgrade alone caused every reported skip. The demonstrated coverage gap warrants
the same fix either way.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I count on Farhelm to install, update, and uninstall cleanly on my hosts without breaking running sessions. I wouldn't
see a test harness skipping itself directly, but if the automated tests for installing, updating, and uninstalling hosts
silently report "passed" without running, a broken host upgrade or uninstall can reach me undetected.

#### Decision

Fix the three host install, update, and uninstall tests immediately in a small follow-up PR so they automatically locate
(or build) the Farhelm binary under the current Rust toolchain and fail loudly rather than silently passing whenever
that binary is missing.

#### Why

`debug_farhelm()` in `crates/farhelm-helm/src/provisioning.rs` walks up from `std::env::current_exe()` assuming
`target/debug/deps/<test>` sits next to `target/debug/farhelm`, and all three callers
(`uninstall_stop_ends_a_live_terminal_host`, `provisioning_and_update_over_ssh_preserve_an_operable_session`,
`local_provisioning_and_update_preserve_a_running_session`) print `SKIPPED` and return success when it yields `None`.
Since Rust 1.100.1 (#6051), that assumption fails on every ordinary run—already causing silent skips in two plan
landings (`direct-agent-antigravity-questions` and `sandbox-template-places`). Even before #6051, the helper could skip
if `farhelm` wasn't prebuilt or silently test a stale binary.

Moving these tests into `crates/farhelm/tests/` (where Cargo builds `farhelm` automatically and supplies
`env!("CARGO_BIN_EXE_farhelm")`, keeping `FARHELM_TEST_BINARY` as the cross-distro CentOS override) is the cleanest fix
if their `provisioning.rs` helpers can be exposed under `test-seams`; otherwise, fixing the path lookup and panicking
when the binary is absent still eliminates silent passes at minimal cost.

#### What the user would still run into

None for Farhelm users once coverage is restored. On machines without a usable systemd user manager or passwordless SSH
target, those tests still cannot exercise live systemd or SSH installation, which is fundamental.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I answer forms, sometimes put one aside, and sometimes lose the connection for a moment. I want my text kept, and I want
to know when a question was withdrawn. Both happen. If the agent seems stuck, I want to know I can stop it. After lost
output, Farhelm tells me to cancel the turn if it seems stuck.

#### Decision

Nothing else needs its own follow-up. The existing note for the next docs refresh covers the outdated pages.

#### Why

I went through the rest of the report:

- **Questions cancelled after lost output:** right. The agent may have moved on, and the user is told.
- **Undo forgotten after a disconnect:** the text itself survives, which is what matters.
- **Errors shown above the buttons:** better than beside a field that may be scrolled out of view.
- **An agent reusing a question's number:** needs a faulty agent and unlucky timing. While the first question still
  waits, Farhelm notices and stops the run.
- **Forms that seem to ask for a password:** a sensible, visible refusal.

#### What the user would still run into

- After a brief disconnect, undo in a form's text box may not go back past it. This comes from the interface toolkit and
  could be worked around. It needs a disconnect in the middle of an answer and then an undo, and no text is lost. Small.
- If the agent sends a garbled question, the turn waits until the user stops it. The notice only says that a line was
  ignored. Farhelm can't answer a question it couldn't read, but the notice could suggest stopping the turn. This needs
  a faulty agent. Small.

#### Doubts

If garbled messages turn up in real use, improve that notice.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I spend several minutes on a batch of questions and write a paragraph about a constraint. Then I quit the app to finish
an update, or Farhelm loses track of the agent and withdraws the question. When I come back, my paragraph is gone. I'd
be annoyed, and I'd write long answers somewhere else from then on.

#### Decision

Plan one follow-up, for the maintainer to confirm: text the user wrote but hasn't sent should survive quitting the app
or losing the app's connection. It should cover prompts and form answers alike. If a question is withdrawn unexpectedly,
the written text should stay recoverable, but never be sent to another question by itself.

The buttons that look ready when they aren't need no separate item. Q3 covers them.

#### Why

B is right about the facts. Form answers survive switching sessions, but not quitting, a full reconnect or a withdrawn
question.

This isn't specific to forms. Farhelm has a general rule that half-typed text doesn't survive such a reset, and a
half-written prompt is lost the same way. Fixing only forms would create a difference nobody could guess.

The maintainer has already asked that prompts an agent never received be kept, even after the app is closed. This is the
same concern. But it changes a deliberate rule and means storing private text, so it needs their decision and a plan.

#### What the user would still run into

- Undo in a form's box may not reach back past a disconnect. The text stays. Small.
- If the agent's question arrives garbled, the turn waits until the user stops it. Farhelm can't answer what it couldn't
  read. Necessary.

#### Doubts

How long to keep unsent text, and where, is open. The maintainer may be content with the present rule.

#### What changed

I had missed that written answers can be lost, and losing something the user made is never small. B's finding moved me
from A. C's finding is real too, but belongs in Q3.

Option: B Confidence: unsure Limits: small

### Q5: B, first answer

#### As the user

I spend several minutes answering a batch of questions, including a paragraph explaining a constraint. The connection
breaks. When I come back, the agent is still asking exactly the same questions, but my answers are blank. Or the
question has disappeared with a warning about lost output, and I can't retrieve what I wrote. Either would make me
reluctant to write substantial answers in Farhelm again.

#### Decision

Plan a follow-up on recovering unsent answers. Preserve them through a full reconnect and app restart for the same
waiting question, and let me recover my written text separately if an unexpected interruption withdraws the question.
Never send or apply it to a different question automatically.

#### Why

There's a more consequential distinction than the report's warning about Undo. A session switch or ordinary stream
reconnect can retain the answers. A reset of the window's connection to its helm, or quitting the app, loses them.
Withdrawal also discards them. That's an explicit limit of the present design, and changing it requires revisiting the
broader draft policy and how private drafts are stored.

Cancelling questions after lost output remains sensible. Farhelm can't know what the agent withdrew. An unreadable
request also can't reliably be answered. Give the user an actionable warning if the turn may be stuck, consistent with
the already requested warning work.

The visible validation message and marked field are sensible. I wouldn't separately redesign Undo now.

#### What the user would still run into

A withdrawn question cannot safely be resumed. Recovering the text lets the user decide what to do with it. Undo history
could still disappear during an interruption. Preserving it would require retaining editor history independently.

#### Doubts

The appropriate lifetime and privacy policy for unsent drafts need a maintainer decision.

Option: B Confidence: unsure Limits: small

### Q5: B, final answer

#### As the user

I spend several minutes answering a batch of questions, including a paragraph explaining a constraint. I quit Farhelm
and reopen it later. The agent is still waiting on exactly the same questions, but my answers are blank. Or the question
disappears after an interruption, taking my paragraph with it. I'd want my writing back even if the agent no longer
needs an answer.

#### Decision

Plan a separate follow-up on recovering unsent answers. Restore them when the same question still waits after reopening
or reconnecting, and let me recover my writing separately after an unexpected withdrawal. Never send it automatically.

#### Why

A session switch or ordinary stream interruption retains the answers. A full reset of the window's connection to its
helm, or quitting the app, loses them. Withdrawal also discards them. The current plan explicitly excluded durable
drafts, so this requires a new decision about their lifetime, storage and privacy.

Cancelling suspect questions after lost output remains sensible. Farhelm can't know whether the agent withdrew them.
Keeping the user's writing separately doesn't require offering an obsolete question again.

The blocked-button feedback belongs in Q3. The validation message, existing documentation note and handling of
unreadable requests need no further work here.

#### What the user would still run into

A withdrawn question cannot safely be resumed. The user could still recover their text. Undo history might disappear
during an interruption, which would require retaining editor history separately to prevent.

#### Doubts

The appropriate retention policy for potentially sensitive unsent writing needs a maintainer decision.

#### What changed

A and C correctly distinguish losing Undo from losing the current text during a brief disconnect. That doesn't cover
quitting or a full reset. I still think losing actual writing warrants a follow-up. C's visual feedback concern is
covered by my revised Q3 decision.

Option: B Confidence: unsure Limits: small

### Q5: C, first answer

#### As the user

I have an Antigravity question form open at the bottom of Farhelm when an approval dialog from another session appears
at the top—or I just switched to the review screen and immediately click Submit answers. The Submit, Decline, and Cancel
question buttons look bright and clickable, their hover text still says "Send your answer to the agent," and nothing
tells me to wait or answer the approval above first—yet clicking them or pressing Enter silently does nothing.

#### Decision

Fix question forms so their Submit, Decline, and Cancel question buttons stay dimmed until they can actually act
(including through the 0.4-second pause and while an approval dialog is open), redraw when the 0.4-second pause ends,
and say "Answer the approval above first" in the footer, hover text, and spoken name while an approval dialog holds them
back. Fold this into Q3's small follow-up PR rather than making it separate work. Nothing else in the report needs
action.

#### Why

This is the exact user-facing bug the council and maintainer just fixed for permission requests in #6073 (`d05fe1a72`),
which landed right after question forms and updated only `ask_bar`, leaving `question_dock.rs` behind. Because Q3 alone
only asks about sharing the 0.4-second delay code, this visual and explanatory parity gap needs to be named explicitly
so it isn't missed.

Every other item in the report is sound as landed:

- Cancelling waiting forms on lost output safely avoids answering withdrawn questions without killing the session.
- Forms lost in unreadable or oversized output, and an agent reusing a request ID after an answer is sent, are
  fundamental protocol limits already handled as safely as possible.
- Showing validation errors above the pinned buttons prevents offscreen errors from making Enter look dead.
- Losing undo history across a brief disconnect or host refusal is a minor toolkit behavior (text stays intact) already
  accepted elsewhere in the app.
- The docs pages already have a note queued for the next docs refresh.

#### What the user would still run into

Undo history in a form's text field still clears if a disconnect or host refusal briefly locks editing, though the typed
text stays intact (avoidable only by patching or replacing the toolkit's undo stack; rare and minor, so small). Forms
lost in unreadable output or post-send reused IDs are necessary protocol limits.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

While an Antigravity question form is open at the bottom of Farhelm, an approval dialog from another session appears at
the top. The form's Submit, Decline, and Cancel question buttons stay bright, their hover text still says they will send
my answer, and nothing tells me to answer the approval dialog above first—yet clicking them or pressing Enter silently
does nothing.

#### Decision

Include the missing approval-dialog explanation and unavailable-button look for question forms—dimming Submit, Decline,
and Cancel question until they can act and showing "Answer the approval above first" in the footer, hover text, and
spoken name while an approval dialog waits—inside Q3's small follow-up plan. Do not add a separate follow-up for
persisting unsent form answers across app quits, full helm resets, or withdrawals, and leave everything else in the
report as-is.

#### Why

Q3 as framed only asks about unifying the 0.4-second delay, so naming the `#6073` approval-dialog explanation and
dimmed-button gap explicitly here ensures question forms don't remain silently dead under an open approval dialog.
Folding it into Q3's small plan keeps all guard-and-cover behavior in one place.

I disagree with Member B's proposal to persist unsent form answers across app quits, full helm-connection resets, or
withdrawals. Ordinary stream reconnects and session switches already preserve unsent answers. App quits and full helm
resets intentionally clear _every_ unsent draft in Farhelm—including the main prompt editor (`R-KD04V`, `R-F8PMQ`)—and
the effort brief explicitly opted out of saving form drafts to disk, which would add privacy risk for unsubmitted text.
Similarly, showing unsent text after a withdrawal conflicts with the rule not to retain unsubmitted answers and adds UI
machinery for a rare event.

#### What the user would still run into

Undo history in a form's text field still clears if a brief disconnect or refusal locks editing, though typed text stays
intact (small). Unsent form answers are still cleared on app quit, full helm reset, or withdrawal, matching prompt
drafts and avoiding disk storage of unsubmitted text (avoidable by adding persistent draft storage app-wide, small).
Forms lost in unreadable output and post-send reused IDs are necessary protocol limits.

#### Doubts

None.

#### What changed

Held Option B and addressed Member B's draft-persistence proposal. While losing a long unsent answer on quit or
withdrawal is real, Farhelm's established rule across the whole app (`R-KD04V`/`R-F8PMQ`) clears unsent drafts on
quit/reset and avoids writing unsubmitted form text to disk; the live silent-ignore bug when an approval dialog covers a
question form is the one gap that actually needs fixing alongside Q3.

Option: B Confidence: confident Limits: small
