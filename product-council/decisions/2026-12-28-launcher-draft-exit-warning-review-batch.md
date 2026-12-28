# Can you recover a first message after a refused launch or a change of setup?

- Outcome: confident
- Reserved: yes, launching or quitting can discard the only copy
- Asked by: landed-plan review of launcher-draft-exit-warning
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-28

## The question

Can you recover a first message after a refused launch or a change of setup?

## As the user

Clone fails after you switch away. You dismiss its notice and delete the original session. Quit warns about your draft
but tells you to repeat an action you can no longer reach. Separately, switching to Command can hide your message until
a successful launch discards it.

## Decision

**Change — recover waiting messages in New session (confident).** Today a missing original can strand a refused Clone or
Replace draft. Offer labeled Copy first message buttons in New session for all such waiting drafts with edited text,
distinguish uncertain delivery, and point there from Quit. Copy puts text on the clipboard without launching or clearing
warnings. It won’t restore settings and may have to wait for another launch.

**Change — confirm before launching without your message (confident).** Today a Command, unsupported agent or recent
setup can silently discard a hidden first message. For edited nonblank text, ask you to go back or explicitly discard
and launch. Keep the draft on refusal. A deliberate discard takes another press, avoiding a separate archive.

**Change — distinguish omitted text at Quit (confident).** Today Quit can describe a hidden first message as awaiting
delivery while a launch that excluded it is pending. Stop describing omitted text as sent or pending. This won’t recover
a message you explicitly discard.

## Why

A stable recovery location also works when filters hide the original. A warning beside Launch alone could be missed when
Enter launches a recent setup immediately.

## Where the members differed

A and C joined B on covering all waiting forms despite potential clutter. B also identified silent loss on successful
launch. A preferred a passive warning until considering recent setups. All agreed on confirmation.

## Members' answers

### Q1: A, first answer

#### As the user

Replace with… is refused, for example because the folder is gone. I dismiss the notice, delete the old session myself
and carry on. Later I quit. Farhelm says the launcher holds a first message and tells me to repeat the action on the
original session. That session no longer exists, and I'd be annoyed that Farhelm has my text but won't give it to me.

Deleting the old session after a failed replacement is a natural next step, so I don't find this far-fetched.

#### Decision

B. New session offers **Copy first message** for each refused Clone or Replace with… draft whose original session is
gone. It says the message wasn't sent. The quit question points there.

#### Why

New session is where I'd go next anyway. It already has numbered Copy buttons for launches whose session Farhelm
couldn't find, so this adds a second source to an existing control. It also needs its own wording, because the current
text says the message may have been delivered. The maintainer already chose “Let you copy drafts and failed messages.”

Option C adds a second recovery place inside a question about quitting. Reopening the old form would be worse, because
its action no longer makes sense.

The change is small and stays in the desktop app.

#### What the user would still run into

- Copy recovers the message, not the folder or other choices. Restoring those would mean converting the form into a New
  one. Few would mind.
- The button and quit warning stay until I quit, even after copying. A Dismiss button would fix that. It's a minor
  annoyance.
- A crash still loses the text, which the maintainer has accepted.

#### Doubts

It is uncommon, and I read the code without reproducing it.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

My replacement is refused. I dismiss the notice, delete the old session and start fresh in New session. That's where I'd
want the message I already wrote. If a filter has only hidden the old session, I'd look in the same place.

#### Decision

B. New session offers **Copy first message** for every other waiting launcher form that holds an edited first message.
Each says whether it came from New, Clone or Replace with…, names the session where known, and says whether the message
wasn't sent or may have been. The quit question points there.

#### Why

One rule covers deleted sessions, filtered ones and unreachable ones, and Farhelm never has to decide which it is. The
quit question also gets one instruction instead of several. New session already draws numbered copies, so the change
stays small.

#### What the user would still run into

- During another launch, New session is unavailable, so I may have to wait. Allowing Copy during a launch would fix
  that. The text stays safe and launches usually end soon.
- A copy stays listed until I reopen that form or quit. If the original session is gone, only quitting clears it. A
  Dismiss button would fix that. It's a minor annoyance.
- Only the message comes back, not the other settings. Restoring those would need a form conversion. The message is the
  hard part to rewrite.

#### Doubts

It is uncommon, and I haven't reproduced it.

#### What changed

I wanted copies only for sessions that are gone. B's point about temporarily hidden sessions persuaded me that showing
all waiting forms is simpler and more useful. I also took B's labels.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I clone a session, write detailed instructions and switch back to work while it starts. The launch fails. I dismiss the
notice, then delete the original session because I'm finished with it. Later, Quit tells me Farhelm still has my
instructions. I cancel, but there's no session left to clone.

I'd be particularly frustrated knowing Farhelm still has my words and I can't get them back.

#### Decision

Offer **Copy first message** in New session for each waiting launcher draft, including refused Clones and replacements.
Identify each by action and session name where available, distinguish multiple attempts, and point there from the exit
warning.

#### Why

New session is a natural place to recover instructions for another attempt. I might want them long before I decide to
quit.

Farhelm already offers numbered Copy buttons there when it cannot identify a created session. Extend that approach to
the drafts it already retains. Showing all waiting drafts avoids having to decide whether an original session has
disappeared permanently or is temporarily hidden.

Keep the original launch action separate, preserve the distinction between refusal and uncertain delivery, and never
automatically fill or send the recovered text.

#### What the user would still run into

New session can be unavailable during another launch or host change. Someone recovering an earlier refusal during that
interval may have to wait. Removing that delay would require another place to access the copies. It takes an additional
overlapping operation to encounter it, and the text remains available afterward.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I dismiss a failed Clone notice, delete the original session and later want my instructions back. Or I still have the
original session somewhere, but can't remember which one I cloned. In either case, New session is where I'd look.

#### Decision

Show **Copy first message** in New session for every waiting form with an edited, nonblank first message. Identify each
attempt, distinguish refusals from uncertain delivery, and point there from the exit warning.

#### Why

The existing numbered recovery buttons provide a natural home. Including every waiting form avoids making recovery
depend on whether the original session is deleted, filtered out or temporarily unavailable.

These buttons can read the retained forms directly. Preserve the existing rule that an unchanged form and its submitted
recovery copy count once. Copying should neither launch anything nor replace the current draft.

#### What the user would still run into

New session can be unavailable during another launch or host change. Independent read-only access would remove that
delay, but it requires overlapping operations to encounter it.

Copying won't dismiss the warning. A separate Dismiss action would remove that inconvenience, but copying alone doesn't
establish that I've saved my work elsewhere.

#### Doubts

None.

#### What changed

A and C would restrict the buttons to stranded forms. Their strongest argument is keeping New session uncluttered. I
still favor all waiting drafts because determining which ones are reachable adds complexity and makes the recovery
location change as filters change. Grouping the buttons addresses clutter.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I choose Clone or Replace with… on an older session, write a careful first message, launch it, and switch to another
session while it starts. It fails, I dismiss the failure notice to clear the screen, and later I delete that older
session because I am done with it. When I try to quit or restart to update, Farhelm warns me it is still holding 1 first
message and tells me to cancel and repeat Clone or Replace with… on the original session. I click Cancel to save my
prompt, only to find the original session is gone and there is no way to see or copy the message Farhelm just warned me
about.

#### Decision

Offer **Copy first message** inside New session for any refused Clone or Replace with… draft whose notice was dismissed
and whose original session is gone (or can no longer be reopened), numbering buttons when there are several. Update the
exit warning to point those stranded drafts to New session instead of the missing session, with honest wording about
whether the launch failed or may have started.

#### Why

Warning about work the user cannot recover after clicking Cancel breaks basic trust and can lose typed prompts. The
sequence is realistic: users often clean up or delete the old session they were cloning or replacing.

New session already has a multi-draft recovery footer (`launcher/view.rs`) for unidentified submissions, complete with
exact raw copying, hidden-character warnings, and privacy until clicked. Reusing it lets users recover stranded drafts
anytime—not only by pretending to quit, as Option C requires—and keeps the modal quit dialog clean and keyboard-focused
without adding non-closing copy actions to `prompt::Question`. Even if a refused New form is waiting, opening New
session brings back a `Mode::New` form that still shows those copy buttons.

#### What the user would still run into

- If another launch is currently in flight, New session stays unavailable until it finishes, as with unidentified copies
  today. Avoidable by allowing read-only recovery while busy, but small since launches are brief.
- Copying a stranded message does not clear future quit warnings until you confirm discard or reconnect. Avoidable by
  adding a per-message Dismiss button; small, since you can confirm quit once pasted.
- Only the message text is recovered, not the rest of the Clone or Replace with… settings. Avoidable by reopening the
  whole draft, but small because the source is gone and the prompt is the hard work to rewrite.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I clone or replace an older session, write a careful first message, and switch away while it starts. The launch fails, I
dismiss the notice, and later I delete the old session—or hide it behind a filter. When I try to quit or update, Farhelm
warns that the launcher still holds my first message and tells me to repeat Clone or Replace with… on a session I can no
longer reach. I want an easy way to copy my message anytime.

#### Decision

Offer **Copy first message** in New session for every waiting Clone or Replace with… draft that holds an edited first
message (numbered and labeled by action and session name where known), keeping its wording distinct from launches whose
message may have been delivered. Update the exit warning to point to New session whenever a waiting draft's notice is
dismissed and its original session is unavailable.

#### Why

New session already hosts numbered **Copy first message** buttons for unidentified launches (`launcher/view.rs`), and
opening New session already restores any waiting New draft directly. Listing all waiting Clone and Replace with…
drafts—rather than only those proven deleted—avoids brittle checks when a filter hides the original session, when
deletion happens under a filter, or when a host disables Replace with…. It also lets users grab their prompt before
deciding to quit, while keeping `exit_loss` deduplicated per form.

#### What the user would still run into

- New session stays unavailable while another launch or host change is in flight. Avoidable via a separate surface;
  small, since the wait is brief.
- Copying does not clear future quit warnings until you confirm discard or reconnect. Avoidable with a per-copy Dismiss
  button; small.
- Only the message text is copied, not the rest of the Clone or Replace with… settings. Small.

#### Doubts

None.

#### What changed

Kept Option B, but adopted Member B's broader scope: showing all waiting Clone and Replace with… drafts with edited
prompts in New session instead of gating on proven deletion. Filters can hide both the source session and proof of its
deletion, and a single rule is simpler for users and code alike. Waiting New forms still need no extra copy button
because New reopens them directly.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I type a first message, get disticted and quit. Farhelm tells me the launcher holds a message, where to find it and
whether a launch is still pending. I cancel, get my text and leave. That's what I want.

If a launch succeeds while I'm reading the question, the question changes and waits for a fresh press. I wouldn't expect
more.

#### Decision

A. Leave the rest as landed, apart from the recovery path in Q1.

#### Why

The warning covers open, hidden, pending and refused forms, and counts each message once. Untouched template text
doesn't trigger it. Landing fixed the serious leftover, where the question could vanish while a launch was going out.

The report's one optional follow-up is a test that clicks the real update menu while a host refuses at that moment. The
changed-warning behavior is already tested, so another route to it adds little.

#### What the user would still run into

- I may be warned just before a pending launch succeeds. Nobody can know the result before the host answers, so this is
  necessary.
- A crash still loses the text, which the maintainer has accepted.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q2: A, final answer

#### As the user

I write instructions, then switch to Command to start a shell first, or press Enter on a recent setup that can't take a
message. My text vanishes when the launch succeeds. The form normally keeps what I leave on another tab, so I wouldn't
guess that Launch discards it.

#### Decision

B. Before such a launch, the launcher asks something like “Launch without your first message?” It offers **Go back** and
**Discard message and launch**. This covers every way to launch, including recent setups. It never asks about untouched
template text, blank text or launches that send the message.

After I agree, Quit doesn't describe that text as a message awaiting delivery. If the launch is refused, the form
returns with my text, and Quit counts it again.

#### Why

A line near Launch can be missed, and Enter on a recent setup launches before I could read it. Quit already asks before
losing this same message, so Launch should too. Switching tabs isn't clear intent to discard.

The launcher already asks other questions in place, so I estimate a small to medium desktop change. It should also close
the two queued findings, `agent-switch-hides-prompt-silently.md` and `recent-setup-enter-drops-hidden-prompt.md`.

#### What the user would still run into

I get one extra question when I meant to abandon the message. Keeping discarded messages for later would avoid it, but
would add clutter. It appears only after I've written something and then chosen a launch that can't send it.

#### Doubts

I haven't measured how often this happens.

#### What changed

I had proposed a visible line. It could still lose the message when overlooked, and needed a special exception for
recent setups. B and C are right that one question is safer and simpler.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I write a first message, then switch to Command to start a shell and investigate something before giving the agent its
instructions. My message disappears from view. If I try to quit now, Farhelm warns me about it. If I start the shell
successfully instead, my writing disappears without warning.

I'd expect to know when I'm about to throw away those instructions.

#### Decision

When launching something that cannot receive an edited, nonblank first message, tell me before proceeding that it will
be discarded. Let me go back to retrieve it or explicitly launch without it.

#### Why

The exit warning correctly recognizes that a hidden field can contain valuable work. The same reasoning applies when
successfully launching closes that form.

I traced this through the launcher. Switching tabs preserves the draft, the request excludes an unsupported prompt, and
success releases the form. Only a prompt actually submitted gets transferred to session recovery. The existing warning
can consequently disappear while I'm reading it because a successful launch discarded the hidden text.

This is a small to medium follow-up. Check the actual outgoing prompt against the edited draft before submission, using
the launcher's existing confirmation machinery. Leave untouched templates and ordinary launches alone.

#### What the user would still run into

An extra confirmation when deliberately abandoning a message by switching launch types. Keeping every abandoned message
separately could remove that interruption, at the cost of accumulating drafts the user may have intended to discard. The
confirmation only affects someone who wrote a message and then selected an incompatible launch.

#### Doubts

I verified the behavior by reading the code. I couldn't establish how often people switch launch types after composing a
message.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I write a detailed first message, reset my choices and press Enter on a recent Pi setup. The launcher closes
immediately. Pi starts without my instructions, and I've lost them. Switching to Command and launching can cost me the
same writing.

#### Decision

Require explicit confirmation before launching without an edited, nonblank first message. A recent setup that would
discard it must stop for that confirmation too. Never describe an omitted message as awaiting delivery.

#### Why

Choosing a different setup establishes which session I want. It doesn't establish that I meant to discard my writing. A
warning beside Launch is easy to miss, particularly when using keyboard shortcuts.

The recent-setup shortcut currently fills and submits in one action. Apply the same check to every launch path, with a
fresh press required to confirm. Preserve the draft on refusal. While the launch is pending, distinguish the retained
unsent draft from a message actually submitted.

This is a small to medium desktop change that addresses both existing review findings together.

#### What the user would still run into

Deliberately abandoning an edited prompt takes another press. Retaining abandoned drafts after successful launches could
avoid that interruption, but would require another recovery and dismissal policy.

#### Doubts

None.

#### What changed

A's visible warning would help, especially when changing agents, but still permits accidental loss. C correctly
identified the misleading pending-delivery wording. I'd fix both issues together.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

Whether I leave an edited first message in an open launcher (even hidden under the Command tab or behind Settings),
launch and immediately try to quit or update while the host is still replying or waking, or leave a refused draft behind
a dismissed notice, Farhelm warns me once, starts on Cancel, keeps my text private, and lets me get back to it.
Untouched template prompts, blanks, and launchers I deliberately closed stay out of my way.

#### Decision

Leave the rest of the launcher exit warning as landed, with Q1 handled separately.

#### Why

Beyond Q1, the landed change covers all three exit paths, deduplicates drafts against unidentified copies, rewords and
requires fresh consent if a launch finishes while the warning is open, keeps the exit warning alive when a launcher
hides underneath it, and treats native window close as moving on so late replies neither steal focus from Cancel nor
switch sessions.

The report's optional real-menu Restart test covers a path whose menu click already counts as user input, while the
harder native-close path is tested directly. The three pre-existing Clippy warnings are unrelated.

#### What the user would still run into

- If a partial Replace or unreadable environment launch returns its launcher right away and stays open behind the exit
  dialog, the warning still tells you to open New session to use Copy first message, even though Cancel reveals the open
  launcher with Copy first message already on screen. Avoidable with a small check in `desktop/quit.rs`, and small
  because Cancel puts the button directly in front of you.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I write a careful first message on the Agent tab, then switch to Command—or pick Goose, Pi, or a recent setup that takes
no first message—and launch. The prompt box disappeared, and when the launch succeeds my writing is gone without a word.
Worse, if I try to quit while that launch is still starting, Farhelm warns that it is waiting for my first message's
launch result even though it never sent it.

#### Decision

Require an explicit inline confirmation in the launcher before starting any launch that would discard an edited,
nonblank first message without sending it, and have Enter on an incompatible recent setup fill the form instead of
launching immediately. Once the user confirms launching without it, stop counting that omitted prompt as awaiting a
launch result.

#### Why

A passive line near Launch (Member A) is easy to miss on a reflex Enter or click, and losing hand-typed writing is
avoidable. Requiring confirmation adds zero friction to ordinary launches, template launches, or Command launches
without an edited prompt—it triggers only when someone hand-typed a prompt and then picked an incompatible launch type.
It also resolves the pending-delivery contradiction cleanly: today `exit_loss()` (`launcher/launch.rs`) counts a dormant
prompt as pending even though `active_prompt()` (`launcher/request.rs`) omitted it, so Quit falsely says Farhelm is
waiting for that prompt's result right before `hold(None)` destroys it on success. Confirming discard before dispatch
(and handling `agent-switch-hides-prompt-silently.md` and `recent-setup-enter-drops-hidden-prompt.md` together) fixes
both issues in one small desktop follow-up.

#### What the user would still run into

- Intentionally abandoning a hand-typed prompt by switching to Command or an unsupported agent takes one extra
  confirmation click. Necessary to distinguish deliberate discard from an accidental slip.
- If a partial Replace or unreadable environment launch is still open behind the exit dialog, the wording still says to
  open New session even though Copy first message is already behind Cancel. Small.

#### Doubts

A maintainer who strongly dislikes an extra confirmation could reasonably choose Member A's visible warning line plus
filling-not-launching on recent setups, provided `exit_loss()` is still fixed not to claim an omitted prompt is awaiting
a launch result.

#### What changed

Held Option B with explicit confirmation over Member A's passive warning line, and added recent-setup form-fill and the
pending-delivery fix after checking `agent-switch-hides-prompt-silently.md` and
`recent-setup-enter-drops-hidden-prompt.md`.

Option: B Confidence: confident Limits: small

## Maintainer review

Not worth it. Until we get real feedback from real users that this happens and is annoying, it's just not worth it.
