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

### Landing

#### What landed with it

This plan landed right after the host credentials plan, in the same round, and its stack was rebased onto that plan's
tip. Before that, main had gained only queue bookkeeping since the stack was based. The two plans touch different parts
of the product (link clicks and tunnel offers here, host credentials and remote uninstall there), and the only file both
edited is the archive of triage outcomes, where each only appends its own entries; both sets were kept. Neither plan
changes the protocol version, and this one changes no database.

#### Fixes made at landing

Four spec text fixes and two comment lines, no change to what the code does:

- The rule for links in a directly integrated agent's transcript (R-NFHM0) did not say that switching to a shell tab
  cancels a pending link click and an unfinished selection, nor that a finished selection survives the switch. It now
  does, citing the two tests that check it. In #5338.
- The same rule did not say which spelling of an address the tunnel uses. It now says that the tunnel offer's length
  check and the tunnel request both use the address as printed, never the browser's encoded form, so encoding cannot
  move a link across the limit, while a plain click opens the encoded form. That is what #5335 built; the rule now cites
  its two tests. The fix went into #5338, the last PR that edits this rule.
- The terminal grid's rule on program hyperlinks (R-458GX) said a tunnel click sends the encoded address. The code sends
  the hyperlink's target exactly as the program wrote it, and the helm parses it again. The rule now says so. In #5327.
- The terminal grid module now declares that it can affect the tunnel rules, since it decides which addresses get a
  tunnel offer. Without that, a later change to that code would not be checked against them. In #5327.
- Two comments that restated rules now cite them by ID, in #5337 and #5338.

#### Review

The cross-plan review found no interaction with the host credentials plan or with anything on main.

The two spec-compliance reviewers split the rules between them. Everything complies apart from the gaps fixed above, and
one finding that I settled without sending the plan back:

- In the Mac app, a click on a loopback link (`localhost`, `127.0.0.1` and similar) in a terminal or agent transcript is
  refused, with an explanation, until Farhelm knows whether the session runs on this Mac. This applies to local sessions
  too: a click is refused until the session's tunnel list first arrives (how long that takes was not measured), and if
  fetching the list fails, every such click is refused until a later fetch succeeds. The report says that moving the
  pointer away and hovering again retries it. The terminal module's new rule R-SZ05K, which covers transcripts too,
  states this. No rule in the product spec does, and the product's link rules say a web link opens on a click with no
  confirmation (R-MMYJW) and that a plain click opens it directly from the app (R-6D18Q). The reviewer counted that as a
  product rule change you had not approved.
- I did not block on it. Your triage outcome for this plan says to "distinguish unknown from local in transcripts and
  terminals" and to "refuse both clicks with an explanation until the destination is known". It was written about remote
  sessions and does not mention that local sessions wait too, but its wording covers them. The global rule that general
  statements describe ordinary operation (R-765KA) covers a narrow exception stated in the rule where it applies, and
  the wait for the first tunnel list is one; the cross-plan reviewer reached the same view. The case where the list
  cannot be fetched is less narrow: a local session's loopback links then stay unclickable until a fetch succeeds. I did
  not add product spec text, since that wording is yours to approve.

#### Possible follow-ups

- If you want the product spec to state the refusal, the reviewer proposed this rule for the tunnels part, next to
  R-EAST9: "In the Mac app, until Farhelm knows whether a session runs on this Mac, a click or Cmd-click on a loopback
  link in its terminal or directly integrated agent's transcript is refused with an explanation; in a remote session
  either click also needs the host-and-port hover on screen at the press." The docs page on working in a session does
  not mention the refusal either.
- The new refusal messages for tunnel links are worded in plain sentences, unlike the neighboring link refusals, which
  read "cannot open: ...; hover again".
- A local session could be told apart from a remote one by the kind of host, without waiting for the tunnel list. Then
  only remote sessions would need to wait for it.
- The report's open questions stand: the file check that keeps running after a keyboard tab switch, host text still
  passed as plain strings until display, the refusal message's advice to enlarge the window, and other dialogs that may
  hide their text from screen readers the way the tunnel warning did.

#### Checks

Both plans of this round were checked together, at the link and tunnel consent plan's rebased tip (`b142602b`), which
sits on the host credentials plan's tip. That was before the landing's spec text fixes. The merged heads differ from it
only in both plans' landing spec fixes, two code comments in the link plan that cite rule IDs, and queue bookkeeping
under `plans/`, none of which any test reads.

Run on the test worker, an arm64 (aarch64) Ubuntu machine:

- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`: no warnings but the unused notification-settings
  method main already has, which is why they ran without `-D warnings`;
- `cargo build -p farhelm --locked`: built;
- the whole Rust workspace's tests except the desktop app crate, through the recorder
  (`cargo nextest run --workspace --exclude farhelm-desktop`): run 19ff2c90-2cb1-482b-a103-83ef11b59ecd, all 10,020
  passed. One test printed a runtime `SKIPPED`, which is missing coverage, not a pass: a login-shell check that needs
  zsh, which the worker lacks. It covers nothing either plan changed. The run included the real Podman environment
  lifecycle test, which passed;
- the doctests of the protocol and helm crates, through the recorder: run b1ac5ebd-3bfc-41f5-bed6-22136172617d. Those
  crates have no doctests, so it only confirmed they build;
- the desktop app's end-to-end smoke (`python3 -B scripts/gui-e2e-smoke.py`), which drives the real app with its session
  list, host menus and terminals: run 0366e675-2007-4b75-a738-c44f28141ac4, 48 of its 49 steps passed. The paste step
  was skipped, as on every Linux run, because headless Mutter never gives the app the clipboard. It started while the
  spec text fixes were being made, so the checkout it built may include some of those spec lines; nothing it runs reads
  them. It does not open Host settings' Credentials section or click a transcript link, so the focused tests in the
  workspace run are this round's coverage for those.

Run locally at the same tip: the screenshot goldens (`python3 scripts/check-gui-goldens.py`), run
6aea9f25-6594-4887-9cd3-5d69d28764f0, matched; `python3 -B scripts/spec-for check`: 0 errors, at both plans' tips and
again after the fixes; `cargo fmt --all -- --check`, `python3 releasing/check-changelog.py format`, the test-sleep check
(`python -B scripts/check-test-sleeps.py`) and the docs website build (`bun run build`): passed;
`python3 scripts/check-agents-md.py`: 0 errors and the one warning main already has. `dprint check` passed on every
changed Markdown, JSON and TOML file except `TRIAGE_OUTCOMES_ARCHIVE.md`, which is already unformatted on main. Both
plans only append to it, and their appended entries are formatted.

Reused: nothing from the executors' runs. They were taken at earlier revisions, and the workspace run above covers more
at the tip.

Skipped:

- the Mac-only test of host-supplied text shaping (`host_text::`), which the link plan's change to how host text is
  emphasized calls for (nothing in the host credentials plan touches it): no test Mac was reachable, and the executor
  found it offline too. Its Linux tests ran in the workspace run, but the Mac line-breaking they cannot see stays
  unchecked until a Mac runs it or the release gate's macOS leg does;
- the GUI crates' doctests: their code examples are all marked not to compile;
- the desktop app crate's own tests (its startup, updater and supervisor discovery), since neither plan changed that
  crate, and the end-to-end smoke covers the app;
- the Linux app lifecycle run, since startup and quit did not change;
- real uninstalls on a Mac, since the remote Mac uninstall's shell commands are covered by the helm's tests against
  Linux stand-ins;
- the real-agent tests, which spend vendor turns and are opt-in, since neither plan changes how agents are launched or
  detected;
- hosted CI, which runs only on demand and would repeat the worker's suites.
