# What happens to typing when its destination closes or cannot take it?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `sign-in-question-vanishes-unannounced.md`, `refused-sequence-typing-reaches-agent.md`,
  `stray-key-hands-sequence-to-agent.md`, `typing-after-new-terminal-goes-to-agent.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-26

## The question

What happens to typing when its destination closes or cannot take it? Dec 24’s stray-input ruling covered held keys. The
accepted instant return to a terminal after shell exit is separate.

## As the user

A password prompt can expire mid-word. Shortcuts that fail to take the keyboard can send commands or approvals to the
previous session.

## Decision

Keep expired sign-in visible until dismissed, and keep typing inside refused or active template sequences. Focus an
opening tab immediately and hold early input as an editable draft until a fresh Enter after readiness. Keep it on
failure and never execute it after switching away.

## Why

This keeps commands intact without sending anything to the previous target. Early Enter can cost an extra press.

## Where the members differed

The members began divided between refusal, automatic delivery and staging. Two settled on staging for review. One wanted
automatic delivery while the user stayed on the tab. The maintainer's options were expanded after debate to include
Stage early input.

## Members' answers

### A, first answer

#### As the user

I press the shortcut for a new terminal and type `yarn dev`, as in every terminal app. It goes to my agent. Or I'm
typing a password when the box vanishes, and the rest lands in a terminal. Or I start a template with the keypad and "3,
Enter" answers the agent's question. In each case I knew where I was typing, and Farhelm changed it.

#### Decision

Do everything in A, with one change: **keep what I type while a new terminal opens and give it to that shell**, instead
of refusing it.

- The new tab appears at once with the keyboard. If it fails, it stays and says so, and discards what I typed.
- A sign-in box stays until I dismiss it, however the question ended. It shows the time left, then says it's over and
  offers Sign in again.
- A refused template sequence says why and takes my typing until Enter or Escape.
- Keypad digits and Shift+Backspace work in a sequence. Other plain keys do nothing.

#### Why

The place where I'm typing shouldn't disappear under me. B leaves the same accident in sequences.

Refusing early typing is worse than it sounds. A shell takes at least a moment to open, so I'd often lose the first
letters, and the tail of a command could still run. Holding the keys costs more, because Farhelm deliberately drops
input to a terminal that isn't ready. It should apply only to a newly opened tab, never to a reconnect.

#### What the user would still run into

- A sign-in still expires, and I must retype. Some limit is necessary, because the host can also give up.
- A shortcut such as Ctrl+C still ends a sequence and reaches the agent. Blocking it would avoid that. It's small,
  because it's a deliberate key.

#### Doubts

I didn't establish how much work holding the keys is. If it's large, refuse the whole line through Enter, never just
part of it.

Option: other Confidence: unsure Limits: small

### A, final answer

#### As the user

I open a terminal, type `yarn dev`, press Enter and watch the tab. I expect it to run, as in any terminal. If I go
elsewhere before the shell opens, I don't want it starting behind my back. If opening fails, I want my text and nothing
run.

#### Decision

The new tab opens at once, takes the keyboard and shows what I type. What happens next depends on whether I stay:

- **I stay on the tab:** when the shell is ready, it gets everything in order, including an Enter I already pressed. If
  I hadn't pressed Enter, the text is at the prompt and I carry on.
- **I switch to another tab or session first:** the switch wins and nothing is delivered. My text waits in that tab.
  When I return, a fresh Enter sends it and Escape discards it.
- **Opening fails, or the result is unknown:** nothing is delivered. The text stays, with Retry and copy. After a retry
  it also waits for a fresh Enter.

This applies only to newly opened terminals, never to reconnects. Sign-in and template sequences stay as in my last
answer.

#### Why

If I'm still watching the tab where I typed a command and pressed Enter, my intent is clear. Asking again is friction,
worst on slow hosts. Once I've left or opening has failed, it's no longer clear, so Farhelm waits.

This also avoids a separate editing line. Backspace works while waiting, and then the shell's own editing takes over.

#### What the user would still run into

- On a slow host, a command can run several seconds after I typed it. Always requiring a fresh Enter would avoid that.
  It's small, because I'm watching it wait.
- Tab completion and history don't work until the shell exists. This is necessary.
- A sign-in still expires. Some limit is necessary, because the host can give up too.
- Ctrl+C still ends a sequence and reaches the agent. Blocking it would avoid that. It's small, because it's a
  deliberate key.

#### Doubts

Always requiring a fresh Enter is simpler to explain and also reasonable. The cost of either was not measured.

#### What changed

B's point about commands running after I've moved on changed my mind, so switching away now cancels automatic delivery.
I was also wrong that staging always costs a second Enter. It does so only when I press Enter before the shell is ready.
I still wouldn't ask for it while I'm watching.

Option: other Confidence: unsure Limits: small

### B, first answer

#### As the user

I fetch a sign-in code from my phone and start entering it just as the question expires. I want the remaining digits to
go nowhere.

I also open a terminal and immediately type a command, or type a template shortcut and name without looking up. I expect
the destination I asked for to own those keys. Discovering that the agent received them instead would make me distrust
those shortcuts.

#### Decision

Keep expired sign-in questions open with the time limit, an explanation and an explicit retry or dismissal. Keep refused
template sequences visibly in charge of typing through Enter or Escape, and handle keypad digits and editing keys there.

Show and focus an opening terminal immediately. Keep early command text visible and editable there, requiring a fresh
Enter once ready to send it.

#### Why

The new shell ordinarily has a quarter-second startup check even before accounting for communication delays. Typing
ahead is predictable. Simply rejecting early keys risks running the tail of a command when the shell becomes ready
halfway through it.

An editable pending line costs more than refusing input. It protects both the user's work and the meaning of the
command. Keep it available if opening fails, without automatically sending anything. Deliberately switching elsewhere
should still win.

#### What the user would still run into

An expired sign-in needs a new answer because the original question is gone. A busy launcher requires another attempt. A
command entered before readiness can require another Enter. Automatically replaying it would remove that step but could
execute something the user thought had failed.

#### Doubts

The pending line adds editing behavior to a terminal. A visible refusal that safely rejects the entire interrupted
command might be a better tradeoff, though it costs the user their typing.

Option: other\
Confidence: unsure\
Limits: small

### B, final answer

#### As the user

I open a terminal, type `yarn dev` and press Enter. If the host takes several seconds, I might switch away and start the
same task elsewhere. I don't want both commands running. If opening fails, I want my command back.

#### Decision

Show and focus the opening tab immediately. Keep early typing in a visible, editable draft.

- If the shell becomes ready mid-command, keep the draft intact. Enter sends the complete command.
- An earlier Enter sends nothing. Explain that a fresh Enter is needed once ready.
- Switching tabs or sessions leaves the draft behind. Readiness never switches me back or runs anything.
- A failed or uncertain opening keeps the draft alongside the error, available to copy, retry or discard. Retry never
  sends it automatically.

Keep expired sign-in questions open until dismissal or retry, with the time remaining shown beforehand. Explain refused
template sequences and capture typing through Enter or Escape. Keep keypad digits and editing keys inside sequences.

#### Why

The shell startup check ordinarily takes at least a quarter second. Refusing individual keys can split a command.
Automatic delivery preserves it but can execute it after the user has moved on. A visible draft preserves both the
command and the opportunity to reconsider.

#### What the user would still run into

Finishing before readiness costs another Enter. Automatic delivery would remove that inconvenience. Shell completion and
history are unavailable before the shell exists. Expired sign-in answers require another attempt.

#### Doubts

The temporary editor adds complexity. Automatic delivery is defensible when the user remains in the opening tab.

#### What changed

A's visible pending text addresses uncertainty about what was typed. It doesn't resolve delayed execution after
switching away. C correctly points out that staging costs no extra keystroke when the shell becomes ready mid-command.

Option: other Confidence: unsure Limits: small

### C, first answer

#### As the user

I open a host sign-in prompt, grab my password manager, and start typing near the two-minute mark; the box vanishes with
no warning and drops the rest of my password and Enter straight into an agent terminal.

Similarly, I press the launch-sequence shortcut while a sandbox launch is running and type a template name and
Enter—nothing says the shortcut was refused, so my words and Enter go to the agent. Or while typing a sequence I hit a
keypad digit, arrow key, or Shift+Backspace, silently aborting capture and sending the rest of my typing (and Enter, or
Down then Enter on a permission prompt) to the agent. Or I press the new-terminal shortcut and immediately type a shell
command; it lands in the agent instead and cancels switching to the new tab. When I direct typing at a sign-in box,
launch sequence, or new shell, Farhelm should never silently hand those keystrokes to a live agent behind it.

#### Decision

Keep typing contained to its intended target in all four cases: show remaining time on sign-in prompts and keep an
expired box open and inert until dismissed or retried; show a refused launch-sequence pill that absorbs keys until
Enter, Escape, or a click; accept keypad digits and Shift+Backspace and keep editing/arrow keys inside sequences; and
show and focus opening terminal tabs immediately while visibly refusing premature typing until the shell is live.

#### Why

All four share one failure mode: an unavailable or disappearing target silently dumps user keystrokes into a live agent,
risking credential leaks or unintended permission approvals. Option B leaves two real keyboard traps in quick-launch
sequences—whose own bar advertises "number keys" and whose docs promise keys never reach the terminal—for modest savings
in `templates/armed.rs`.

Refusing premature typing in an opening tab matches `terminal/attached.rs`'s rule against blind replay into unattached
terminals, while still letting explicit clicks or tab-switch shortcuts move on.

#### What the user would still run into

- Expired sign-in prompts still time out after two minutes and require clicking Sign in again (necessary host/auth
  timeout).
- A refused sequence pill absorbs typing until dismissed with Enter, Escape, or a click (necessary to catch
  muscle-memory bursts; small because the pill visibly says why).
- Fast type-ahead during a new terminal tab's 250 ms+ settle window must be retyped once the shell is live (avoidable by
  blind keystroke buffering, which risks un-echoed double-typing on slow or failing remote opens; small since the
  opening state is shown immediately).

#### Doubts

Actual password disclosure and accidental approvals from these races were inferred from source, not observed in live
use.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

I open a new terminal tab and immediately type `yarn dev` and Enter. Because Farhelm takes at least a quarter second
(and sometimes seconds on a remote host) to open the shell, my command today lands in my agent instead. If Farhelm
simply rejected early keys, it could drop `yarn ` and run `dev` once the shell opens. If it instead auto-ran a delayed
command seconds later—after I already switched tabs or opened a second terminal—it could run something I thought failed
or no longer wanted.

I also want expiring sign-in prompts and busy or mistyped template sequences to keep my typing safely out of the agent.

#### Decision

For sign-in prompts and template sequences, do Option A: show remaining sign-in time and hold expired prompts open and
inert until dismissed or retried; show a refused sequence pill absorbing keys until Enter, Escape, or a click; accept
keypad digits and Shift+Backspace and keep editing/arrow keys inside sequences.

For a newly opened terminal tab (never a reconnect), show and focus it immediately and **keep early typing as a visible,
editable draft for a fresh Enter** rather than replaying it automatically:

- **Mid-command readiness:** if the shell opens while text is staged, focus stays in the draft so I finish typing and my
  Enter sends the whole command once, then moves focus into the live shell.
- **Early Enter:** Enter pressed _before_ readiness never auto-runs; the draft stays visible and editable with a note,
  requiring one fresh Enter once the shell is live (Escape clears it).
- **Deliberate switch:** switching to another tab or session wins immediately; the opening tab steals no focus and never
  runs staged text in the background.
- **Failed or uncertain open:** the tab stays open showing the error with the draft intact to copy, retry, or discard,
  and never executes it even if a timed-out open later succeeds.

#### Why

Automatic replay (Member A) matches instant local terminals, but Farhelm targets remote SSH hosts and sandboxes where
opens can stall for seconds. Auto-executing an early Enter in a background tab the user already left—or running a
command twice after opening a second tab—breaks Farhelm's rule against delayed un-confirmed terminal execution
(`terminal/attached.rs`). Keeping a visible draft avoids both truncated tails and surprise delayed commands, while
costing zero extra Enters whenever the shell opens before Enter is pressed.

#### What the user would still run into

- A short command finished with Enter _before_ the shell is live requires one fresh Enter once ready (avoidable by
  automatic replay, at the cost of delayed or background execution; small).
- Shell-only keys like Tab completion or Ctrl+R require a live shell (necessary).
- Sign-in still expires after two minutes (necessary); refused sequence pills absorb keys until Enter/Escape/click and
  chords like Ctrl+C still end sequences (small).

#### Doubts

Adding an editable draft line to an opening terminal adds UI complexity; if most opens are fast enough that delayed
execution rarely surprises, a maintainer could prefer automatic replay (if cancelled on tab switch) or simpler
whole-line refusal through Enter.

#### What changed

Held `Option: other` (visible draft for fresh Enter), `Confidence: unsure`, and `Limits: small`, sharpening the contrast
with Member A's automatic replay on slow remote hosts and deliberate tab switches. Member A's updated proposal still
runs delayed commands in background tabs the user left and risks duplicate runs when a slow open looks stuck; I also
adopted A and B's explicit rule that uncertain/timed-out opens keep the draft intact and never auto-deliver.

Option: other Confidence: unsure Limits: small

## Maintainer review

> Adding a bunch of mechanics to keeping drafts around, etc., is just too much complexity for this rare edge case.

The maintainer chose to protect all four cases. Select an opening terminal immediately and explain when it is too early
to type. Leave out the editable draft and later submission of early input.
