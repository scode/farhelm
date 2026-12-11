### What this was about

In an Antigravity (ACP) session on a remote host, a `localhost` address in the agent's transcript opened on this Mac's
own loopback, so it reached nothing or the wrong local server. The same address printed in a shell tab of that session
says whose port it is on hover and offers Cmd-click to open it through a tunnel. You decided that the transcript should
offer the terminal's tunnel as well, replacing the earlier approval (approval 17 of the
`directly-integrated-harnesses-acp` plan) under which the transcript offered none. You chose Cmd-click, as in a
terminal, over the Shift-click the TODO entry asked for.

The transcript now does what a terminal does, in the Mac app:

- On hover, the app asks the helm about the session's tunnels: whether the session's host is remote, and which tunnels
  are open. For a remote session, a loopback address then shows the terminal's hint: the host and port, "⌘-click to open
  it through a tunnel", and that a plain click opens it on this Mac.
- Cmd with no other modifier opens it through the session's tunnel. The first time anyone opens a tunnel, the app shows
  the tunnel warning; accepting it is one shared setting, so later tunnels open at once until it is turned off in
  Settings.
- Any other click opens the address as printed, as before.
- As before for plain clicks, and now for Cmd-click too, a click on such an address is refused, with the reason, if its
  hover display was not fully visible when the button went down.
- A failure to ask the helm about the session's tunnels, to open one or to close one shows in the terminal's tunnel
  notice at the top of the transcript, with Dismiss. Before this change the transcript showed none of these failures.
- Elsewhere nothing changes. Tunnels are a Mac-app feature in terminals too, so on Linux neither surface offers one, and
  a local session's `localhost` is this machine's own.

The docs page "Work in a session" now says that a remote session's `localhost` address works in the transcript as in a
shell tab: the hover names the host and port, Cmd-click opens it through a tunnel, and a plain click opens it on your
Mac. It used to say the transcript offered no tunnel.

### Things you should know

- The code review found two ways a gesture the user did not mean as a click could still act. Both existed before for
  plain clicks, but with this change they could open a tunnel, so both are fixed here, matching the terminal:
  - A press dragged off the transcript's text and back to where it started counted as a click.
  - A press still held when the session's host became unreachable (the transcript dims under the unavailable card) could
    act on release.
- Product rules changed only as you approved: R-EAST9 (the tunnel offer covers the transcript) and R-Z6HX9 (the
  transcript's Cmd-click), with the exact wording from planning.
- Module rules were brought in line with the new behavior, none needing approval:
  - R-99F5K and R-NFHM0 (the direct-agent view): the transcript's hover, gesture and notice.
  - R-4PRNS (window layering): the tunnel warning drawn above approval cards also covers a transcript's Cmd-click.
  - R-CJBKS (approval cards) and R-VZT7S (the helm's session routes): these named only a terminal's Cmd-click.
  - The terminal module now declares that it falls under the product's security rules, which govern how text from the
    host is shown (the tunnel hint names the host) and the tunnel consent step. The spec checker had warned that the
    declaration was missing.
- One code comment in the Settings tests quoted R-EAST9's old wording; it now cites the rule without the stale quote.
- The release note lives in the existing unreleased Antigravity entry rather than a new one, because this amends work
  that has not shipped yet.
- The review feedback queue:
  - The item about the transcript hiding tunnel failures is removed, since this fixes it.
  - Two items are narrowed to what remains:
    - transcript link bugs: the part about an open hover display keeping stale words after a fresh answer from the helm
      is fixed;
    - an unreachable session's transcript still taking input: the part about a pending press is fixed.
  - The TODO entry is removed.

### Open questions and possible follow-ups

- A click on a remote loopback address before the helm has answered about the session's tunnels, or after that request
  failed, gets no hint. So it opens on this Mac without the hover having said whose port it is. Terminals behave the
  same way, so a fix belongs to both surfaces. It is an untriaged review queue item about remote loopback links opening
  undisclosed; its text still names a function this change merged into another, which triage should update.
- Two older differences between the transcript and a terminal now apply to Cmd-click as well. Both are queued from an
  earlier review of the direct-agent view, waiting for triage:
  - when an approval card covers the transcript's hover display, the reason a click was refused is drawn under the card,
    where a terminal raises it above;
  - in a small window the hover display can end up on top of the pointer, so a click lands on the display and does
    nothing, where a terminal refuses the click and says to enlarge the window.
- An edge case from a planning decision. The tunnel offer accepts addresses up to 4096 bytes. The plan chose to judge
  the transcript's address in its normalized (percent-encoded) form, reasoning that this kept the hover and the open
  consistent with each other. It does, but a terminal judges the address as printed. An address under the limit as
  printed and over it once encoded, such as one with a very long non-ASCII path, gets a tunnel offer in a terminal and
  none in the transcript, where Cmd-click then opens it on this Mac. I recommend leaving it unless it comes up: the fix
  is to keep the printed text for the hint and the open, and the case needs a URL thousands of bytes long.
- After Escape closes the hover display, the display reopens while the pointer rests if the helm's next answer about the
  session names the host differently (the host was renamed, say). A terminal does the same, and the change keeps the two
  identical on purpose. No follow-up recommended.
- If the helm's answer about a session's tunnels fails while the transcript is still loading, the "Connecting" text can
  draw over the failure notice until the transcript loads. A small layout follow-up: stack Connecting below the notice.
- R-CJBKS describes what a terminal's tunnel code does, but lives in the approval cards' internal spec, so a change to
  the terminal never brings it to the spec review. The review suggested moving that part to the terminal's internal
  spec. I left it out because moving a rule between modules is a spec restructuring beyond this plan; I recommend it as
  a small spec-only follow-up.
- R-14Z7Z, a product rule, says tunnel read and close failures show in the notice. Failures to open one show there too,
  in terminals before this change and now in the transcript. Widening its summary to "read, open and close failures"
  needs your approval; I recommend it.
- The spec review suggested also listing the transcript's new tests under the product rules for tunnel consent
  (R-Z0J91), for links opening through the helm rather than the window (R-6D18Q), for which addresses count as loopback
  (R-RN9SB) and for the failure notice (R-14Z7Z). I left those product spec files alone beyond the approved edits.
  Adding them changes no rule's wording, only which tests are listed under each. I recommend adding them in the same
  small spec change as the R-14Z7Z wording, if you approve that.

### PRs

- #5277: the transcript's hover hint, Cmd-click tunnel, consent and failure notice, with the specs, docs page, release
  note and queue bookkeeping (one PR; the plan allowed one or two).

### Checks

Run now, on the final code (the last commit only rebased over a TODO.md and plans change on main and reworded the commit
message):

- `cargo nextest run -p farhelm-gui -E 'test(/direct_agent::tests::/)'` through the recorder: run
  c97204cb-5a24-426d-8fde-d42e63c57166, 65 passed.
- Checks that the new tests fail without the fixes they guard:
  - run c422e441-35a2-4766-9579-5bec77d63031: the drag-off-and-back test before its fix, failed as expected;
  - run 86bd07bf-860a-428b-8a71-ca426e943561: the test of a press pending when the host becomes unreachable, before its
    fix, failed as expected;
  - run ae5b7ef0-7cca-4eb7-9978-fff5ed37814d: that test with the fix taken out again, failed as expected;
  - run a0777614-124d-4f4d-aec5-21a01c32d558: the drag test with the drag fix taken out again, failed as expected.
- `cargo fmt --all --check` and `cargo clippy -p farhelm-gui --all-targets -- -D warnings`: clean.
- `scripts/spec-for check`: 0 errors, 382 warnings (383 before; the missing security declaration's warning is gone).
- `scripts/check-test-sleeps.py`: 0 delays lacking a rationale.
- `releasing/check-changelog.py format`: ok.
- `dprint check`: only `TRIAGE_OUTCOMES_ARCHIVE.md` flagged, as on main.
- `scripts/check-agents-md.py`: 8 errors and 1 warning, all in queue and archive files this change does not touch; they
  are on main too.

Reused, both from the PR's first full revision, before the review fixes:

- Run c590c86c-03d8-4b87-b6ac-b6c8e5557921, 97 passed: the direct-agent tests plus the GUI tests matching tunnel or
  loopback, including the terminal's tunnel tests. The terminal's code has changed since only in comments, so that
  coverage still applies.
- The docs website build, with all internal links valid (not a recorder run, so no run id). The docs page has not
  changed since.

Skipped:

- The Settings tests: that file changed in one code comment only.
- The runtime, end-to-end and macOS suites: the change is GUI-only, and the GUI tests decide the platform themselves, so
  they cover both the Mac and Linux behavior.

Several runs during the work failed on test bugs written and fixed in the same session, not flakes, and are kept:
7213a369-41dd-4c5a-869a-e60c8a425299, 184eb825-8f12-402e-af12-90ca583e3782, dc927d6d-e7b5-48f9-9ca6-a7ead3ed47ec,
5c4bbd37-0ebd-4619-ab61-1f04ebf205d1, d101a167-0fc1-4175-a103-37772fb07e4e and 873b2003-df8a-4733-9edc-652a6cb44e6e.

### Review gate

The plan's gate, a fresh-context `gpt-6.2-sol` review at high effort, ran seven rounds. It found no blocker (P0) or
serious (P1) issue in any round; per round it found these moderate (P2) and minor (P3) issues:

- Round 1: 1 moderate, 1 minor.
- Round 2: 1 moderate, 3 minor.
- Round 3: 2 minor.
- Round 4: 1 moderate, 1 minor.
- Round 5: 1 minor.
- Round 6: 1 moderate, 2 minor.
- Round 7: 2 minor.

Every finding was fixed except those listed under open questions above: the click before the helm answers (round 1), the
two queued differences from a terminal (round 2), the Escape reopen (round 3), the encoded-length case (round 4), and
the Connecting overlap (round 7). The fixes covered the drag and unreachable-host cases above, the notice's placement
and readability, and several tests that could pass without exercising what they claim.

The spec-compliance review ran on the whole change twice. The second time the rules were too many for one reviewer, so
two reviewers split them. Three further reviews covered the changes that followed. The final outcome is clean, and
nothing needs you. Every "fix in this work" finding was made except one: moving R-CJBKS, listed above as a follow-up.

### Landing

#### What landed with it

This was the only plan in the round. Since its PR was based, main gained only plan bookkeeping, so nothing on main could
interact with it. The rebase applied without conflicts and changed nothing.

#### Review

I read the whole change against the plan. It does what the report says, and no more than the plan asked: a remote
session's `localhost` address in an Antigravity (ACP) transcript now gets the terminal's own tunnel hint, Cmd-click on
it goes through the same tunnel path as a terminal's (one shared gesture test, the same first-tunnel warning), any other
click opens it on this Mac, and the terminal's tunnel failure notice now shows over the transcript. The two click fixes
the report names (a press dragged off the transcript and back, and a press still held when the host became unreachable)
match the terminal's behavior. The product rule edits (R-EAST9, R-Z6HX9) carry the wording you approved at planning.

Two spec-compliance reviewers, one per part of the routed rules, checked the rebased change. One part was clean. The
other found two rule summaries that left out something their detail promises, both fixed in this landing, with no change
of meaning:

- R-99F5K (the direct-agent view) now says in its summary that an open hover takes the new words when the session's
  tunnels are read again, and that tunnel failures show in the notice, which is hidden while the surface is unreachable.
- R-Z6HX9 (the product rule for the transcript's links) now says in its summary that an address or path containing or
  touching a visible escape is not a link. This predates the plan; the review queue item listing it
  (`trailing-direct-agent-spec-summary-mismatches.md`) is narrowed to its other seven rules.

So the report's closing line, that the final spec review was clean, was not true of this landing's review until these
fixes; nothing needed you.

#### Possible follow-ups

The report's follow-ups stand. The reviewers added one record-only point about a product rule: R-6D18Q says the window
never opens a link itself, while a plain click on a web link in a terminal or a transcript is opened by the app
directly, as before this change. Correcting its wording needs your approval; it could join the R-14Z7Z wording change
the report recommends.

#### Checks

The change is in the desktop GUI only, plus spec files, one docs page and bookkeeping. Main after the merge is the
tested tree plus plan bookkeeping; the landing fix after the checks changed only rule summaries and a review queue file,
which no code check reads.

Run now, on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine:

- the desktop GUI crate's tests through the recorder (`cargo nextest run --workspace --exclude farhelm-desktop` with
  `-E 'package(farhelm-gui)'`), which include the transcript's and the terminal's tunnel tests: run
  ab24b560-144d-4642-bba7-8b2cfe6c9227, 3773 passed, 4 skipped, no runtime skips;
- `cargo clippy --all-targets`: only the unused `save_ntfy_config` warning in the helm that main already has;
- the docs website build (`bun install --frozen-lockfile`, then `bun run build` in `website/`): passed.

Run now, locally:

- `python3 -B scripts/spec-for check`: 0 errors, before and after the landing fix;
- `dprint check` on every Markdown, MDX, JSON and TOML file the change touches (the changelog fragment is excluded from
  dprint): passed, again after the landing fix;
- `python3 releasing/check-changelog.py format`, `cargo fmt --all -- --check` and the test-sleep check
  (`python -B scripts/check-test-sleeps.py`): passed;
- `python3 scripts/check-agents-md.py`: the same 8 errors and 1 warning main has, in files this change does not touch.

Skipped: the workspace runtime and end-to-end suites, the desktop app's checks, the GPUI end-to-end smoke and the
screenshot goldens. Nothing in the helm, the supervisor or the desktop app changed, the smoke never reaches a
transcript, and no golden scene shows a transcript's hover.
