# Show the right destination before opening a link

## What this was about

An agent could put part of a hostname or file path in bold. The whole thing looked like one address but a click could
open just the first part. Farhelm now checks the whole displayed line across formatting changes. An address or path that
touches an escaped character stays plain text.

On a Mac, a plain click on a remote session's `localhost` link opens a service on your Mac. Cmd-click alone offers a
tunnel to the remote machine. Even Cmd-click could reach your Mac if the list of tunnels hadn’t arrived or the app
encoded a long address before checking its length. A fast click could also open a page before you saw which machine it
would reach.

The triage decisions required Farhelm to show the destination before either click and to act only on one complete
gesture. For a link eligible for tunneling, the transcript and terminal both need to know which machine the session is
on. Even a local session has to wait for that first answer. If the check fails, move the pointer away and hover again.
For a remote session the preview must also have appeared before you press. Clicking too soon gives an explanation. An
answer or a new preview arriving while you hold the button down can’t authorize that click.

In a transcript, switching to a shell tab used to leave a link pressed. Changing Control partway through a click on a
Mac could also let two separate clicks add up to a Cmd-click. Switching tabs, pressing another button or releasing a
different button now cancels the press and any unfinished row selection. A finished selection stays available to copy.

## Things you should know

The tunnel warning used to expose the title and buttons to a screen reader while leaving out the risks. The same dialog
now exposes the summary and all three paragraphs before Allow tunnels, whether you start from an agent reply, a
terminal, Settings or an approval card. A remote page can read cookies from other services on 127.0.0.1, the browser’s
private-network checks don’t apply, and any program on your Mac can connect to the open tunnel. Consent still starts
off. Cancel gets focus first and Shift-Tab moves to the warning so you can scroll it with the keyboard.

The tunnel limit is still 4,096 bytes as printed. Farhelm shows the full address the browser would use, even when
encoding makes it longer. If the preview won’t fit, neither click opens the page. Addresses over the limit as printed
still get no tunnel offer, just as in a shell tab. They follow the ordinary browser path. Web links to other hosts and
clicks handled by a terminal program keep their previous behavior.

## Open questions and possible follow-ups

If you hover over a file path and switch to a shell tab by keyboard, the check for whether the file is downloadable can
keep running in the background. That was already true before this change. Switching tabs now cancels the click
independently of that check. A separate fix could cancel the check on leaving and verify a fresh one on return.

Some transcript text still travels through the app as ordinary strings until the app prepares it for display. The spec
calls for marking host text as untrusted as soon as it arrives. The review found no new path to display unescaped text.
Moving that distinction earlier is separate work.

The message for a preview that hasn’t appeared yet also suggests enlarging the window. Hovering again and waiting for
the preview is enough if it fits. The new check for a frame reaching the screen applies to tunnel hints. File previews
and program links without a tunnel hint still use the existing checks on the last drawing.

The accessibility change covers the shared tunnel warning. Other dialogs that display plain text, including some Delete
and Replace confirmations, may have the same omission. Those need a separate audit.

## PRs

- [#5327](https://github.com/scode/farhelm/pull/5327/changes) checks complete addresses and paths in formatted replies.
- [#5331](https://github.com/scode/farhelm/pull/5331/changes) refuses clicks while the destination is unknown.
- [#5333](https://github.com/scode/farhelm/pull/5333/changes) cancels a transcript press when you switch tabs.
- [#5335](https://github.com/scode/farhelm/pull/5335/changes) checks the length of the printed address.
- [#5337](https://github.com/scode/farhelm/pull/5337/changes) waits for each new preview to appear before accepting a
  click.
- [#5338](https://github.com/scode/farhelm/pull/5338/changes) keeps two separate clicks from opening a tunnel.
- [#5340](https://github.com/scode/farhelm/pull/5340/changes) exposes the full tunnel warning to screen readers.

## Checks run, reused and skipped

The Linux runs used `cargo nextest run -p farhelm-gui --lib` through the test recorder, with four slots and no retries.
The tests simulate Mac clicks in the app and observe the browser request or the command sent to the helm.

- For #5327, 185 transcript and host text tests passed on b8308970 and again with the strengthened tests used in
  bc353157 (`62676667-7dc8-4c82-b570-9ea044a8841f`, `36217105-46ad-473b-b52f-e242228dc2b0`). The host text and prompt
  host text pictures matched in `scripts/check-gui-goldens.py` (`5ab3809d-775c-4208-a367-6158bfdeb58d`).
- For #5331, 568 transcript and terminal tests passed on c05f9313 (`a471da6b-e995-4aa4-a8d7-6bb4afdf76a0`). Both updated
  checks for stale hints and clicks handled by the terminal program passed (`4edeba06-c5a5-42a1-a357-93975c5deed8`).
- For #5333, the same selection passed all 571 tests on 4df30812 (`ef117dd9-2ec7-4ee6-82bb-3595598fb0f8`), including
  switching away and back during a press. The stronger check for a late press on the old frame passed on a4493930
  (`abecb13d-6303-472a-a2b9-e34e58970412`).
- For #5335, 172 transcript and preview tests passed on abee6af6 (`83a386b8-bbb1-440c-9ef9-7ddf47d2a607`). Both focused
  tests passed on b3d4a95f with real text layout, including a preview that fits at 2400×1800 and overflows at 960×600
  (`8133be66-8e3a-4f78-9986-795326271e74`).
- For #5337, 575 transcript and terminal tests passed on 90a98d95 and 576 on bcfb542c, including both clicks before and
  after the first preview appeared (`be7619fb-ebe6-4f0b-83b2-452c644a3458`, `cc7efe18-9637-445b-b3f5-7be71c4ce6f1`).
- For #5338, 174 transcript tests passed on d62191e9 (`3072ab2f-38b1-4d68-8c3e-a7974904cd8b`). They include the button
  pairs the Mac app receives when Control changes mid-click and a fresh Cmd-click on the same link.
- For #5340, 597 transcript, terminal, approval and Settings tests passed on 6b2664bf
  (`c5173148-0610-4c0e-8b86-0d7f458c2b2d`). All four routes checked the names, roles, values and order inside the dialog
  before Allow. The separate 59 prompt and dialog tests passed (`0a413d68-aac0-43c8-8284-4548568f08f8`). The tunnel
  warning, prompt and dialog pictures matched (`24632d85-3e76-4964-9e13-7fb11a5f0bc5`).

I rebased the seven changes onto be2137f9. Main had changed when Settings and template controls can act, and how Farhelm
checks a session before replacing or deleting it. The new checks leave the tunnel switch, approval warning, preview
timing and tab selection alone. I kept both sets of review records and verified that each PR still adds and removes the
same lines. I reused the picture comparisons because the relevant drawing code and scenes were unchanged.

To check the combined behavior with the new Settings and session changes, I reran the transcript, terminal, host text,
prompt, dialog, tunnel approval and tunnel Settings tests on 79b71afe. All 675 selected tests passed
(`f17f0d7a-98f8-49a0-8e56-ee11ee0d879f`). The filter excluded 3,298 others. The recorder summary found all 16 runs,
including both picture comparisons, with no failed run or runtime skip marker.

`cargo fmt --all -- --check`, the test delay checker and changelog format check passed. The spec checker had 288
warnings and no errors. The agent instructions check flagged one old heading citation in the archive. The archive
already failed formatting on older entries, so I checked the seven appended entries separately. They and the other
changed Markdown checked by dprint passed.

The test Mac was offline. The checks cover real text layout on Linux and the accessibility information the app supplies
to the platform. They don’t establish CoreText layout, native mouse timing, the platform’s final accessibility tree or
what VoiceOver actually speaks. No real browser, agent or tunnel was needed to check which action the app requests. The
desktop smoke suite doesn’t exercise these link gestures or the tunnel warning.

## Review outcome

Each PR passed a separate Opus 5.5 review at high effort. The reviews led to stronger checks for stale presses, covered
and oversized previews, and clicks before the first preview appeared. The first code review covered only part of the
routed specs. Separate reviewers covered the full spec reading lists.

Both reviewers of the rebased stack found it consistent with the product rules. The module specs now say to recognize
whole links across style changes, refuse an unknown or changed destination and cancel mismatched gestures. They also
make the existing exclusion of web addresses from file paths explicit for callers. No product rule changed. The
background file check and the handling of untrusted text above remain follow-ups.
