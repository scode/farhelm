# With confirmations skipped, a second click on a tab's close button can close the next tab

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With Skip session confirmations on, the user clicks a tab's close button and clicks again at the same spot. If the first
close has already finished, the next tab has moved under the pointer and the second click ends that shell too, without
asking. A related, much narrower case can close the wrong tab when an earlier tab leaves by itself just before the
click.

## Details

Bucket: `highest`. It ends a shell and what runs in it without a question, through plain clicks with a shipped setting
on. Uncertain: the spec's text may accept it, and how often a close finishes between two quick clicks was not measured.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-terminal-set-2/f3`, `gui-terminal-set-2/f6`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: Not a clear acceptance. For the second click after the strip has shifted, `R-MSEN9` says
that with the question skipped a tab Close applies "to the tab on screen at the click", which the next tab is, and
`R-G9KB0` uses the frame shown; neither discusses this case or gives a reason for accepting it. For the click before the
shifted strip is shown, `R-5NHH8` does say "An action taken in the sub-second window before the screen updates [...] may
be carried out as delivered (accepted)", but `R-MSEN9` and `R-XRNS6` limit a skipped confirmation to the state the
screen showed. An independent check or triage should decide.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:1968`

The strip's x calls ask_to_close with the drawn skip value (set.rs:1968), which closes at once when it is on
(set.rs:730-733). When the roster drops the closed tab, the tabs after it shift left and the next tab's x takes the same
place. The guard that ignores a second press at one spot (CloseGuard, R-Z8SP5) is set only for a tab opened by a pointer
click on New terminal (disarm_new_tab, set.rs:1543). During the request the first x is busy, so the second click must
come after the reply and the roster push.

Checked: the x is not invisible when this happens. GPUI re-evaluates hover on every paint and updates the listener even
with a still pointer (vendor/gpui/src/elements/div.rs:3323-3331), so the next tab's x is revealed under the pointer, one
deferred update after the shift. Not established: how often a real close finishes inside a double click's interval;
nothing was timed.

Confidence: likely; the unverified premise is that a close and its push can complete between two quick clicks.

Possible cover: `R-MSEN9` (`CONTRACT/destructive-consent.md:85`): "A tab Close applies only to the tab its question
named, or with the question skipped, to the tab on screen at the click". The next tab is the one on screen at the second
click. `R-Z8SP5` limits its protection to "When a pointer click on New terminal opens a shell tab". `R-CR7XB` lists tab
Close among the prompts the switch skips. None of these rules discusses this case by name.

Fix: disarm the pointer on whichever x arrives under a still pointer after a close, as for a new tab.

R-G9KB0 (CONTRACT/helm-connection.md:81) makes the target the one in the frame the user was shown, and after the shift
that is the next tab. If the second click lands before that frame is presented, R-5NHH8 (helm-connection.md:83), exact
text: 'An action taken in the sub-second window before the screen updates, or in a dialog hidden behind another, may be
carried out as delivered (accepted)'. R-YT23K keeps the guards the spec names explicitly; the only one for this strip is
R-Z8SP5's, for a tab opened by New terminal. Timing remains unmeasured.

### A click before the shifted strip is shown

A second, narrower route ends in the same place. With confirmations skipped, a shell exits by itself and the tabs after
it move left. If the user presses a key and clicks a tab's close button before the screen updates, the click can close
the tab that has moved into that place, not the one they saw there.

The close chord acts only on a strip frame known to be on screen (`close_shown`, `set.rs:2767`, through `shown_choice`).
The strip's close button (`set.rs:1968`) and the all-tabs list's (3153) have no such check: they act on the id their
last drawn frame carried. GPUI sends a pointer press to the last drawn frame (`dispatch_mouse_event`,
`vendor/gpui/src/window.rs:7169-7170`). A frame is normally drawn and presented together, but a key press in a window
with pending changes draws first (`dispatch_key_event`, `window.rs:7249-7251`) and leaves that frame unpresented until
the next frame request. A click in that gap meets the shifted strip while the old one is still on screen.

It takes a tab leaving, a key press and a click within about one frame. With questions on, the question names the tab,
so nothing ends unasked. Confirmed from source for the mechanism; not run or timed.

Possible cover: `R-5NHH8` as quoted above, with "Accepted: confirmed by the maintainer on 2026-10-10" in its detail.
Against that, `R-XRNS6` says "destructive confirmations ... act only on the action and consent already shown", and a
skipped confirmation is arguably one; `R-TS3VJ` names only the close chord.

Fix: have both close buttons check the shown frame as the chord does.
