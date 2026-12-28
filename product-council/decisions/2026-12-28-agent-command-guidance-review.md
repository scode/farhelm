# Can an agent use a folder instead of a template checkout?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of agent-command-guidance
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Should an explicit folder override a template’s request for a managed checkout? What other command guidance needs
correction?

## As the user

I ask an agent to start a helper in an existing folder. Its instructions say the template won’t work, but the command
itself suggests supplying a folder.

## Decision

**Folder choice (confident)** Keep the existing folder supplied explicitly or by a later template. Correct the manual
and rule and test the override. Still reject templates setting a host, sandbox or container. Spawn cannot create a
checkout. The approval shows the final folder without a separate override warning.

**Conversation hooks (confident)** Correct the guides for Grok and terminal Antigravity. Turning setup off stops
installation and updates. Existing hooks can keep reporting and enabling Restart until removed on each host. Manual
removal is an avoidable but occasional cost.

## Why

Callers should be able to follow the remedy they are given. Automatic hook removal would need to account for offline
hosts and files other installations use.

## Where the members differed

C initially accepted the short manual but joined A and B on fixing the contradiction. B found that the updated switch
label didn’t explain continued reporting, persuading both others.

## Members' answers

### Q1: A, first answer

#### As the user

I have a template that normally makes a fresh checkout of a repository. I tell my agent to use it but work in
`~/src/api`. The agent runs `farhelm spawn` with the template and that folder. I'd expect the session to start in
`~/src/api`, because that's the folder I named. A refusal would be annoying. If no folder was named, I'd want a refusal
and not a guess.

#### Decision

Yes, the explicit folder should win, as it does today. Correct the agent manual, which wrongly says spawn always refuses
these templates. It should say that spawn can't make a managed checkout, so a template that asks for one needs a folder.

#### Why

- **The behavior looks deliberate.** Spawn's own refusal says to "pass --cwd with an existing folder". That advice
  arrived with the checkout feature. Refusing the combination would make it false.
- **It follows the general rule.** Templates apply first, then flags change the result. `farhelm agent create` does the
  same, and a test covers it there.
- **It differs from the sandbox decision.** There, naming a host silently removed isolation, and Farhelm's retry advice
  encouraged it. Here the caller names the exact folder.
- **The cost is small.** It takes one manual sentence, matching wording in two spec rules and one spawn test. No
  behavior changes. Templates that set a host, sandbox or container are still refused.

#### What the user would still run into

The approval card doesn't mention that a checkout was replaced, and hosts that allow agents to act without asking show
no card. Nothing fundamental requires this. A note on the card would help only when one appears. A typical user wouldn't
be bothered, because the session runs in the folder that was named.

#### Doubts

An agent could follow the refusal's advice and choose a folder when I wanted a fresh checkout. The refusal offers the
checkout command first, which makes this less likely.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I have a template that normally makes a fresh checkout. Today I want the same agent and settings in a folder I already
have. My agent reads Farhelm's manual, sees that `farhelm spawn` refuses such templates, and tells me it can't be done
or rebuilds the settings by hand. It would have worked if the agent had simply named the folder.

#### Decision

Yes to both. Keep the explicit folder winning, and correct the manual to say so. Add tests for it.

#### Why

- **The manual and the refusal contradict each other.** The manual says these templates are refused. The refusal says to
  pass an existing folder. An agent that trusts the manual never tries, so it never sees that advice.
- **Agents take the manual literally.** It is their instructions for the command, so a flat "refuses" rules out
  something that works.
- **The written rule is also wrong.** It should say that spawn refuses when the result is still a managed checkout after
  all templates and flags apply.
- **The gap in tests is real.** Tests cover spawn refusing a checkout, and an explicit folder winning for
  `farhelm agent create`. I found none for spawn with an explicit folder.
- **The tests can be small.** Cover an explicit folder, a later template that supplies a folder, and a template that
  also sets a host, which must still be refused. Launch behavior doesn't change.

#### What the user would still run into

- **Spawn can't make a fresh checkout.** That's a choice, and `farhelm agent create` does it. The refusal names that
  command, so few people would be bothered.
- **The approval card doesn't say that a checkout was replaced.** Nothing fundamental requires that, but the session
  runs in the folder that was named.

#### Doubts

None.

#### What changed

My decision is the same. B showed that a later template can supply the folder too, so I widened the wording and tests. C
argues that general prose needn't list every exception. I disagree here, because this sentence denies something that
works.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I have a template that normally starts an agent in a fresh checkout. Today I want the same agent and settings to review
changes I already have in another folder. I give `farhelm spawn` that folder explicitly. I expect it to use my existing
files without cloning anything. Reading the manual, I would conclude I need to duplicate the template first.

#### Decision

Let `--cwd` win. Explain that spawn requires an existing folder after applying templates and flags, and still refuses
any template that sets a host, sandbox or container.

#### Why

The explicit folder expresses exactly where I want the work done. Requiring a separate template buys no additional
isolation because spawn already accepts that folder directly.

The general rule says templates apply in order and explicit flags win. The more specific checkout rule and manual say
spawn refuses checkout templates outright. The implementation follows the general rule, and the checkout refusal itself
recommends passing `--cwd`.

Correct the manual and checkout rule now. Cover an explicit folder, a later template supplying a folder, a checkout that
survives all edits, and a template that also sets a host. This is a small wording and regression-test change. No launch
behavior needs changing.

#### What the user would still run into

Spawn still cannot create a fresh checkout or change hosts. Those are deliberate boundaries of the command.
`farhelm agent create` handles both. Supporting them in spawn would duplicate that command without making this workflow
easier.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I have a template that normally starts an agent in a fresh checkout. Today I want the same agent and settings to review
changes in an existing folder. I give `farhelm spawn` that folder explicitly. I expect it to use my existing files.
Reading the manual, I would conclude that I need to duplicate the template first.

#### Decision

Let `--cwd` win. Correct the manual to explain that spawn requires an existing folder after applying templates and
flags. Keep refusing templates that set a host, sandbox or container.

#### Why

The explicit folder expresses where I want the work done. Spawn already accepts that folder directly.

The general rule says templates apply in order and explicit flags win. The checkout refusal itself recommends passing
`--cwd`. The manual contradicts that advice, and the checkout rule makes the same mistake.

Correct both and add a spawn regression test covering the override. Keep coverage for a checkout that survives all edits
and a template that also sets a host. This is a small correction with no runtime behavior change.

#### What the user would still run into

The approval card shows the chosen folder without calling out the overridden checkout. Adding that context would be
possible, but the caller explicitly specified the folder and the card shows the resulting destination. I wouldn't expect
an additional warning.

#### Doubts

None.

#### What changed

I retain B. C argues that general guidance can omit exceptions. Here the manual rules out precisely the remedy the
command recommends. Someone following the manual might never try the working command. That makes the correction
worthwhile.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I have a saved template with my usual agent, model, and a managed checkout, and no host pinned to it. Inside a session,
I ask my agent to spawn a helper using that template in an existing folder—or the agent tries without a folder, gets
told spawn can’t create a managed checkout and to pass an existing folder instead, and retries with that folder. Because
I explicitly named the folder and the approval card shows it, I expect that folder to win, just as it does with ordinary
create commands and in the desktop launcher.

#### Decision

Keep the current behavior: an explicit folder should continue to override a managed checkout on a hostless template.
Leave the precedence and wording as they stand without extra work.

#### Why

Unlike passing a host name against a sandbox template (`2026-12-26-host-overrides-recipe.md`), passing an explicit
folder against a managed checkout does not strip a security boundary. It replaces one destination with another that the
caller explicitly named, matching `farhelm agent create` (`R-HVVWM`, `R-RWJSJ`, tested in `agent_launch.rs`) and the
desktop launcher.

Callers also do not stumble into this by accident: `farhelm spawn` does not ask for `--cwd` unless `--inherit-agent` is
used, and `farhelm agent templates` openly lists each template’s managed checkout. Worse, `agent_launch.rs`’s own
refusal when no folder is given explicitly advises callers to `"pass --cwd with an existing folder"`. Blocking that
override would break both that advice and existing commands for no real benefit.

#### What the user would still run into

The agent manual (`agent_instructions.rs`) and contract (`R-MA7AJ`) state plainly that spawn refuses managed-checkout
templates without noting that an explicit folder overrides the checkout. Nothing fundamental requires this—a
one-sentence wording tweak and a spawn override test would remove it—but it is small because the runtime refusal already
tells callers they can pass a folder, and general product prose need not list every exception.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I have a saved template with my usual agent, model, and a managed checkout, and no host pinned to it. Inside a session,
I ask my agent to spawn a helper using that template in an existing folder—or the agent tries without a folder, gets
told spawn can’t create a managed checkout and to pass an existing folder instead, and retries with that folder. I
expect the folder I named to win, and I don’t want the agent manual telling my agent that spawn always refuses the
template when it actually works.

#### Decision

Keep the current behavior where an explicit folder overrides a managed checkout on a hostless template, and fix the
contradiction now: update the agent manual and checkout rule to say spawn cannot create a managed checkout—so a template
asking for one needs an explicit folder (or later folder template)—while still refusing any template that sets a host,
sandbox, or container. Add spawn tests pinning that behavior.

#### Why

Unlike `--host` overriding a sandbox template (`2026-12-26-host-overrides-recipe.md`), an explicit `--cwd` does not
weaken isolation; it explicitly names a folder destination, matching `farhelm agent create` (`R-HVVWM`, `R-RWJSJ`) and
the desktop launcher. `agent_launch.rs`’s own refusal already advises `"pass --cwd with an existing folder"`, so
refusing the override would break both that advice and existing commands.

However, `agent_instructions.rs` is operational guidance read literally by agents, and its unqualified claim that spawn
refuses checkout templates directly contradicts the runtime error. Moreover, `agent_launch.rs` currently tests `--cwd`
overriding a checkout template only with `spawn = false`. Updating one manual sentence, aligning `R-MA7AJ` in
`CONTRACT/agent-cli-launch.md`, and adding focused `spawn = true` cases (explicit `--cwd`, later folder template,
unoverridden checkout refusal, and host+checkout refusal) is tiny (~15–20 lines) with no runtime behavior change.

#### What the user would still run into

The approval card does not mention that a template’s managed checkout was replaced by the explicit folder, and hosts
allowing agents to act without asking show no card. Nothing fundamental requires omitting that note, but it is small
because the session runs in the folder explicitly requested.

#### Doubts

None.

#### What changed

I moved from A to B. Members A and B convinced me that leaving a flat contradiction between the agent-facing manual and
the runtime error—with no `spawn = true` test pinning the decided precedence—is worse than spending a tiny
wording-and-test fix.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

An agent command fails, and the message now tells me or the agent what to do next. The checkout settings have the same
names everywhere. When I see the hint about setting up Restart, I learn that it takes effect the next time the agent
starts. I'd want nothing more from this change.

#### Decision

Nothing else needs doing beyond the manual correction in Q1.

#### Why

- **The one suggested follow-up is already done.** The report wanted the Grok and Antigravity guides to use the longer
  switch name. Both do on the current version.
- **The hint can be turned off for good.** The × hides it only until Farhelm reopens or reconnects, and its help now
  says so. "Don't show again" sits beside it.
- **Grok's Restart limit is explained.** Farhelm waits until it has verified the saved conversation. Offering Restart
  sooner could promise something that fails.
- **The test failures were resolved.** The report puts them down to outdated expectations and build problems, and later
  runs passed. I read those results but didn't rerun anything.

#### What the user would still run into

- **The × is temporary.** The hint returns after a reconnect. Nothing fundamental requires that, but the permanent
  choice is right there, so few people would be bothered.
- **A session started before setup was turned on may not offer Restart.** Farhelm can't resume a conversation it was
  never told about. That is fundamental, and the hint now explains when setup takes effect.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I turned on tracking for Grok, later changed my mind and turned it off. The guide says that without setup, Restart is
unavailable. My next Grok session offers Restart anyway. I'd wonder whether the switch worked and whether Farhelm is
still being told about my conversations. It is, because the installed file still runs.

#### Decision

Yes, make a small correction to the guides. Say that turning setup off stops Farhelm installing or updating the hooks,
but hooks already on a host keep reporting conversations until I delete them. Restart may therefore still be available.

#### Why

- **The guides give two incompatible answers.** The Grok guide says the file stays, then says Restart is unavailable
  without setup. The general hooks page says files on disk still run, then says Farhelm won't capture conversations.
- **Farhelm's own rules settle it.** They say that Grok and Antigravity can still report through hooks already on disk.
- **People need an accurate account of what "off" does.** This matters most to someone turning tracking off on purpose.
- **It costs a few sentences.** Correct the Grok, terminal Antigravity and general hooks pages. The removal instructions
  are already there. This should be a docs task of its own, since ordinary code changes don't edit those pages.
- **The switch label needs nothing more.** #7050 already updated it.

#### What the user would still run into

To stop the reports completely, I have to delete a file or folder on each host. Nothing fundamental requires that.
Automatic removal would need to handle disconnected hosts and other Farhelm installations sharing the files. Few people
turn this off after using it, and Settings shows what to delete.

#### Doubts

I confirmed this from the rules and code comments, not by running Grok with the switch off.

#### What changed

I moved from A to B. I had checked only the label and missed the contradiction B found. I read the pages and the rule,
and B is right.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I enabled tracking for Grok, then turned it off because I no longer wanted Farhelm tracking conversations on that host.
I read that Restart will be unavailable. When I start another session and Restart becomes available anyway, I wonder
whether my preference was saved and what Farhelm is still receiving.

#### Decision

Correct the guides to explain that turning off setup stops future installation and updates. Previously installed Grok
and terminal Antigravity hooks can still report conversations until removed.

#### Why

The suggested switch-label refresh has already landed in both agent guides. There is a more consequential inconsistency
nearby.

The Grok guide says launching without setup makes Restart unavailable. The general hook guide says disabling hooks stops
conversation capture, even immediately after acknowledging that installed files still run. The supervisor and Restart
contract explicitly allow those files to continue reporting.

People deciding whether to turn tracking off deserve an accurate account of what that does. A few sentences in the
existing guides, pointing to their existing removal instructions, would settle it. Keep the current installation
behavior, retry advice and Restart verification checks.

#### What the user would still run into

Someone who previously installed hooks must remove the files on each affected host to stop those callbacks. Automatic
removal would require a separate, explicit removal operation that accounts for disconnected hosts and distinguishes
Farhelm's files from manually maintained hooks. The existing removal instructions are adequate for this occasional
administrative task.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I enabled tracking for Grok and later turned setup off. The guide tells me the hook file remains, but also says Restart
is unavailable without setup. When Restart becomes available in my next session, I wonder whether Farhelm is still
receiving conversation information and how to stop it.

#### Decision

Correct the guides to explain that turning off setup stops future installation and updates. Previously installed Grok
and terminal Antigravity hooks can still report conversations until removed.

#### Why

Knowing that a file remains does not tell me whether it continues reporting conversations. The distinction matters when
deciding whether turning off the switch achieves what I want.

The switch-label refresh already landed in #7050. The remaining problem is the Grok guide's unconditional Restart claim
and the general hook guide's statement that disabling hooks stops conversation capture. The supervisor explicitly
permits previously installed callbacks to continue reporting.

A few sentences in the existing guides, pointing to their removal instructions, would resolve the discrepancy. Keep the
current installation and verification behavior.

#### What the user would still run into

Someone who previously installed hooks must remove the files on each affected host to stop those callbacks. Automatic
removal would require a separate operation accounting for disconnected hosts and distinguishing Farhelm's files from
manually maintained hooks. The existing removal instructions are adequate for this occasional administrative task.

#### Doubts

None.

#### What changed

I retain B. A and C correctly identify the completed label refresh. Neither addresses the distinction between leaving
files behind and continuing to receive reports. The latter is the reason to correct the guidance.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

Command help, refusal messages, checkout configuration output, conversation-tracking hints, and Grok Restart
explanations now match the names I see in Settings and tell me what to do next instead of showing internal details. The
only other thing I would expect to match is the documentation guides that mention the renamed Settings switch.

#### Decision

Nothing else needs to be done after this change; leave it as it stands.

#### Why

The one follow-up noted in the report—updating the Grok and Antigravity documentation guides to match the longer
Settings label **"Set up conversation hooks on all hosts at launch"**—already landed on `main` in `#7050`
(`website/src/content/docs/docs/agents/grok.md` and `antigravity.md`), and no references to the shorter label remain.

All landing adjustments (moving the Grok Restart remedy after Codex’s refactor, correcting the relay comments, and
refreshing Settings reference screenshots) were completed and verified at landing. The six unchanged Markdown files
flagged by repository-wide formatting during landing are unrelated to this change.

#### What the user would still run into

The checkout configuration CLI still names its subcommands `set-root` and `clear-root` while its help text and Settings
call the setting the checkout folder. Nothing fundamental requires those subcommand names, though renaming them would
break existing scripts unless aliases were kept; it is small because the help text clearly explains each subcommand.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

Command help, refusals, checkout names, tracking hints, and Grok Restart messages now match Settings and explain what to
do next. However, if I turn off conversation-hook setup for Grok or Antigravity—or disable hooks on a host—after having
installed them earlier, I expect the documentation to tell me honestly whether previously installed hook files still
report conversations and keep Restart working until I delete them.

#### Decision

Correct the Grok, Antigravity, and hook-injection guides now to state clearly that turning off hook setup (or disabling
hooks on a host) stops Farhelm from installing or updating hook files, while previously installed hook files on disk
still report conversations and enable Restart until those files are deleted. Leave everything else from this change as
it stands.

#### Why

The switch-label refresh suggested in the report already landed in `#7050`, and all landing adjustments were completed.

Inspecting the guides after Member B’s flag confirms a real factual contradiction:
`website/src/content/docs/docs/how-it-works/agent-hook-injection.md` says files already on disk still run until removed,
then immediately claims `"Farhelm will not capture conversations for those agents, so Restart will be unavailable."`
Similarly, `grok.md` says turning off setup leaves the file in place and immediately below says launching without setup
makes Restart unavailable, and `antigravity.md` has the same gap. In reality, `report_conversation` in
`crates/farhelm-supervisor/src/service/core.rs` still accepts reports from previously installed hooks (matching
`agent_instructions.rs`: `"Previously installed or manual hooks can still report"`). Fixing a few sentences across those
three docs pages is tiny, requires no code changes, and prevents misleading users who turn tracking off.

#### What the user would still run into

- Turning off hook setup does not delete already-installed hook files from hosts; users must delete the named path
  manually. Automated cleanup across possibly offline hosts would add real complexity and risk touching manual hooks, so
  keeping manual removal instructions is small.
- Checkout CLI subcommands remain named `set-root` and `clear-root` alongside "checkout folder" help text (small
  compatibility tradeoff).

#### Doubts

None.

#### What changed

I moved from A to B after verifying Member B’s finding in `grok.md`, `antigravity.md`, `agent-hook-injection.md`, and
the supervisor’s `report_conversation` path. The hook-injection guide directly contradicts itself and actual behavior,
and a few sentences of doc cleanup fix it cleanly.

Option: B Confidence: confident Limits: small

## Maintainer review

No reason given.
