# Leftovers from letting people type while a new terminal tab opens

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of type-ahead-in-new-tab
- Commit: 6420e3380dc5e332cb38dd032173d9ab965b3683
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

You can now click **+** for a new terminal tab and type a command at once. Farhelm holds the keys and sends them when
the shell is ready.

1. **Replace.** If you replace the session's agent before the shell is ready, Farhelm discards what you typed. That fits
   today, because Replace closes the tabs. A planned later step makes Replace keep the session and its tabs. Should that
   step also keep the typing for a tab that is still opening?
2. **Anything else.** Does anything else about early typing need to happen? One case came up: a command copied together
   with the end of its line is discarded when pasted too early, and the message doesn't say why. Farhelm holds a command
   you type, Enter included, but not a paste that contains a line break, because a shell that is still starting would
   run each pasted line at once instead of letting you look first.

## As the user

1. You open a tab, type a command and press Enter, then replace the agent while the shell is still starting. If the tab
   survives, you expect your command to run there, as it does after a Restart.
2. You paste a command right after opening a tab. Your copy happened to include the end of the line. Farhelm says that
   your input was discarded and that you can try again in the new tab. You don't know why, but the command is still on
   your clipboard, and pasting again works.

## Decision

1. **Confident. Follow-up: note it in the Replace effort.** When Replace starts to keep the tabs, it should also keep
   what was typed for a tab that is still opening, as Restart does. Nothing changes until then.
   - _Limits:_ The typing is still discarded if Farhelm is asking you to confirm something, such as a Delete, when the
     shell gets ready. That is avoidable, by working out which tabs each question affects, and small, because the
     overlap is brief and Farhelm says what happened.
2. **Confident. Leave as landed, no follow-up.**
   - _Limits:_ A command pasted too early with the end of its line is discarded without a reason. That is avoidable, by
     giving the reason in the message, and small, because pasting again works. Dropping the line's end instead was
     turned down because it could join the command to what you type next. A warning in the opening tab was turned down
     because it would often vanish before anybody read it. If people report this, the message after the discard is the
     place to explain it. The limits the maintainer accepted at planning stay: opening another session discards what you
     typed, a slow shell can run the command much later while you look at another tab, and the delivery counts as you
     attending to the session, so it can clear the mark that says its agent is blocked.

## Why

1. The only reason to discard is that the shell goes away. The effort's own goal is that Replace works like Restart with
   another agent. The change should mostly remove a special case, and the effort's list of rules to change doesn't
   mention it yet.
2. The ordinary case works, and nothing is sent to the wrong place. Whether typing in a shell tab should clear a blocked
   mark at all is an open report of its own.

## Where the members differed

1. All three agreed from the start.
2. A and C first chose to leave it. B wanted the opening tab to warn about pasting lines too early. In the debate A
   proposed to accept a single line and drop its end. In the last round A withdrew that and B gave up the warning, after
   A and B each found that `cd project` followed by a typed `ls` would become `cd projectls`. All three ended on leaving
   it. The best argument against: the user can't see what went wrong, and on slow hosts this could happen often.

## Members' answers

### Q2: A, first answer

#### As the user

I click +, type `npm test` and press Enter, then replace the agent while the shell is still opening on a slow host. Once
Replace keeps my tabs, I'd expect that tab to carry on and run my command, as it does after Restart. Seeing the tab
survive but my command thrown away would make no sense to me.

#### Decision

Note in the Replace effort that, once Replace keeps the tabs, it should also keep what was typed for a tab that is still
opening. Nothing changes until then.

#### Why

The discard exists because today's Replace ends the shell. When that stops being true, the reason is gone. The effort's
own goal is that Replace works like Restart with a different agent, and Restart leaves this typing alone.

The note costs a line or two. The effort's list of rules to change doesn't mention this one. Milestone 6 is meant to
review everything that touched Replace since 31 December, so it might be noticed anyway, but that isn't certain. The
later change should mostly remove a special case.

C would preserve a behavior whose only justification has disappeared.

#### What the user would still run into

- Until milestone 6 lands, Replace still discards the typing. That is necessary, since the shell itself goes away.
- Afterwards, typing is still discarded if Replace's confirmation is on screen at the moment the shell becomes ready.
  Nothing fundamental requires that. Removing it would mean teaching each question which tabs it affects. The overlap is
  brief and Farhelm says what happened, so a typical user would rarely meet it or mind.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I open a shell, type a command to watch the build log, then replace the agent that was working on the build. If my shell
stays open, I expect the command to run there. Whether the shell finished opening just before or just after I replaced
the agent shouldn’t matter.

#### Decision

Add this to milestone 6. Once Replace keeps the shell tabs, it should also keep typing waiting for those tabs, under the
same conditions as Restart.

#### Why

The reason for discarding the typing disappears when Replace stops closing the shell. The command belongs to that shell,
independently of which agent is working beside it.

The opportunity is narrower than the question suggests. The app excludes competing session actions while the open
request is outstanding. The shell can still be connecting after that request succeeds, which is enough for the problem
to occur.

The change should cover ordinary Replace, Replace with and queued bulk replacements, including the cases where the
launcher begins saving a setting before sending the request. Recording that now is cheap and avoids leaving several ways
to get different results.

#### What the user would still run into

If the shell becomes ready while a Farhelm question is open, the typing is still discarded, even if I cancel. Removing
that exception would require distinguishing which questions can safely allow a command to start underneath them. The
overlap is brief and the discard is reported. Leaving the session or closing the app also still cancels waiting typing.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I click **+** to open a new shell tab, immediately type a command and press Enter while the shell is starting on a slow
host, and then replace the session's agent. Once Replace keeps the session and all of its open tabs—behaving like
Restart with a different agent—I expect my opening shell tab and the command I just typed into it to survive untouched,
not to be discarded with an error banner while the tab stays open.

#### Decision

Record in the in-place Replace effort that milestone 6 should stop discarding early typing for opening tabs that survive
Replace, matching Restart. Change nothing until milestone 6 lands.

#### Why

Today's Replace destroys the session and its tabs, so discarding waiting input is right for now. Once milestone 6 keeps
the session and its tabs open, discarding early typing on Replace would directly contradict the effort's goal ("like
restart, except the agent is replaced") and surprise users on a surviving tab.

In `crates/gui/farhelm-gui/src/operations.rs` and the launcher (`wake.rs`, `hook_question.rs`), stopping the discard in
milestone 6 actually deletes special-case code (`Work::Replace` in `ends_session` and the two `starting_session_end`
hooks for Replace with…) rather than adding any. Adding a short note to `efforts/replace-agent-in-place.md` now ensures
milestone 6 updates `R-8E0C9` and `R-7KJS4` when it switches callers over instead of carrying dead discard behavior
forward by accident.

#### What the user would still run into

If a Replace confirmation or YOLO prompt is still open on screen at the exact moment the shell becomes ready, Farhelm's
general open-question rule will still discard the waiting typing and show a notice, just as it already does for Restart.
Removing that would require tracking which sessions every prompt can affect, which adds fragile complexity; a typical
user will rarely hit that exact overlap.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I click +, type a command and press Enter, and it runs when the shell is ready. That's what I wanted. If I look at
another tab meanwhile, it still runs. If I jump to another session first, it's thrown away and a notice tells me. I'd
shrug and type it again, since the wait is usually short.

#### Decision

Nothing else. Let people use it, and act on what they report.

#### Why

The ordinary case works, and input never goes to the wrong place. When Farhelm itself drops typing, it says so. It stays
quiet when I close or dismiss the tab, quit, or the window is reset or taken over.

The maintainer chose the notable limits: discarding when I open another session, no time limit behind another tab, and
delivery counting as attention. The landing review also fixed three cases of returning to the wrong tab.

The report suggests mentioning in the session list guide that early typing clears a blocked mark. The guide already says
that typing into a session clears it, which is enough. The wider complaint about shell typing clearing that mark is
waiting for triage and should be settled there.

#### What the user would still run into

- Typing is discarded if I open another session, paste several lines, or have a Farhelm question open when the shell
  becomes ready.
- If the shell exits at once while I'm on another tab, my typing waits without a word.
- A very slow shell can run my command much later, and that can clear a blocked mark I haven't seen.

None is fundamental. Removing them would take saved drafts, a timer, or questions that know which tab they affect. The
maintainer has turned down drafts and a time limit. The window is short and what's lost is usually one command, so a
typical user would rarely be bothered.

#### Doubts

On slow remote hosts the wait is longer, and switching sessions during it may be more common than I assume.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I open a tab with the keyboard and paste a command straight away. My copy happened to include the end of the line, so
Farhelm says my input was discarded and that I can try again in the new tab. I'm puzzled for a moment, switch to that
tab and paste again. The command is still on my clipboard, so it works. I'd grumble, not complain.

#### Decision

Nothing else. Leave early typing as it landed, and act on what people report.

#### Why

The user loses a few seconds and is told about it. They only meet this if they paste before the shell is ready and the
copy includes a final line break.

Neither remedy is good enough to be worth doing now. Dropping the final line break can change what runs, as explained
below. A warning in the opening message would often vanish before it was read, and it would clutter every new tab with a
caveat about something people can't see in their own copy.

If people do report it, the discard message is the place to explain it, because it stays on screen until dismissed.

#### What the user would still run into

- A line copied with its line break, several lines, or a file pasted too early discards everything waiting, and the
  message doesn't say why. Nothing fundamental prevents naming the reason. It would mean carrying the cause into the
  message. A typical user may meet this now and then, but pasting again fixes it.
- Anything typed along with the paste has to be typed again. That is usually just Enter.
- The limits the maintainer accepted remain: switching sessions discards, waiting has no time limit, and late delivery
  can clear a blocked mark.

#### Doubts

On slow hosts the wait is longer, so this would happen more often there. The missing reason could then become a regular
annoyance.

#### What changed

I withdraw my own proposal, because I found a flaw in it. Suppose I paste `cd project` with its line break and then type
`ls` and Enter. With the break dropped, the shell would get `cd projectls`. I couldn't see that coming, because the tab
doesn't show what is waiting. Running a command nobody wrote is worse than discarding one. Avoiding that would take
extra rules about what may follow such a paste, and then the fix is no longer trivial.

C is right that the clipboard makes recovery easy and that B's warning comes at the wrong moment. I still disagree with
C that refusing a single line is necessary for safety, since a typed command with Enter is already accepted. It is just
the simpler rule.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I open a shell with the keyboard, paste a command I copied from a build log and press Enter. Sometimes the copied line
includes its final newline. Farhelm tells me my input was discarded, even though the terminal opens successfully. I can
paste again, but I have no idea why it failed the first time.

#### Decision

Keep the delivery and cancellation behavior. Make the opening message tell me that I can type immediately or paste a
short single line, and to wait for the shell before pasting multiple lines or files.

#### Why

Pasting immediately is ordinary keyboard use. A trailing newline is easy to copy without noticing. Refusing that paste
makes sense because the shell may execute lines before it has set up its usual paste handling. Discarding everything
also prevents Enter from running an incomplete command.

The current invitation to type and generic discard message leave that distinction unexplained. A short addition to the
existing fixed message would help without introducing another state, a draft or a retry mechanism.

Leave the blocked-mark question to the existing triage item. The maintainer explicitly accepted counting delivery as
attention.

#### What the user would still run into

A slow clipboard read or oversized input can still cost the whole command. Switching sessions, an open question at
delivery, or quitting can also discard it. Recovering the text would require the draft machinery the maintainer
declined. A confirmed opening can wait indefinitely behind another tab, and delivery can clear a newer blocked mark.
Those remain deliberate tradeoffs.

#### Doubts

The opening message may disappear too quickly to read on a fast host. Its value is greatest on hosts where people have
time to type or paste before the shell arrives.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I copy a command from a build log, open a terminal and paste immediately. Sometimes my selection includes the final
newline. Farhelm discards the command without explaining why. I can paste it again once the shell opens, but I’d never
guess what made the difference.

#### Decision

Leave the behavior and opening message alone. If users report confusion, explain the reason when the paste is discarded.

#### Why

Silently removing the newline introduces a different surprise. Suppose I paste `git status` with its final newline, then
type `git diff` and press Enter. Farhelm could send `git statusgit diff` as one command. With other commands, joining
text that was originally separated could have more serious consequences.

Preserving the newline could execute the command before the shell has enabled bracketed paste. Refusing the entire input
avoids both problems and leaves the copied command available to paste again.

#### What the user would still run into

An invisible trailing newline can still cause an unexplained discard, including any text typed alongside the paste.
Explaining the specific refusal would require carrying its reason into the discard message. The opening interval is
short, and the pasted portion remains on the clipboard, so I’d wait for evidence that this causes recurring trouble.

The accepted limits on switching sessions, delayed delivery and clearing blocked marks remain.

#### Doubts

A specific discard explanation might be worth adding immediately if it proves particularly simple.

#### What changed

A and C persuaded me that my advance warning would often disappear before the person who needs it could read it. A’s
alternative would help someone pasting one complete command, but removing a separator can change the meaning of
subsequent typing. I prefer a visible refusal to that risk.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I click **+** to open a new terminal tab and immediately type `pwd` and Enter. Farhelm holds what I typed and runs it
once the shell is ready, even if I switch to another tab in the same session. If something can't wait—like a multiline
paste—or if I leave for another session, close the tab, or end the session, Farhelm discards the whole command and tells
me when appropriate.

#### Decision

Do nothing else for early typing in a new tab beyond the milestone 6 note in Q2.

#### Why

The feature landed cleanly (`b8e478bd0`, `00a20d949`) with thorough unit, smoke, golden, and real-Bash verification, and
the landing monitor already caught and fixed three tab-return bugs before merge. The only other follow-up mentioned in
the report is updating the session-list guide to say that delivered early typing clears a blocked mark. Code plans don't
edit docs pages anyway, and an open feedback item (`shell-tab-typing-clears-blocked-mark.md`) is already awaiting triage
on whether shell-tab typing should clear an agent's blocked mark at all; documentation should wait for that decision and
the next docs refresh. The single spec-linter warning for a date in `R-8E0C9` has no user impact, and native macOS input
should not trigger a manual test pass.

#### What the user would still run into

- Typed characters don't echo until the shell opens (necessary for shell keys like Tab/Ctrl+R; avoidable for plain text
  only with a draft UI the maintainer rejected on 2026-12-26).
- Once the host confirms the open, typing has no timeout and can wait silently behind another tab if the shell exits
  before listing, or run late on a very slow host (avoidable with a timer; explicitly accepted by the maintainer on
  2027-01-02).
- Delivered typing can clear a blocked mark or suppress alerts (avoidable; already queued for general triage across all
  shell tabs).
- Multiline pastes, files, >1,000-byte input, unfinished pastes, or any open Farhelm question at delivery discard all
  waiting input with a notice (necessary for line breaks/line buffers and preventing partial commands; avoidable for
  unrelated questions, small).
- Agent-requested Stop/Delete/Replace don't discard waiting input (avoidable via new host notifications, small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I click **+** to open a new terminal tab and immediately type a command and press Enter, or paste a short single line.
If my paste includes a line break—including a copied line with a trailing newline—Farhelm safely discards the waiting
input so nothing runs blindly, tells me it was discarded, and lets me paste again into the opened shell tab, since the
command is still on my clipboard.

#### Decision

Do nothing else for early typing in a new tab beyond the milestone 6 note in Q2. Keep both the current paste rule and
the current opening message, and wait to see whether real users report trouble.

#### Why

Both alternatives carry real downsides for a feature that just landed with no user complaints yet:

- **Stripping a trailing line break (Member A)** breaks Farhelm's "all-or-nothing, never silently alter input" rule
  (`R-8E0C9`). Silently dropping `\n` from `"cmd1\n"` means pasting `"cmd1\n"` followed by `"cmd2\n"` (or typing
  `"cmd2"` and Enter) quietly glues them into `cmd1cmd2`—something neither a bracketed-paste nor a non-bracketed shell
  would ever do. Pasting `"ls\n"` expecting it to run quietly leaves it un-run, and preventing those cases would require
  new queue states.
- **Warning in advance (Member B)** clutters every normal tab open with a hyper-specific caveat (`"even at the end"`),
  vanishes before reflexive keyboard pasters read it, and is already gone once the discard message appears.

Because the pasted text remains on the clipboard and the shell tab opens right beside the discard message, nothing is
lost. Leaving it alone keeps the message plain and the safety contract intact.

#### What the user would still run into

- Pasting a copied line that includes an invisible trailing newline—or multiple lines or a file—discards waiting input
  with a generic message that doesn't say why. Removing that surprise is avoidable (by showing the discard reason after
  a discard, or stripping trailing breaks), and small because the command stays on the clipboard and pasting into the
  opened tab works immediately.
- The other accepted or small limits remain: no echo before readiness, no timeout behind another tab, delivered typing
  clearing a blocked mark (already queued for general triage), open Farhelm questions discarding waiting input, and
  agent-requested Stop/Delete/Replace not discarding it.

#### Doubts

If real users frequently hit the trailing-newline discard and find the generic message puzzling, showing the reason on
the discard screen—rather than silently altering pasted text or cluttering the opening screen—would be worth revisiting.

#### What changed

Held Option A, `confident`, and `small`. Member A's proposal to strip a trailing line break is cleaner than Member B's
opening-screen warning, but didn't change my mind: silently editing pasted input breaks the feature's all-or-nothing
guarantee (and can silently merge consecutive pastes or typed follow-ups into one mangled command), while B's warning
adds noise to every tab open without fixing reflexive pastes. With zero lost clipboard text and no user reports yet,
leaving it alone is the right call.

Option: A Confidence: confident Limits: small
