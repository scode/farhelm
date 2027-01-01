# Leftovers from showing unseen credential delivery warnings before closing Settings

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of unseen-credential-delivery-report
- Commit: fdc26c082375b773bfe37e77e270036b4990f5bb
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After landing the change that marks Settings → Credentials with an amber `!` (and reveals Credentials once before
closing Settings) whenever a credential delivery warning has not been seen yet:

1. **Close then immediate Escape before the page appears.** If you click **Close** and then press **Escape** so fast
   that Settings has not finished displaying the revealed Credentials page yet, Settings can already count the revealed
   page as seen and close on Escape without showing the warning list in Settings. Should this be left as landed (to be
   weighed alongside an existing open report where the same fast Close-then-Escape sequence can dismiss a failed
   Settings save before you see the error), or fixed in a follow-up now?
2. **Anything else.** Now that this change has landed, does anything else in it need attention?

## As the user

1. You replace a GitHub token in Settings and switch to another Settings section while Farhelm sends it to your hosts.
   One host misses the update. When you click **Close**, Settings switches to Credentials to show you which host missed
   it. To miss the warning, you would have to press **Escape** in the fraction of a second after clicking **Close** and
   before the window updates once—normally around 16 milliseconds. Even if that happened during a brief stall, your
   token is saved, no edits are lost, and the affected host still shows an amber dot and `Credentials not delivered`
   with Retry advice in the main window's **Hosts** panel.
2. When you replace a token while switching sections, searching Settings, or hitting a failed custom-agent save on
   close, Settings keeps the warning marked until you see the Credentials overview, leaves your Search text and focus
   alone, handles failed custom-agent saves first, and lets you close normally once you have seen the report.

## Decision

1. **Confident — Leave as landed, no follow-up.** Let this timing edge case be weighed alongside the existing open
   report where a fast Close-then-Escape can also skip a failed Settings save.
   - _Limits:_ Clicking **Close** and pressing **Escape** (or double-tapping **Escape** during a stall) before the
     updated window appears on screen can still close Settings without showing the Credentials list. This is avoidable
     (Settings could wait until the updated page has actually displayed on screen before marking the warning seen), and
     small because that split-second window is unlikely to be hit in ordinary use and **Hosts** still shows the affected
     host's warning. Waiting for the screen update was turned down for now because it adds extra state to match each
     shown page to the right warning for a problem nobody has seen happen.
2. **Confident — Leave as landed, no follow-up.** Nothing else from this change needs work.
   - _Limits:_ Settings keeps only the latest credential delivery report per Settings visit, does not update that report
     if a host later reconnects and succeeds while Settings stays open, and shows a plain-text pointer rather than a
     clickable link while Search hides Credentials. All three are avoidable and small because **Hosts** always shows the
     live state and clicking **Close** reveals Credentials directly.

## Why

1. Hitting the Close-then-Escape gap requires a missed delivery, an unseen report on another section, and two close
   inputs arriving within a single frame before presentation—and even then no draft is lost and **Hosts** still flags
   the host. In code, GPUI's pre-dispatch draw (`vendor/gpui/src/window.rs`) calls `page_drawn()` before routing Escape.
   Fixing it cleanly requires deferring retirement to `prompt::when_shown` with generation tracking to confirm the same
   report or refusal is still current and uncovered when the frame presents, plus avoiding a first-frame `!` flash. That
   added state belongs together with `review_feedback_queue/trailing-fresh-escape-close-dismiss-settings.md` in triage
   rather than as a separate immediate follow-up.
2. The change simplified Settings by collapsing three separate delivery trackers into one `DeliveryReport::unseen` flag
   in `credentials.rs`, covers close dialogs and approval overlays, handles failed custom-agent saves ahead of delivery
   warnings, and pairs cleanly with `#7569` (Host settings retry guidance). The stale Claude Code screenshots noted in
   the report were already refreshed on `main`, and the resolved review-queue item was removed.

## Where the members differed

All three members agreed from the start on both questions with confidence and small limits; no debate round was needed.

## Members' answers

### Q1: A, first answer

#### As the user

I replace a token, then look at another Settings page while it's being sent. One server misses it. I click **Close**,
and Settings jumps to Credentials to show me the warning. To miss it, I'd have to press Escape after that click but
before the next screen update, normally a few hundredths of a second at most. Moving from mouse to keyboard takes far
longer. If Farhelm had stalled just then, it could happen. I'd land in the main window, where the server is amber and
says its credentials weren't delivered. I'd hardly care.

#### Decision

Leave it as landed, with no follow-up. The queued report about failed saves can be settled in normal triage.

#### Why

- **It needs several unlikely things together:** a missed delivery, a report I haven't seen, and Escape before the next
  screen update.
- **The harm is small.** The token is saved, and the server keeps its warning with advice on how to retry.
- **The code confirms the gap.** A key press can make Farhelm prepare the page without displaying it, and preparing it
  counts as seeing it.
- **A fix isn't trivial.** Settings would have to track which warning was actually displayed, for two kinds of warning
  with different rules. That's new timing state for something nobody has reported.

A failed save has no amber server as a backup, so triage should weigh it separately. The timing is just as unlikely, and
that case leaves no unsaved edit behind.

#### What the user would still run into

- Close then an almost instant Escape can skip the list in Settings. Nothing fundamental requires this. Removing it
  means counting a warning as seen only after it has been displayed. A typical user wouldn't run into it, and Hosts
  still shows the problem.

#### Doubts

A long stall would widen the gap. Someone who presses Escape repeatedly during one could hit it, but Hosts would still
tell them.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I replace a token, switch to another Settings page and finish what I was doing there. I click Close and immediately
press Escape. Settings disappears, so I assume the replacement worked everywhere. Later, a host still has a warning in
Hosts.

I'd want to know about that host before leaving Settings.

#### Decision

Leave this as landed. Consider credential warnings alongside failed saves when the existing review item comes up for
triage.

#### Why

The timing problem is real. It can also happen with a single Escape if an ordinary credential save finishes just before
the key arrives, while I'm still on Credentials.

Both cases require a delivery warning and input in the brief interval before the screen updates. The token is saved, no
draft is lost, and an actual delivery failure remains visible in Hosts with instructions for retrying.

Farhelm already has a way to wait for presentation. Using it here also requires checking that the same report or refusal
is still current and its page remains uncovered when the callback runs. That work belongs together for both kinds of
feedback. I wouldn't schedule it separately for this case.

#### What the user would still run into

The report can disappear without being shown. A delivery still underway when Settings gets its answer may have no host
warning yet, although a subsequent failure will appear there. Waiting for presentation would close this gap. The narrow
timing and surviving host feedback make it a small limitation.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I replace a token in Settings and switch to another section while Farhelm sends it to my hosts. One host fails to
receive it. When I finish, I click **Close** and press **Escape** almost simultaneously—before Settings can even redraw
once to show **Credentials**—and Settings closes without showing the warning list. (The same could happen if I
double-tap **Escape** while the window is briefly stalled.) Normally, a human double-tap is much slower than a single
screen refresh, so I would almost never hit this. Even if I did, my token saved, I lost no edits, and the main window's
**Hosts** panel still shows the host's amber dot and `Credentials not delivered` warning.

#### Decision

Leave the behavior as landed, with no follow-up from this plan. Let this be weighed together with the existing report
for failed Settings saves during triage.

#### Why

A user only hits this if two close inputs land within a single frame (~16 ms at 60 Hz) while an unseen delivery warning
is waiting on another section, and even then nothing is lost and **Hosts** still flags the affected host.

Fixing it is not trivial. GPUI's pre-dispatch draw (`vendor/gpui/src/window.rs`) runs `page_drawn()` before routing a
key. Waiting for frame presentation via `prompt::when_shown` requires generation tracking to confirm the same report or
refusal is still uncovered at presentation (`R-TS3VJ`), plus handling the first frame's sidebar `!` mark so it does not
flash and trigger an extra repaint. Under Principle 8, an unobserved sub-frame leftover with a visible fallback in
**Hosts** does not warrant that added state right after landing, and
`review_feedback_queue/trailing-fresh-escape-close-dismiss-settings.md` already tracks the shared issue.

#### What the user would still run into

Pressing **Close** then **Escape** (or **Escape** twice during a stall) before one frame presents can close Settings
without showing the **Credentials** warning list. Nothing fundamental requires this—deferring retirement to `when_shown`
with generation checks would remove it—but the sub-frame timing window and the persistent warning in **Hosts** make it
unlikely to bother a typical user.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I replace a token and go to another page while it's sent. If a server misses it, Credentials gets an amber mark. I can
click it, or close Settings and be shown the servers once. The next Close works. If I'm searching, a short line points
me to Credentials and my typing isn't interrupted. If a custom agent also failed to save, I deal with that first. This
is what I'd want.

#### Decision

Nothing else needs to happen. Leave it as landed.

#### Why

- **It does what was agreed.** Both original ways to miss the warning are covered by one rule, which also replaced three
  separate pieces of tracking.
- **I looked for ways it could annoy people and found none worth fixing.** Settings can't keep refusing to close over
  the same report. A report behind a question or another dialog stays marked. Moving on while a close waits leaves the
  mark in place.
- **The other leftovers are settled.** The old screenshots were refreshed, and the host retry advice has landed.

#### What the user would still run into

- If a server takes over 20 seconds, Settings can stop my Close to say it couldn't deliver, while adding that delivery
  is still running. The line stays even if delivery then succeeds. Nothing fundamental requires this. Removing it means
  showing "still sending" separately and updating the line when delivery finishes. It's already queued
  (`slow-delivery-reported-as-failed.md`). It needs a slow server, costs one extra Close, and Hosts shows the real
  result.
- Settings keeps only the latest report, so a second replacement that misses servers hides the first. Keeping one per
  credential would fix it. Few people would hit this, and Hosts still marks each server.

#### Doubts

Closing now brings the slow-server message forward more often, which slightly strengthens the case for that queued item.
I checked this by reading the code and tests, without running anything.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I replace a token and register a custom agent in the same visit to Settings. The registration fails. I want to correct
it or discard it without losing track of which hosts missed the token. If I'm searching for another setting, I want to
finish typing before looking at the warning.

#### Decision

Leave the rest as landed. No additional follow-up is warranted.

#### Why

The failed registration gets attention first. Both correcting it and discarding it leave the delivery report available.
Search keeps its contents and focus, and the warning remains marked when another dialog covers Credentials.

The landed tests cover those sequences, including closing from another section in a short window. The landing report
also resolves the screenshot discrepancy.

The companion Hosts change gives users a place to check the current problem and retry delivery. Keeping the Settings
report about the original save makes sense because a later connection can change the outcome independently.

#### What the user would still run into

Settings keeps only the latest warning report during that opening. A later successful connection can leave an earlier
warning visible there, and closing Settings loses that report. Keeping a history or updating reports from live host
results would remove those limitations. Neither seems worthwhile for an occasional delivery problem when Hosts already
shows current failures.

A long report still requires scrolling. The pinned summary tells users where to find the details.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I replace a token and either switch sections or search while Farhelm sends it to my hosts, or I close Settings to save a
token alongside a custom agent whose save fails. If a host reports a delivery warning, **Credentials** gets an amber `!`
(without falsely claiming a save failed), Search shows a compact pointer without interrupting typing, a failed custom
agent stays primary until I fix or discard it, and closing once edits are settled reveals the top of **Credentials**
once. Seeing the overview—or replacing or deleting the token—clears the mark so later closes proceed normally.

#### Decision

Leave everything as landed; nothing else from this plan needs a fix or follow-up.

#### Why

The landed change closes both missed-warning gaps cleanly while simplifying Settings by replacing three separate
delivery trackers with a single `DeliveryReport::unseen` flag in `credentials.rs`. Edge cases—covering close questions
or approval dialogs, discarding a refused custom agent before staying open on Credentials, clearing on clean
replacement, deletion, or configuration import, and keeping focus on footer **Close** so a short window doesn't scroll
past the missed hosts—are all handled and covered by tests. The `TODO.md` entry and resolved review-queue item were
cleaned up, the changelog fragment aligns with `#7569`, and the two stale Claude Code screenshots were already refreshed
on `main`.

#### What the user would still run into

- If a missed host reconnects and receives the token while Settings stays open, the saved report stays in Settings until
  you visit **Credentials**, close Settings, or replace or delete the token. Avoidable by subscribing Settings to host
  delivery updates, but small and already accepted in the prior review.
- During a Settings Search that hides **Credentials** from the sidebar, the footer pointer is plain text rather than a
  clickable link, so reaching **Credentials** takes clearing Search or clicking **Close** first. Avoidable by making it
  clickable, but small and consistent with other Settings notices.
- The sub-frame timing race from Q1 (small).

#### Doubts

None.

Option: A Confidence: confident Limits: small
