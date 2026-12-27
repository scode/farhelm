# Follow-ups after preserving user Claude settings flags and skipping tracking hooks

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of claude-settings-flag-clash
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Because Claude keeps only the last `--settings` option on its command line, recent changes made Farhelm skip adding its
own conversation-tracking hooks whenever a custom command configured as Claude or an older saved Claude session visibly
passes `--settings`, so Claude keeps the user's settings intact. Farhelm posts a session notification explaining that
"Restart" cannot resume the conversation and how to move those settings into Claude's settings files instead, updates
its warning when Claude does not report a conversation to mention `--settings`, and warns in the launcher and template
editors. Three follow-up questions came out of reviewing this change:

1. **Skip notification omitting lost agent-command instructions and blocked notifications:** Claude's tracking hooks
   also deliver Farhelm's short introduction to its built-in agent commands (such as `$farhelm` requests) and, when "Ask
   agents to notify when blocked" is turned on for that host in Settings, the request for the agent to notify you when
   blocked. Skipping hooks omits those too, yet the notification mentions only "Restart" — matching Farhelm's existing
   notices when tracking hooks fail to attach at launch for Pi or OMP. Should Farhelm leave the wording focused on
   "Restart", update this Claude notice (and align the Pi and OMP notices where they lose the same instructions) in a
   small follow-up, or set it aside for later review?
2. **Disabled "Restart" button promising availability in a few seconds while hooks were skipped:** On a running Claude
   session where Farhelm skipped tracking hooks because the command passed its own `--settings`, the disabled "Restart"
   and "Restart with…" buttons still say that Restart normally becomes available a few seconds after starting and
   suggest sending feedback if it does not — contradicting the notification. The same misleading promise happens for
   other agents whose hooks were skipped at launch and on hosts where tracking hooks are turned off. Should Farhelm
   leave the button explanation as it is, record on the session when hooks were skipped at launch in a small follow-up
   so disabled "Restart" controls give the real reason consistently across all such cases, or set it aside for later
   review?
3. **Anything else needed after preserving user Claude `--settings` flags:** Beyond items 1 and 2 — and noting that
   hidden `--settings` options inside wrapper scripts, shell variables, or after a bare `--` were already accepted —
   does anything else in this change need a fix, follow-up, or decision? During review, the council raised what happens
   when a Claude session that already has a recorded conversation (such as an older saved session with `--settings` that
   is restarted, or a custom command whose resume command passes `--settings`) skips hooks on restart: today Farhelm
   stays silent when a session already has a recorded conversation, and the enabled "Restart" button still promises to
   resume the current conversation even though Farhelm is no longer following conversation switches inside Claude.

## As the user

1. I start Claude with my own `--settings` option. The notification tells me "Restart" will not work, and I decide I can
   live without it for this task. Later I type a `$farhelm` request and Claude does not recognize it, or I walk away
   expecting Claude to notify me if it gets stuck (because I turned on "Ask agents to notify when blocked" in Settings
   for that host) and it waits silently. Because Farhelm listed what skipping hooks cost, leaving those two losses out
   made me assume they still worked.
2. I start a Claude session whose command passes `--settings`, dismiss or miss the notification, and later hover over
   the greyed-out "Restart" button. It tells me Restart normally becomes available a few seconds after Claude starts,
   and to send feedback if it does not. I wait, nothing happens, and Farhelm is actively contradicting its own notice.
3. I have an older saved Claude session with `--settings` (where tracking worked before this update, so Farhelm already
   has a recorded conversation) or a custom Claude command whose resume command passes `--settings`. I restart it and it
   resumes cleanly. Later I switch to a new conversation inside Claude (for example with `/clear`) and spend hours on
   new work. Nothing ever told me Farhelm stopped tracking switches, and the enabled "Restart" button still says
   restarting resumes this conversation. I press "Restart" and land back in the earlier conversation.

## Decision

1. **Skip notification omitting lost agent-command instructions and blocked notifications — confident:** Update the
   Claude settings-clash notification in a small follow-up to add a brief sentence noting that Farhelm also omitted its
   agent-command introduction (`$farhelm`) and, when "Ask agents to notify when blocked" is enabled for that host, the
   request for the agent to notify you when blocked. Phrase it accurately so it says Farhelm did not ask the agent to
   notify you when blocked rather than claiming the notification command itself stopped working (an agent that already
   knows the command can still call it), and omit the instruction note when agent instructions are turned off for that
   host. Apply the same correction to the equivalent Pi and OMP hook-failure notices; leave Grok and Antigravity notices
   unchanged because their permanently installed hooks never delivered those instructions (whereas Claude, Pi, and OMP
   receive them at launch). Leaving the wording as it is was turned down because missing the blocked-notification
   request changes how closely a user needs to watch a running agent, and one sentence makes the notice truthful at
   minimal cost.
   - _Limits:_ The skipped features remain unavailable in that session because Claude honors only one `--settings`
     option (necessary until the user moves their settings into Claude's settings files, which the notice already
     explains). Even when the blocked-notification request is delivered, an agent may still fail to follow it
     (necessary). If `--settings` is hidden inside a wrapper or shell variable, Farhelm cannot detect the clash at
     launch (necessary).
2. **Disabled "Restart" button promising availability in a few seconds while hooks were skipped — confident:** Follow up
   so each session remembers when its hooks were skipped at launch, keeps that explanation when you reopen Farhelm, and
   updates it on later launches — so disabled "Restart" and "Restart with…" controls (as well as refusal messages when
   an agent itself asks Farhelm to restart the session) give the real reason instead of promising availability in a few
   seconds or asking for feedback. Cover Claude, Pi, OMP, and hosts where tracking hooks are turned off consistently in
   the same follow-up, keeping a custom command that has no resume command configured distinct (with its own
   explanation) and never discarding an already-recorded conversation. Leaving the button text alone was turned down
   because the button is where users look hours later after clearing notifications, and promising something Farhelm
   already knows will never happen misleads users into waiting or filing bug reports.
   - _Limits:_ If `--settings` is hidden inside a wrapper script, shell variable, or after a bare `--`, Farhelm did not
     skip the hooks itself and cannot know at launch, so "Restart" still shows normal readiness timing until Farhelm
     warns that Claude has not reported a conversation (necessary). Sessions already running before an update, or
     connected to an older supervisor during an upgrade that did not record a skip reason, may fall back to the generic
     or older explanation until restarted (necessary, brief, and small).
3. **Anything else needed (skipped hooks on sessions that already have a recorded conversation) — tentative
   (recommendation; all three council members favor this fix, with two unsure whether to revise the earlier
   quiet-when-recorded rule without maintainer approval):** Do both when Farhelm skips tracking hooks on a Claude
   session that already has a recorded conversation: post a session notification warning that Farhelm stopped following
   conversation switches (and omitted launch-time instructions) while "Restart" can still return to the previously
   recorded conversation, and qualify the enabled "Restart" button's wording so it says it resumes the last recorded
   conversation and may miss later switches. Keep "Restart" enabled with no extra confirmation. Doing only the button
   wording was turned down because keyboard users may never see hover help and the notification arrives right away while
   moving settings into Claude's files is still easy; doing only the notification was turned down because hours later,
   after dismissing the notification, the enabled button would still claim to resume the current conversation. This
   outcome is tentative because Farhelm normally suppresses skipped-hook notifications once a session already has a
   recorded conversation — a rule accepted when this change was first approved — and one council member also flagged
   indirect `--settings` flags behind common wrappers as an avoidable limit.
   - _Limits:_ "Restart" still returns to the earlier recorded conversation after a switch inside Claude, because
     without hooks Farhelm cannot learn about the new conversation (necessary; Claude still keeps the newer conversation
     on disk). The notification repeats on each restart while the flag stays on the command (avoidable, small, matching
     sessions without a recorded conversation). Indirect `--settings` flags hidden inside wrappers, shell variables, or
     after a bare `--` can still override either user settings (including deny rules) or Farhelm's hooks — necessary for
     arbitrary wrappers and variables, and avoidable for some common wrapper prefixes such as `env --` before
     `claude --settings` (flagged as avoidable by one council member, though already accepted earlier and warned about
     in the command editors).

## Why

1. Checking `crates/farhelm-supervisor/src/agent_kind/mod.rs` confirms Claude's `--settings` `SessionStart` hook is the
   sole channel for both `INSTRUCTIONS_POINTER` and `extra_instructions` (the blocked-agent prompt). When Pi or OMP hits
   `HookSkip::ReporterUnavailable`, `reporter_extension_args` returns early before adding `--append-system-prompt`, so
   they lose the exact same instructions (as does `HookSkip::Legacy` for instruction-supporting agents). By contrast,
   `HookSkip::PersistentSetup` covers Grok and Antigravity (TUI), where `supports_instruction_injection` is false, so
   their notices must not claim lost instructions. Adding a conditional sentence (gated on host instruction settings and
   whether the blocked-agent request was enabled) aligns `HookSkip::UserSettingsFlag` and
   `HookSkip::ReporterUnavailable` with `R-S25PS` and the maintainer's 2026-12-24 rulings
   (`2026-12-24-messages-tell-the-truth.md`, `2026-12-24-no-silent-failures.md`) at tiny cost.
2. Today the supervisor writes a `HookSkip` notification at launch and discards the skip reason.
   `crates/gui/farhelm-gui/src/session_list/restart.rs` (`not_captured_clause`) and `launcher/entry.rs`
   (`not_captured_reason`) check only `SessionInfo::persistent_hook_setup` — which covers Grok and Antigravity
   (`offers_persistent_hooks`), not Pi or OMP — and otherwise fall through to `kind.restart_readiness()`. Carrying an
   optional per-generation launch-hook skip reason on `SessionInfo` fixes Claude (`UserSettingsFlag`), Pi and OMP
   (`ReporterUnavailable`), `Legacy`, and disabled-hooks hosts (resolving
   `review_feedback_queue/disabled-hooks-restart-promises-availability.md` in the same follow-up) from one source of
   truth with backwards-compatible serialization.
3. On `567e5940c` (#6761) and `7a1e0010a` (#6764), all other parts of the plan landed cleanly
   (`with_farhelm_args_using`, `wrapper_prefix_words`, bare-`--` cutoff, `FARHELM_AGENT_HOOKS`, exhaustive harness
   dispatch, editor warnings, and the queued docs note in `website/docs-notes.d/claude-settings-flag-refused.md`).
   However, `HookSkip::requires_no_identity` in `crates/farhelm-supervisor/src/service/notifications.rs` (`R-QCJ51`)
   suppresses `UserSettingsFlag` whenever a session already has a captured conversation — which is the normal state of
   older saved Claude sessions with `--settings` (because Farhelm's `--settings` previously came last, so tracking
   worked before this update). Those exact users lose switch tracking and start instructions silently while enabled
   `RestartOffer::Resume` (`session_list/restart.rs::offer_clause`) actively says
   `"restarting resumes this conversation"`. Adding a `captured: bool` two-branch notice matching OMP's
   `reporter_mismatch_text` (revising `R-QCJ51`) and reusing Q6's `SessionInfo` launch-hook skip field to qualify
   `RestartOffer::Resume` wording fits directly into the Q5 and Q6 follow-ups at low cost. Because the planning approval
   explicitly referenced "under the usual notification rules" (`R-QCJ51`), revising that suppression goes to the
   maintainer.

## Where the members differed

- **Q5:** All three members agreed unanimously and confidently on Option B in round 1; no debate was needed. All three
  corrected the brief's grouping by noting that `persistent_hook_setup` covers Grok and Antigravity (which never
  injected instructions), whereas Pi and OMP share Claude's launch-time instruction loss under
  `HookSkip::ReporterUnavailable`.
- **Q6:** All three members agreed unanimously and confidently on Option B in round 1; no debate was needed. All three
  noted that Pi and OMP share this exact gap alongside Claude, and Member A noted that
  `review_feedback_queue/disabled-hooks-restart-promises-availability.md` tracks the same promise for disabled-hooks
  hosts and should be fixed in the same follow-up.
- **Q7:** In round 1, Member C chose Option A (`confident`, `small`), Member A chose Option B (`confident`, `small`,
  proposing a notification when hooks are skipped on a session with an already-known conversation), and Member B chose
  Option B (`unsure`, `avoidable`, proposing qualified wording on the enabled Restart button while keeping Restart
  available). In round 2, all three converged on Option B doing both — A's captured-conversation notification and B's
  qualified enabled-Restart wording — with C switching from A to B (`confident`, `small`) after recognizing that older
  saved Claude sessions with `--settings` normally already have a captured conversation. However, A dropped confidence
  from `confident` to `unsure` upon checking that the planning approval referenced the usual notification rules
  (`R-QCJ51`), and B remained `unsure` with `Limits: avoidable` (noting indirect `--settings` flags behind common
  wrappers such as `--`), making Q7 `tentative`. Best argument against the notification half of the recommendation: the
  maintainer's planning approval referenced the usual notification rules (which stay quiet once a conversation is
  captured) and may prefer keeping silence there while adopting only the qualified enabled-Restart button wording.

## Members' answers

### Q5: A, first answer

#### As the user

I run Claude with my own `--settings`. The notification says Restart won't work, and I decide I can live with that.
Later I type `$farhelm start a session for the tests`, which works in my other sessions, and Claude doesn't know what I
mean. Or I walk away because I've asked agents to notify me when blocked, and this one stops without telling me. I was
told about one loss and found the others myself.

#### Decision

The notification names everything lost: Restart, `$farhelm` requests and, if I turned it on, the request to notify me
when blocked. The equivalent Pi and OMP notice gets the same correction.

#### Why

The point of this notice is to let me decide whether keeping the flag is worth it, and it leaves out part of the price.
Farhelm's own rule says such a notice tells users what they lose. One more sentence is enough.

I checked the other agents. Pi and OMP lose the same things when their reporter can't be set up. The brief groups them
with agents whose hooks are installed permanently, but those are Grok and Antigravity (TUI). Their hooks never carried
these instructions, so their notice shouldn't change.

The blocked part should appear only when that setting is on, and neither loss should be mentioned if instructions are
turned off on that host.

#### What the user would still run into

- **The features are still missing in that session.** Claude honors only one `--settings`, so this delivery route can't
  serve both. Moving the settings into Claude's own files restores everything, and the notice already says so.

#### Doubts

Farhelm might be able to deliver the instructions by another Claude option. That could clash with the user's flags too,
and I haven't tested it.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I've asked Farhelm to have agents tell me when they're blocked. I start Claude with my own settings, read that Restart
won't work and leave it running. I'd still expect Claude to have been asked to tell me if it gets stuck. I might leave
it waiting for hours before discovering otherwise.

#### Decision

Add a short sentence explaining that Farhelm also skipped the introduction to `$farhelm` commands and, when enabled, the
request to report being blocked. Give Pi and OMP the same explanation when their setup failure has those consequences.

#### Why

The missing request changes how closely I need to watch the session. That's worth knowing even if I never use Restart.

Claude receives both instructions through its startup hook. Pi and OMP receive them alongside their reporting extension,
and the setup failures I checked omit both. Farhelm knows whether instructions were enabled and whether the launch
included the blocked-agent request.

The wording should be precise. Farhelm didn't ask the agent to report being blocked. The command itself still works, and
the agent might already know to use it. A blanket statement that blocked notifications are disabled would be misleading.

#### What the user would still run into

Even when Farhelm delivers the request, the agent may fail to follow it. Farhelm can't guarantee that another program
recognizes and reports every situation where it needs help.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I start a Claude session using a custom command with my own `--settings` flag (or reopen an older saved Claude session
that has one). Farhelm posts a notification saying it kept my settings and skipped conversation tracking, so Restart
can't resume this conversation. Thinking I don't need Restart for this task, I keep working—then wonder why Claude
doesn't recognize `$farhelm` instructions, or why Claude never notifies me when blocked even though I turned on "Ask
agents to notify when blocked" in Settings. Since Farhelm already told me what skipping hooks cost, leaving those two
out makes me think they still work.

#### Decision

Update the Claude settings-clash notification in a small follow-up so it also mentions that Farhelm's agent-command
instructions and blocked notifications are omitted without hooks, and audit the other hook-skipped notices (especially
Pi and OMP) so every notice accurately states what that agent loses.

#### Why

This is a tiny wording change that keeps Farhelm's notices truthful and prevents silent missing features, matching the
maintainer's rulings on honest messages and no silent failures. Checking the code confirms that Claude's `--settings`
`SessionStart` hook is the sole channel for both `INSTRUCTIONS_POINTER` and `extra_instructions` (the blocked-agent
prompt). The same is true when Pi or OMP hits `HookSkip::ReporterUnavailable`: `reporter_extension_args` returns early
before adding `--append-system-prompt`, so Pi and OMP lose those instructions too (and `HookSkip::Legacy` does for
instruction-supporting agents). By contrast, `HookSkip::PersistentSetup` covers Grok and Antigravity, where
`supports_instruction_injection` is false, so those notices should not claim lost instructions.

#### What the user would still run into

- If a launch already carries a captured conversation (for example, restarting a saved Claude session that still has
  `--settings`), the notification is suppressed because Restart still works, even though the new run omits start
  instructions (avoidable, rare and minor; small).
- If `--settings` is hidden inside a wrapper or shell variable so Claude silently drops Farhelm's hooks, Farhelm cannot
  know at launch time (necessary).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

The notification says Restart can't resume this conversation. I hover over the greyed Restart button, and it says
Restart becomes available a few seconds after Claude starts, and to send feedback if it doesn't. So I wait, then wonder
which one is right, and perhaps report a bug. If I cleared the notification days ago, the button is all I have, and it's
wrong.

#### Decision

The greyed Restart button gives the real reason: Farhelm isn't tracking this conversation because the command passes its
own `--settings`. It promises nothing and doesn't ask for feedback. Every other case where Farhelm knew at launch that
it wouldn't track the conversation gets the same treatment.

#### Why

The button is where I look when I want to restart, and Farhelm already knows the answer. The maintainer agreed that
untrue messages should be fixed.

The cause is that the reason is written into a notification and then forgotten. The session should carry it, so that
Restart, Restart with and the refusal that agents see can all use it.

Two corrections to the brief matter for the plan. The setup failures carried today are for Grok and Antigravity (TUI),
so Pi and OMP have this gap as well. The review queue also already holds the same problem for hosts where tracking is
turned off (`disabled-hooks-restart-promises-availability`). One plan should fix both and remove that entry.

#### What the user would still run into

- **A `--settings` hidden in a wrapper script still gets the usual promise.** Farhelm can't see it at launch. After a
  while, the missing-report notification mentions the flag as a possible cause.
- **Sessions already running when Farhelm is updated may keep the old words until restarted.** This is brief and
  harmless.

#### Doubts

It needs a new piece of saved session state, which costs more than a wording change.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I open a Claude session I started earlier and find Restart greyed out. Its explanation says it'll become available in a
few seconds. I wait, try again and eventually wonder whether something has broken. I may already have dismissed the
notification that explained what happened.

#### Decision

Explain a known tracking failure wherever Farhelm explains why Restart or Restart with is unavailable. Keep that
explanation when I reopen the app, and update it when a new launch changes the situation.

#### Why

The button is where I look when I need Restart. It shouldn't send me off to wait or report a bug when Farhelm already
knows why waiting won't help.

The supervisor already records whether it added tracking for each launch. It needs to preserve and communicate enough
information to distinguish a known skip from an ordinary wait or an unknown older launch. The existing persistent setup
information covers Grok and Antigravity's terminal agent. Pi and OMP use launch-time extensions and need this correction
too.

Keep a missing resume command distinct, and don't take away an existing usable conversation merely because tracking was
skipped.

#### What the user would still run into

For older launches where the reason wasn't recorded, Farhelm may only be able to say it hasn't received a conversation
it can resume. It can't reliably reconstruct the reason from today's settings.

#### Doubts

None. Carrying the reason across the app, helm and supervisor takes more work than changing a tooltip, but several
explanations need the same fact.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

I run a Claude session whose custom command includes `--settings`. The session notification tells me Restart cannot
resume this conversation—or maybe I dismissed or didn't notice the bell. Later, I look at the greyed-out Restart button
(or Restart with… in its menu) and read that for Claude sessions, Restart normally becomes available a few seconds after
starting. I wait, nothing changes, and Farhelm is actively contradicting its own notification and promising something
that will never happen.

#### Decision

Plan a small follow-up so Farhelm tracks when a session's launch-time hooks were skipped and shows that real reason on
the disabled Restart and Restart with… controls instead of promising Restart will become available in a few seconds,
covering all agents whose launch-time hooks can be skipped.

#### Why

A disabled control promising that waiting a few seconds will fix it when Farhelm already knows hooks were skipped
violates "messages tell the truth" and "information belongs with the part of Farhelm that is responsible for it." Note
one correction to the brief: `SessionInfo::persistent_hook_setup` currently covers Grok and Antigravity
(`offers_persistent_hooks`), not Pi and OMP—meaning Pi and OMP (`ReporterUnavailable`), legacy refused injections
(`Legacy`), and Claude (`UserSettingsFlag`) all share this exact same gap in both `session_list/restart.rs`
(`not_captured_clause`) and `launcher/entry.rs` (`not_captured_reason`). Carrying an optional per-generation launch-hook
skip reason on `SessionInfo` fixes all of them from one source of truth with clean backwards-compatible serialization.

#### What the user would still run into

- If a custom command hides `--settings` inside a wrapper script, shell variable, or after a bare `--`, Farhelm did not
  skip the hooks itself and cannot know at launch that Claude dropped them, so Restart still shows normal readiness
  timing until the silent-hook check fires (necessary).
- Against an older supervisor during an upgrade, the new field is absent and Restart falls back to normal timing
  (necessary).

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q7: A, first answer

#### As the user

I have a Claude session from before this change, with `--settings` in its permission flags. Restart has always worked.
After updating Farhelm, I restart it and it resumes normally. I then use `/clear` and work on something new for a day.
The next Restart looks available, so I press it, and I'm back in the old conversation. Nothing ever told me that Farhelm
had stopped following this session.

#### Decision

Tell these users too. When Farhelm stops tracking a session that already has a known conversation, it says that Restart
will return to that conversation and won't notice a later switch.

#### Why

The notice is deliberately withheld when a conversation is already known. That hides it from the people this change
affects most. In older sessions Farhelm's flag came last, so tracking worked and a conversation is normally on record.
They lose tracking on the next Restart, without a word.

The maintainer accepted that Restart can resume an earlier conversation here. The approved rule also said that Farhelm
"posts a session notification". The plan mentions the exception for known conversations only as an internal detail, so I
doubt it was weighed.

It's cheap. Farhelm already has this pair of messages for OMP, one for when a conversation is known and one for when it
isn't. It belongs in the same follow-up as Q5 and Q6.

The two documentation pages that need updating are already noted for the next docs refresh.

#### What the user would still run into

- **Restart can still return to the earlier conversation after a switch.** Farhelm can't learn of the switch without its
  hooks. The newer conversation isn't lost, since Claude keeps it and can reopen it.
- **A flag hidden in a wrapper can still override the user's settings.** The maintainer accepted this, and the command
  editors warn about it.

#### Doubts

Few people have such sessions, and the number shrinks over time. If the maintainer knowingly accepted the silence, A is
right.

Option: B Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I restart an older Claude session that has my own `--settings`, and it resumes normally. Later I use `/clear` and start
on something else. Restart still says "Resume conversation — restarting resumes this conversation". I press it and land
in the old one. I'd want to hear about this when tracking stops, and I'd want the button not to claim otherwise.

#### Decision

Do both. When Farhelm stops tracking a session whose conversation it already knows, a notification says that Restart
will return to that conversation and won't follow a later switch. The Restart button's hover help says the same. Restart
stays available, with no extra confirmation.

#### Why

They cover different moments. The notification arrives while I can still act, by moving my settings into Claude's own
files. The hover help is there days later, after I've cleared the notification. Someone who restarts from the keyboard
may never see hover help, so the button alone isn't enough.

Both are cheap. OMP already has such a notification, and the button can use the information Q6 adds.

C is right that the gap itself was accepted. Going back to the earlier conversation is fine if I'm told. The button's
present words are untrue after a switch.

#### What the user would still run into

- **Restart can still return to the earlier conversation.** Without its hooks, Farhelm can't learn of the switch. Claude
  keeps the newer conversation.
- **The notification comes back on each Restart while the flag stays.** This is avoidable but small, and the same
  happens in sessions without a known conversation.
- **A flag hidden in a wrapper isn't noticed.** The maintainer accepted this, and the editors warn about it.

#### Doubts

The recorded approval says Farhelm warns "under the usual notification rules", and those rules stay quiet when a
conversation is known. My notification would change that. If the maintainer wants to keep the rule, B's button wording
alone is still worth doing.

#### What changed

I added B's button wording, because I had missed that the available button makes a false promise. I also overstated my
case before. I suggested the silence was only an internal detail, but the approval refers to the rules that cause it.
That makes this the maintainer's call, so I'm now unsure.

Option: B Confidence: unsure Limits: small

### Q7: B, first answer

#### As the user

My custom Claude command starts normally, but its resume command supplies my own settings. I restart successfully, then
switch conversations inside Claude and spend the afternoon working on something else. Restart is still available and
says it resumes this conversation. I'd be surprised to press it and find myself back in the morning's conversation.

#### Decision

When Farhelm knows tracking was skipped but still has a saved conversation, keep Restart available and explain that it
resumes the last conversation Farhelm recorded. Warn that switching conversations inside Claude may leave Restart
pointing to the earlier one.

#### Why

This is the other side of Q6. A working Restart button can make a stronger misleading promise than a disabled one.

I checked that Resume retains the earlier conversation, a saved conversation suppresses the missing-tracking notice, and
the enabled button says it resumes this conversation. The maintainer accepted the possibility of resuming an earlier
conversation. I'd preserve that behavior and qualify the promise using the same launch information needed for Q6. No
extra confirmation or deeper command inspection is needed.

The existing docs refresh note should cover this distinction too.

#### What the user would still run into

Farhelm can't identify a later conversation Claude never reported. The warning lets me judge whether the saved one is
useful.

An indirect settings flag can still defeat tracking or override my settings, including deny rules. That's the explicitly
accepted limitation. Eliminating the risk across arbitrary wrappers would require changing how tracking is supplied or
letting users explicitly forgo its injection for those commands.

#### Doubts

The maintainer explicitly accepted stale tracking and suppression of the notice after a capture. I think truthful
wording on the enabled button is worth adding independently, but that distinction merits a decision.

Option: B Confidence: unsure Limits: avoidable

### Q7: B, final answer

#### As the user

I restart an older Claude session and it picks up where I left off. Later I use `/clear` and spend the afternoon working
on something new. Restart still says it resumes this conversation. I press it and find myself back in the morning's
conversation.

I'd want to know that tracking stopped when I restarted, and to see what Restart can actually recover when I next use
it.

#### Decision

Do both. Notify me when my settings prevent Farhelm from following conversation changes on a session with a saved
conversation. Keep Restart available, with wording that says it returns to the last recorded conversation and may miss
later switches.

#### Why

The notification lets me change my plans before relying on tracking. The button helps me make the right decision later,
even after dismissing the notice.

Farhelm already distinguishes these two situations in its OMP reporter warning. Claude can use the same distinction. The
enabled button can use the launch information proposed in Q6.

This requires revising the approved suppression of the Claude notice for an existing capture. Keep the accepted tracking
limitation and the user's settings intact.

#### What the user would still run into

Farhelm can't discover a later conversation Claude never reported. Restart can still return to the earlier one.

Indirect flags remain outside the agreed check. In particular, a wrapper's `--` can hide a subsequent flag and cost deny
rules. Recognizing some common wrappers would narrow that avoidable gap. Arbitrary wrappers remain opaque.

#### Doubts

The maintainer may have deliberately preferred silence even when tracking previously worked and now stops.

#### What changed

A's OMP precedent persuaded me to add the notification alongside my button wording. C correctly points out that
suppression was approved. But an existing conversation answers whether Restart can work today. It says nothing about
whether Farhelm will follow tomorrow's switch.

Option: B Confidence: unsure Limits: avoidable

### Q7: C, first answer

#### As the user

When I declare Claude on a custom command or template, the launcher and template editor warn me up front that Farhelm
uses `--settings` for Restart, that I should use Claude's settings files instead, and that hiding `--settings` in a
wrapper can override my settings. The YOLO tooltips no longer claim Farhelm never inspects the command. Existing saved
Claude sessions with `--settings` keep working and preserve my deny rules instead of silently dropping them, and if a
hidden flag causes hooks to stay silent, Claude's silent-hook warning now tells me to check for `--settings` too. Beyond
Q5 and Q6, nothing else in these changes trips me up.

#### Decision

Do nothing else for this change beyond Q5 and Q6.

#### Why

Checking both commits (`567e5940c`, `7a1e0010a`) confirms the implementation matches the maintainer-approved plan:
`with_farhelm_args_using` skips past `wrapper_prefix_words` on stored agent launches, stops at the first bare `--`,
respects `FARHELM_AGENT_HOOKS`, and uses exhaustive per-harness dispatch in `agent_kind/mod.rs` and `harness.rs`.
`{farhelm_args}` is required on declared-agent commands, so there is no false skip on a command lacking the placeholder.
The docs updates are already queued in `website/docs-notes.d/claude-settings-flag-refused.md` per repository workflow,
and the TODO and review-queue items are cleaned up.

#### What the user would still run into

- A custom command that hides `--settings` inside a wrapper script, shell variable, or after a bare `--` (like
  `env -- claude --settings ...`) is not detected at launch, so Claude can still drop either the user's deny rules or
  Farhelm's hooks depending on order. Arbitrary wrappers and variables are fundamentally uninspectable (necessary);
  special-casing common wrappers like `env --` is theoretically avoidable, already explicitly accepted by the
  maintainer, and warned about in the editor (small).
- Published docs still lack the exception until the next docs refresh picks up the queued note (avoidable, intentionally
  deferred by docs workflow; small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I have an older saved Claude session with `--settings` in its permission flags (where tracking worked before this
update, so Farhelm already has a recorded conversation), or a custom Claude command whose resume command passes
`--settings`. I restart the session, then run `/clear` inside Claude and spend the afternoon on a new task. Because
Farhelm skipped its hooks without posting any notification, and the enabled Restart button still says "restarting
resumes this conversation," I press Restart expecting my afternoon work and land back in the morning's conversation with
no warning.

#### Decision

Handle skipped hooks on sessions that already have a saved conversation in both places: post a session notification when
hooks are skipped so I know Farhelm stopped following conversation switches (and omitted agent instructions and blocked
notifications) while Restart can still resume the previously recorded conversation, and qualify the enabled Restart
button's wording so it says it resumes the last recorded conversation and may miss later switches.

#### Why

Members A and B convinced me this isn't a rare edge case: older saved Claude sessions with `--settings` previously ran
with Farhelm's `--settings` last, so they _normally_ already have a captured conversation. Because
`HookSkip::requires_no_identity` suppresses `UserSettingsFlag` whenever an identity exists (`R-QCJ51`), the exact
existing users this change targets lose switch tracking and start-time instructions in complete silence—and the enabled
Restart button (`session_list/restart.rs::offer_clause`) actively claims `"restarting resumes this conversation"`.

Supporting both A and B fits straight into Q5 and Q6 at tiny cost:

- In Q5's follow-up, give `UserSettingsFlag` a `captured: bool` two-branch notice matching OMP's
  `reporter_mismatch_text` (notifying on launch/restart rather than staying silent, updating `R-QCJ51` alongside
  `PersistentSetup`).
- In Q6's follow-up, reuse the same per-generation launch-hook skip state on `SessionInfo` to qualify enabled
  `RestartOffer::Resume` hover/menu wording so the button itself tells the truth hours later too.

#### What the user would still run into

- Restart still returns to the earlier conversation after a switch inside Claude (necessary: without hooks, Claude never
  reports the new conversation, and Claude still keeps it on disk).
- Indirect `--settings` flags inside wrappers, shell variables, or after a bare `--` can still defeat tracking or user
  settings (necessary for arbitrary wrappers/variables; common prefixes like `env --` were explicitly accepted by the
  maintainer and warned about in the editors, so small).
- Published docs wait for the next docs refresh via the queued note in `website/docs-notes.d/` (avoidable, intentionally
  deferred; small).

#### Doubts

The maintainer accepted stale-conversation Resume on the planning page, though the planning summary did not highlight
that older saved sessions with an existing capture would get no notification at all.

#### What changed

I changed from Option A to Option B, supporting both A's captured-conversation notification and B's qualified
enabled-Restart wording. In round 1 I underestimated how common an existing capture is: older saved Claude sessions with
`--settings` almost always have one, so silencing the notice blindsides the main affected users, and qualifying the
enabled Restart button reuses Q6's new session state with almost no extra complexity.

Option: B Confidence: confident Limits: small
