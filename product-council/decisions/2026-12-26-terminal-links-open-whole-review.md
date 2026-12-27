# Follow-ups after printed link, click-handling, and cleared-scrollback selection fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of terminal-links-open-whole
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes improved how Farhelm detects printed links and handles terminal clicks: web addresses and file paths now
end cleanly before Chinese and Japanese stops, commas, and closing brackets, keep balanced parentheses, strip
surrounding bold asterisks, recognize file paths followed by a colon, open terminal-wrapped web addresses up to 8,192
characters whole (refusing longer ones rather than opening them cut short), and fall back to each line's own file path
when two long paths on consecutive lines do not name one joined file. In terminals, double-clicking a link now acts
once, Option-clicking a link no longer sends arrow keys, pressing the copy key right after dragging inside a terminal
program that uses the mouse no longer hides the hint explaining how to select text, clicking the top message bar
dismisses it without clicking text underneath, and selections stay anchored after clearing scrollback once the host runs
the updated supervisor. Eight follow-up questions came out of reviewing these changes:

1. **Web addresses inside long single-line minified JSON (over 8,192 characters without spaces):** To avoid opening a
   cut-off address when a very long web address runs past the 8,192-character limit where Farhelm stops reading, Farhelm
   refuses to link an address unless it sees a space separating the address from that cutoff. Because only spaces count,
   a short web address inside a single-line minified JSON response longer than 8,192 characters is no longer clickable
   even though quotation marks clearly show where it starts and ends. This worked before. Should Farhelm leave this as
   is, or plan a small follow-up so any character that cannot appear in a web address (such as quotation marks, angle
   brackets, braces, whitespace, or Chinese and Japanese punctuation) proves the address ended before the limit?
2. **Web addresses inside packed single-quoted code or block comments:** Widening printed web addresses to keep single
   quotes and asterisks caused a regression when an earlier single quote or block-comment opener ends right against an
   address with non-space text immediately following — such as `'see https://example.com/x',next` or
   `/* https://example.com/x*/`. Farhelm now pulls the trailing characters (`',next` or `*/`) into the address and opens
   the wrong page, whereas both opened cleanly before. Should Farhelm leave this as an accepted tradeoff, or plan a
   small follow-up to cut common code and comment closers without breaking real addresses that contain quoted arguments
   or wildcard segments?
3. **Curly quotes, ellipses, full-width opening brackets, and wide punctuation marks:** The recent changes stopped links
   at Chinese and Japanese stops, commas, and closing brackets, while three related boundary issues remain open: curly
   quotes and the ellipsis character (`…`) still attach to web addresses or file paths, a file path right after a
   full-width opening bracket (such as `（`) cannot be clicked, and full-width exclamation, question, colon, and
   semicolon marks still attach to a link right before them. Should Farhelm leave these as is for good, leave them for
   later review alongside other open issues, or plan a small follow-up now?
4. **Double-clicking a link in an agent's chat view:** Terminal tabs now ignore repeat clicks when you double-click a
   link, but in a directly integrated agent's chat view, double-clicking a link still acts twice — opening two browser
   tabs or downloading a file twice — and Farhelm's documented link behavior currently notes that difference as an
   exception. Should Farhelm keep chat links acting on every click, leave this for later review, or plan a small
   follow-up so chat matches terminal tabs and remove that exception?
5. **Consecutive long file paths each broken across two lines:** An isolated long file path broken across two lines is
   clickable, and two separate single-line paths on consecutive rows each stay clickable. When a full-screen terminal
   program prints several consecutive long file paths and inserts its own line break inside each one, however, none of
   them become links. Should Farhelm leave this unlinked for good, leave it for later review alongside other open
   issues, or schedule an investigation now?
6. **Double-clicking Dismiss on the failed-tunnel notice:** Clicking or double-clicking the top message bar in a
   terminal normally swallows both clicks, but double-clicking Dismiss on a failed-tunnel notice still lets the second
   click pass through to whatever sits behind it — selecting text or clicking a running program in a terminal, or
   opening a hidden link in chat. Should Farhelm leave this as is, or plan a small follow-up so Dismiss swallows the
   second click in both views?
7. **Clicking the top message bar while holding Right Option on macOS:** Because the top message bar now keeps clicks
   from reaching the terminal text underneath, clicking it while holding Right Option on macOS no longer cancels an
   active voice dictation, whereas clicking terminal text still cancels it. Should Farhelm leave this as is (keeping the
   dictation recording), or make clicking the top message bar cancel a held dictation too?
8. **Anything else needed after these changes:** Beyond questions 1 through 7, does anything else in these changes need
   a fix, follow-up, or decision?

## As the user

1. I run a command that prints an API response or tool result as one long minified JSON line over 8,192 characters with
   no spaces. Right in front of me is a short web address neatly wrapped in quotation marks. Hovering does nothing, even
   though the exact same address in a shorter line right above it opens fine and this worked before.
2. I am reading tightly packed code or a block comment in a terminal or chat, such as `'see https://example.com/x',next`
   or `/* https://example.com/x*/`. Because plain printed links open immediately without a preview, clicking sends my
   browser straight to a missing page with `',next` or `*/` tacked onto the end. At the same time, when I work with API
   addresses that contain quoted parameters or wildcard segments, I expect those addresses to open whole too.
3. In Chinese or Japanese replies, an agent puts a file path inside wide brackets like `（notes/summary.txt）` or puts a
   wide colon right after a link, and the path is not clickable even though closing wide brackets and commas work. In
   English replies, an address wrapped in curly quotes or followed by an ellipsis opens a broken page with the mark
   attached.
4. I double-click a link in a directly integrated agent's chat out of habit, the same way I double-click in a terminal
   tab. In the terminal I get one browser tab or one download; in chat I get two tabs or a duplicate file in Downloads.
5. In a narrow window, a full-screen program lists several long file paths without bullets and inserts its own line
   break inside each path. Hovering does nothing, even though a single broken path on its own is clickable, so I have to
   copy the path in pieces or ask for the file another way.
6. A localhost tunnel fails and puts a red notice with a Dismiss button across the top of my terminal or chat, or above
   the open tunnels list. I double-click Dismiss out of habit. The notice vanishes on the first click, and the second
   click hits whatever was behind it — selecting a word, clicking a running program, opening a link I never saw, or
   potentially closing an active tunnel when the list shifts upward.
7. On macOS, I am holding Right Option while dictating a prompt when a "Download failed" message appears at the top of
   the terminal. I click the message away so I can read the line behind it and expect to keep speaking; throwing away
   what I just said would be an unwelcome surprise.
8. Three further issues sit right beside what changed. First, on macOS, clicking the message strip at the bottom of a
   terminal showing attached files while holding Right Option throws away my active voice recording, even though
   clicking the top message bar leaves dictation alone. Second, when I click a link near the top of a terminal and
   Farhelm refuses it, the same top refusal banner pops up right under my pointer, yet because Farhelm currently leaves
   that banner transparent to clicks while my pointer stays on the refused link (or while it sits above an approval
   card), clicking the banner passes straight through to the link, a running terminal program that uses the mouse, or a
   covered approval button underneath instead of dismissing it. Third, the upcoming release notes suggest that long
   wrapped sign-in links now open whole, yet when a program itself breaks a long web address across several lines rather
   than letting the terminal wrap it, clicking still opens only the first line without warning.

## Decision

1. **Web addresses inside long single-line minified JSON — confident:** Plan a small follow-up so web addresses inside
   spaceless terminal lines longer than 8,192 characters are clickable again whenever any character that cannot appear
   in a web address (such as quotation marks, angle brackets, braces, whitespace, or Chinese and Japanese punctuation)
   separates the address from the 8,192-character cutoff on either side, while genuinely cut-off addresses stay
   unlinked. Update the upcoming release note on long wrapped addresses to match. Leaving this broken was turned down
   because it regresses everyday terminal output when the address boundaries are plainly visible. Changing directly
   integrated agent chat at the same time was turned down because chat checks each line for links as replies stream in,
   so lifting chat's separate 8,192-character line limit would require redesigning chat link detection for a much rarer
   pre-existing case.
   - _Limits:_ A web address that is itself longer than 8,192 characters or wraps across more than 128 rows stays
     unclickable (necessary: reading must stay bounded, and refusing is safer than opening a cut-off address; small). A
     short address inside a spaceless terminal line over 8,192 characters surrounded only by characters legal inside web
     addresses (such as single quotes and commas alone) stays unclickable (necessary: Farhelm cannot prove the address
     ended without reading further). In a directly integrated agent's chat view, any single line over 8,192 characters
     still offers no clickable links (avoidable by redesigning chat to look for links only around the pointer on demand;
     small, because chat replies normally have line breaks, raw tool output sits folded by default, this is not a
     regression, and copying still works).
2. **Web addresses inside packed single-quoted code or block comments — confident:** Plan a small follow-up that checks
   only whether the closing mark has a matching partner inside the address itself: stop a web address at `',` only when
   that single quote has no opening partner inside the address, and strip a trailing `*/` only when the asterisk does
   not follow a slash (keeping wildcard endings such as `/*/`). (Common endings like `';` and `')` already work today.)
   This fixes both regressions while keeping quoted-argument API addresses and wildcard path patterns intact. Leaving
   the regressions as is was turned down because both worked before and plain printed links open immediately without a
   preview, sending the user silently to a broken page. Unconditionally cutting at `',`, `*/`, or `**` was turned down
   because it breaks real API addresses with quoted parameters and wildcard segments; checking earlier text on the line
   for any opening quote or comment marker was turned down because ordinary contractions and bullets would cause false
   cuts.
   - _Limits:_ Unusual spaceless text glued directly after a closing single quote opened earlier on the line (other than
     `,`, `;`, or `)`, such as a word stuck straight onto the quote) still attaches to the address (necessary without
     language-specific parsing, because apostrophes can legitimately appear inside web addresses; small, as ordinary
     spacing and standard code punctuation already work). A rare real web address that itself contains an unpaired
     single quote immediately before a comma, or ends with an asterisk and slash not preceded by a slash, is cut there
     (necessary tradeoff of guessing link boundaries from plain text; small, as it is very rare).
3. **Curly quotes, ellipses, full-width opening brackets, and wide punctuation marks — confident:** Plan a small
   follow-up (which can be bundled with items 1 and 2) so curly quotes, ellipses (`…`), full-width opening brackets
   (such as `（` and `「`), and full-width exclamation, question, colon, and semicolon marks cleanly end or precede
   printed web addresses and file paths in both terminals and chat, while preserving curly apostrophes inside file names
   and web addresses. One refinement raised by a council member to weigh during implementation: a web address with an
   ellipsis glued directly to the end often means a program shortened it, so refusing to link that web address rather
   than trimming the ellipsis may be safer, whereas file paths stay safe to trim because the host checks that the file
   exists. Leaving these for good or waiting for later review was turned down because they are the unfinished half of
   the boundary fix already chosen — closing wide brackets work while opening ones break file paths, and English curly
   quotes and ellipses appear regularly.
   - _Limits:_ A real file name or unescaped web address that literally contains one of these marks is cut there
     (necessary tradeoff of guessing link boundaries from plain text, matching what is already accepted for ordinary
     quotes, brackets, and closing Chinese and Japanese marks). If a web address followed directly by an ellipsis is
     refused rather than trimmed, an address before an ellipsis in ordinary prose won't be clickable (avoidable by
     guessing and trimming; small and rare). Less common non-ASCII punctuation glued directly to a link without spaces
     (such as guillemets or an em-dash) can still attach unless Farhelm matches every kind of Unicode quote and bracket
     (avoidable by matching all of them; small for typical output).
4. **Double-clicking a link in an agent's chat view — confident:** Plan a small follow-up so double- or triple-clicking
   a link in a directly integrated agent's chat acts only once — matching terminal tabs — while still keeping the
   explanation visible if you double-click a link Farhelm refuses to open, and remove the chat-only exception from
   Farhelm's documented link behavior. Leaving chat links firing twice or waiting for later review was turned down
   because users expect the same click gesture to act the same way in both terminal and chat views, accidental
   double-clicks should not open duplicate tabs or downloads, and the fix is small.
   - _Limits:_ Two clicks slower than the system double-click interval still open the link twice, and deliberately
     trying to open two copies within the double-click interval produces only one open (necessary: Farhelm cannot tell
     those intentions apart from click timing alone). Double-clicking a web address just to select text still opens it
     once (avoidable only by delaying every single click or changing how links open; small, and already kept as a
     separate open issue).
5. **Consecutive long file paths each broken across two lines — confident:** Leave this for later review alongside other
   open missing-path issues rather than closing it for good or scheduling an immediate fix now, keeping a note about the
   narrow idea of splitting consecutive broken lines whenever one line ends with a file extension and the next begins
   with a slash. Scheduling an immediate fix or asking the host to check multiple candidate line combinations was turned
   down because normal terminal wrapping, bulleted lists, home-directory paths, isolated two-line broken paths, and
   consecutive single-line paths already work, nothing wrong opens, how often users hit this is unverified, and a narrow
   extension-based rule misses relative and extensionless paths while risking false splits at dotted folder names or
   displacing working single-line paths. Closing it permanently was turned down because a safe rule may still prove
   worthwhile if agents turn out to print this layout often.
   - _Limits:_ An unbulleted list of consecutive long file paths that a full-screen program breaks across two lines
     itself stays unclickable (avoidable by asking the host to check multiple candidate line combinations or adding a
     carefully scoped boundary rule; small, because normal terminal wrapping, bulleted lists, and home-directory paths
     already work, nothing wrong opens, and copying remains available).
6. **Double-clicking Dismiss on the failed-tunnel notice — confident:** Plan a small follow-up (which can be bundled
   with item 4) so double-clicking Dismiss on the failed-tunnel notice swallows the second click in both terminal and
   chat views, and check the same notice inside the open tunnels list so a repeat click cannot close a tunnel after the
   notice disappears and shifts the list upward. Leaving it as is was turned down because a stray second click can
   select text, click a running program, open a hidden link, or close a tunnel, and the guard already exists for the
   message bar right above it.
   - _Limits:_ A second click slower than the system double-click interval still reaches what is underneath, and a
     deliberate immediate click on the newly exposed spot within the double-click window is ignored until a fresh click
     (necessary: Farhelm cannot distinguish those intentions from click timing alone).
7. **Clicking the top message bar while holding Right Option on macOS — confident:** Leave this as is so clicking the
   top message bar keeps an active voice dictation recording running instead of discarding it. Cancelling dictation on a
   banner click was turned down because throwing away spoken text unexpectedly is much worse than keeping the recording;
   clicking terminal text cancels held Right Option because Option-dragging selects terminal text (which does not apply
   to a message bar), other overlays already leave dictation running, and explicit ways to cancel remain available.
   - _Limits:_ If someone holds Right Option intending to Option-drag hidden top-row text and starts the drag directly
     on a visible top message bar, clicking dismisses the bar without cancelling the dictation hold, so releasing Right
     Option can send a recording or start hands-free dictation (avoidable by cancelling dictation if a click on the bar
     turns into a drag or on dismissal; small, because people rarely try to drag hidden text behind a solid banner, the
     recording indicator stays visible on screen, and cancelling on a plain click would discard speech for anyone
     dismissing a message while talking).
8. **Anything else — tentative (recommendation):** Act on two items all three members agreed on, plus two additional
   items backed by 2-to-1 majorities:
   - _Unanimous (all three members):_ Plan a small follow-up so a plain click on the attachment message strip at the
     bottom of a terminal no longer cancels a held Right Option voice dictation on macOS (while starting a drag there to
     select terminal text still cancels it), matching item 7; and qualify the upcoming release note on long wrapped
     addresses so it clearly names terminal-wrapped addresses rather than addresses broken across lines by a program
     itself.
   - _Majority (2 of 3 members):_ Stop clicks on the top refusal banner from passing through to the link, a running
     terminal program that uses the mouse, or covered approval-card controls underneath — at minimum stop letting clicks
     pass through when no approval card is open, and have clicks on a refusal banner shown over an approval card dismiss
     it rather than hitting covered controls. The third member opposed changing this because the banner lets clicks pass
     through only while the pointer stays on the same refused link and Farhelm's documented behavior accepts the overlap
     with approval cards.
   - _Majority (2 of 3 members, one unsure):_ Schedule a follow-up investigation now for long web addresses that a
     program itself breaks across multiple lines, aiming to open them whole, show a preview when continuation is
     uncertain, or refuse rather than silently opening a cut-off address. The third member preferred leaving this for
     later review while qualifying the release note because it is a pre-existing high-priority open issue, it is
     unverified how often current agents print plain broken addresses rather than hyperlinks that the program marks up
     directly, and joining plain multi-line addresses safely is a larger design task.
   - Doing nothing further was turned down unanimously because losing spoken dictation on an attachment-strip click is a
     clear bug with a tiny fix and the upcoming release note overpromises.
   - _Limits:_ Until program-broken web addresses are addressed, a long plain-text address that a program breaks across
     lines itself still opens only its first line without warning (avoidable with a dedicated multi-row joining or
     preview design; **matters** — two members flagged this as an avoidable limit worth surfacing because silent
     truncation breaks sign-in links and how often current agents print plain broken addresses is unverified). Even with
     a fix, genuinely ambiguous line breaks where the next line could be ordinary prose cannot be joined with certainty
     and must preview the joined address or offer no link (necessary, because the screen does not say whether the next
     line continues the address). If the top refusal banner is left unchanged, clicking it without first moving the
     pointer off the top-row link passes the click through, re-triggering the refusal or sending a click to a running
     program (avoidable by stopping clicks from passing through when no approval card is open and letting clicks dismiss
     a banner shown over an approval card; small in the dissenting member's view, more noticeable when a running program
     uses the mouse in the two majority members' view); if clicks dismiss a banner shown over an approval card, reaching
     a covered button takes one extra click (avoidable where space permits placing the banner clear of the button;
     small). Also noted as small limits from reviewing the whole set of changes: scrolling with the mouse wheel while
     the pointer rests on a failed-tunnel notice does not scroll the terminal or chat underneath (avoidable
     opportunistically during item 6; small, as the notice is narrow); contrived single spaceless lines packed with
     hundreds of single-quoted or parenthesized addresses can slow down briefly when moving the pointer over them
     (avoidable with faster address matching; small, as ordinary logs, JSON, and HTML stay fast); and sessions on an
     older host supervisor keep the old cleared-scrollback selection shift until that host updates (avoidable by
     updating the host; small and expected).

## Why

1. **Long single-line minified JSON (Q1):** Minified JSON and compact structured logs are everyday output from coding
   agents and API tools, and breaking quote-bounded links regresses a case programs really use. In
   `crates/gui/farhelm-grid-model/src/links.rs`, `URLS` already excludes whitespace, `"`, `{`, `}`, `|`, `\`, `^`, `<`,
   `>`, `` ` ``, box-drawing characters, and `CJK_MARKS`, while `url_window` and `row_links` currently test only
   `.contains(' ')` to prove separation from the 8,192-character scan cutoff (`R-1A6GH`). Switching both checks to a
   shared non-URL breaker helper (plus updating `R-1A6GH` and `releasing/changelog.d/long-wrapped-addresses.md`) is a
   small, low-risk fix that also stops scanning long JSON lines earlier. By contrast, directly integrated chat
   (`crates/gui/farhelm-gui/src/direct_agent/links.rs`, `R-NGDBY`) scans lines eagerly inside `linked()` on every
   streamed delta and keeps raw tool output folded inside closed work groups, so lifting chat's 8,192-character line
   limit would require redesigning chat link discovery around lazy hover-window scanning for a rarer, pre-existing case.
2. **Packed single-quoted code and block comments (Q2):** Plain printed URLs open immediately without a preview, so
   pulling `',arg` or `*/` into the destination silently opens a 404 where `#6574` (`5c89980fa`) regressed previously
   working output. Unconditionally adding `"',"` or `"*/"` to `CLOSERS` in `crates/gui/farhelm-grid-model/src/links.rs`
   breaks legitimate OData URLs (`Items(ID='a',Name='b')`) and wildcard paths (`docs/*/index.html`), and scanning
   earlier prose on the line risks false cuts on English contractions (`Don't`). Checking local pairing inside the
   matched text itself inside `url_end` — tracking single-quote parity alongside the existing parenthesis balance so
   `',` cuts only when the `'` has no opening partner inside the address, and stripping a trailing `*/` only when `*`
   does not follow `/` (leaving `**` alone for globs) — fixes both regressions in a handful of lines alongside Q1 and
   Q3, works identically across wrapped rows because rows are joined before `url_end`, and updates `R-D3RVW`.
3. **Curly quotes, ellipses, full-width opening brackets, and wide punctuation (Q3):** Leaving opening full-width
   brackets (`（`, `「`) and full-width `！`, `？`, `：`, `；` unhandled right after `#6573` (`97914af26`) fixed closing
   brackets and stops leaves Chinese and Japanese output visibly inconsistent, while curly quotes and `…` hit English
   replies regularly. All three open queue items (`review_feedback_queue/cjk-punctuation-joins-printed-links.md`,
   `review_feedback_queue/full-width-opening-bracket-breaks-path-link.md`, and
   `review_feedback_queue/full-width-marks-join-printed-links.md`) touch the same small boundary lists in
   `crates/gui/farhelm-grid-model/src/links.rs` and `crates/gui/farhelm-grid-model/src/paths.rs` (plus `R-N67K8`,
   `R-D3RVW`, and `R-E1B0S`), shared by terminals and chat. Trimming `’` only at link boundaries preserves apostrophes
   inside names like `O’Brien/report.pdf`; Member A's refinement to refuse rather than trim a web address with a glued
   `…` avoids opening program-truncated URLs while keeping host-verified file paths trimmable.
4. **Chat link double-clicks (Q4):** Consistent click behavior across terminal and chat surfaces matches the 2026-12-24
   stray-input principle, and double-clicking a chat link should not open two browser tabs or save a duplicate download.
   In `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `event.click_count` is already available at the single
   `view.links.pressed(...)` call site; passing it into `TranscriptLinks::pressed` in
   `crates/gui/farhelm-gui/src/direct_agent/links.rs` and ignoring repeat clicks on release (except on held-back
   refusals so the refusal explanation stays visible, mirroring `AttachedTerminal::link_released` in
   `crates/gui/farhelm-gui/src/terminal/attached.rs`) closes `review_feedback_queue/double-click-opens-link-twice.md`
   and removes the chat-only `R-M5XPE` exception to `R-Z6HX9`.
5. **Consecutive hard-broken two-line file paths (Q5):** Normal terminal soft-wrapping, bulleted lists, `~/` paths,
   isolated two-line broken paths, and consecutive single-line paths already work; nothing wrong opens and the user can
   copy the path. Scheduling an investigation now is premature because the real-world frequency of unbulleted TUI-broken
   multi-row path lists is unverified, host-checked multi-row chain disambiguation adds hover-state complexity and extra
   round trips to the deliberately conservative `R-1TGWM` exception, and a narrow extension-before-`/` heuristic in
   `crates/gui/farhelm-grid-model/src/paths.rs` (`path_links`) misses relative paths (`src/...`, `crates/...`) and
   extensionless files, can still misfire on dotted directories (`github.com`, `conf.d`) or displace working single-line
   candidates, and creates neighborhood-symmetry issues across the four-row window (`line - 2..=line + 1`). Keeping
   `review_feedback_queue/two-long-paths-joined-as-one.md` in ordinary triage preserves the issue alongside other
   missing-path items without committing to a fragile partial rule.
6. **Failed-tunnel notice Dismiss double-click (Q6):** Both `AttachedTerminal` and `DirectAgentView` already render
   `MessagePresses::guard()` right beneath the top overlay holding `tunnels::notice_line`
   (`crates/gui/farhelm-gui/src/terminal/tunnels.rs`), so arming that guard on a mouse click of Dismiss takes roughly
   fifteen lines, closes the gap with `MessagePresses` (`crates/gui/farhelm-gui/src/terminal/disclosure.rs`) right above
   it, and cleans up `R-6V6DF`. Members A and B also spotted that `notice_element` renders inside the open tunnels
   popover directly above the tunnel rows' close buttons, so checking that path prevents a repeat click from closing an
   active tunnel when the list shifts upward.
7. **Top message bar click during Right Option dictation (Q7):** `cancel_modifier_combo` in
   `crates/gui/farhelm-gui/src/terminal/attached.rs` (`R-6VHWT`) exists so macOS Option-drag (local selection) and
   Option-click (cursor move) on terminal text are not misread as a lone Right Option dictation hold. Dismissing a top
   message bar (`disclosure.rs`) starts no terminal gesture and carries no intent to discard speech; keeping the
   recording matches `R-6VHWT`, other chrome and overlays, and prior rulings protecting dictated speech.
8. **Remaining items after landing (Q8):**
   - _Attachment-strip dictation cancellation (unanimous):_ In `crates/gui/farhelm-gui/src/terminal/attached.rs:4432`,
     `AttachedTerminal::press` calls `actions::cancel_modifier_combo(window, cx)` before checking
     `if self.attachments.read(cx).covers(event.position)` at line 4440 — contradicting its own comment ("Only grid
     presses count here") and Q7, and discarding spoken work on an attachment-strip click. Moving the cancellation into
     `grid_press` is a one-line fix that keeps Option-drags originating on the strip disarming the lone modifier.
   - _Release note qualification (unanimous):_ `releasing/changelog.d/long-wrapped-addresses.md` currently reads broadly
     enough to promise that all wrapped long sign-in links open whole, whereas `#6576` covers only terminal-wrapped
     addresses; tightening it alongside Q1 prevents misleading expectations.
   - _`RefusalLine` click pass-through (2-to-1 majority):_ In `crates/gui/farhelm-gui/src/terminal/disclosure.rs`
     (`RefusalLine::draw`) and `attached.rs:3755`, a refusal raises as pointer-transparent (`R-FQ0R9`) unconditionally
     whenever the pointer remains on the refused link — even with no approval card open — and both new tests in `#6580`
     moved the pointer off the link before clicking. On row 0 under mouse reporting (`R-AKPGS`), clicking the solid
     explanation sends the press straight to the running program; over an approval card (`R-FV5SS`), it can hit a
     covered approval control. Not raising when no approval card is open fixes the common case without changing
     `R-FQ0R9`, and letting clicks on a raised explanation dismiss it protects approval controls as well.
   - _Program-wrapped web addresses (2-to-1 majority):_
     `review_feedback_queue/program-wrapped-address-opens-truncated.md` is already queued as high priority, and unlike
     Q5 it opens a cut-off destination silently. Members A and B argue that silent URL truncation is the largest
     remaining hole in this plan's core promise and merits a dedicated follow-up (with preview or refusal when
     continuation is uncertain); Member C argues it is pre-existing, already queued, unverified against how often
     current agents emit plain non-OSC-8 hard-wrapped URLs, and a substantial design problem better left to ordinary
     triage once the changelog is qualified.
   - _Minor items noted and accepted:_ `tunnels::notice_element` uses `.occlude()` (blocking wheel scroll over the
     banner; easy opportunistic tweak to `.block_mouse_except_scroll()` during Q6), `web_addresses` has a quadratic
     worst case (~28 ms at 8 KB) on contrived spaceless single-quoted/parenthesized runs, and older host supervisors
     keep old cleared-scrollback selection numbering until updated. The silent second click on a refused file link is
     already tracked by the completed `file-link-refusal-advice` plan.

## Where the members differed

- **Q1 (settled in round 2, confident):** All three members chose Option B (`confident`) for terminals in round 1, but
  Member B flagged `Limits: avoidable` because directly integrated chat (`R-NGDBY`) separately skips link scanning on
  lines over 8,192 characters and suggested investigating chat alongside terminals. In round 2, after checking how chat
  rebuilds lines eagerly on every streamed update and keeps raw tool output inside folded work groups, Member B moved to
  `Limits: small`, joining Members A and C on terminal-only Option B plus updating
  `releasing/changelog.d/long-wrapped-addresses.md`.
- **Q2 (settled in round 3, confident):**
  - _Round 1:_ Member A chose Option A (`confident`), pointing out that cutting at `',` breaks OData URLs like
    `Items(ID='a',Name='b')` and cutting at `*/` breaks wildcard paths; Members B (`unsure`) and C (`confident`) chose
    Option B to extend `CLOSERS`.
  - _Round 2:_ Members crossed paths — Member A moved from A to B (`confident`) after devising the local pairing rule
    (cut `',` only when the quote has no opening partner inside the address; strip trailing `*/` only when `*` does not
    follow `/`), Member B held B (`unsure`) seeking a conservative local rule, and Member C moved from B to A
    (`confident`) after accepting Member A's round-1 OData and wildcard counterexamples before seeing Member A's new
    pairing rule.
  - _Round 3:_ Members B (`confident`) and C (moving back from A to B, `confident`) both adopted Member A's local
    pairing rule, settling Q2 unanimously and confidently.
  - _Best argument against the decision:_ Plain-text heuristics can still cut a vanishingly rare real URL containing an
    unpaired single quote before a comma or ending in `x*/`, while still leaving rarer glued forms like
    `'See https://a.test/x'and` attached.
- **Q3 (unanimous in round 1, confident):** All three members chose Option C (`confident`) from the start; no debate was
  needed. Member A noted one refinement for implementation: refusing a web address with a glued `…` rather than trimming
  it, because `…` often signals truncation.
- **Q4 (unanimous in round 1, confident):** All three members chose Option C (`confident`) from the start; no debate was
  needed.
- **Q5 (settled in round 3, confident):**
  - _Round 1:_ Three-way split — Member A chose Option B (`confident`, ordinary triage), Member B chose Option C
    (`unsure`, investigate bounded host-checked pairings), and Member C chose Option A (`confident`, close for good).
  - _Round 2:_ Members B and C converged on Option B (`confident`), while Member A moved from B to C (`unsure`)
    proposing a narrow chain-only rule splitting where a row ends in a file extension before `/`.
  - _Round 3:_ Member A moved back from C to B (`confident`), agreeing that missing links in an unverified narrow layout
    matter less than silently opening wrong addresses, while Members B and C showed that the chain-only extension rule
    still misses relative and extensionless paths, can displace individual-row path candidates, and creates
    four-row-window symmetry subtlety in `path_links`.
- **Q6 (unanimous in round 1, confident):** All three members chose Option B (`confident`) from the start; no debate was
  needed. Members A and B additionally caught that the same failed-tunnel notice renders inside the open tunnels list
  above tunnel close buttons and recommended checking that surface too.
- **Q7 (unanimous in round 1, confident):** All three members chose Option A (`confident`) from the start; no debate was
  needed.
- **Q8 (tentative after round 3 — script letter check corrected):** Although all three members ended on the letter `B`,
  they did not agree on the full scope of Option B, so the script's letter-only comparison overstates agreement;
  combined with Member A's `unsure` confidence and Members B and C's `Limits: avoidable` flag on program-broken web
  addresses, the outcome is `tentative`.
  - _Round 1:_ Member A chose Option B (`unsure`, promote `program-wrapped-address-opens-truncated.md` or qualify the
    release note); Member B chose Option B (`confident`, fix `RefusalLine` click pass-through and
    `AttachedTerminal::press` cancelling dictation on attachment-strip clicks); Member C chose Option A (`confident`,
    nothing further).
  - _Round 2:_ Member C moved from A to B (`confident`), adopting both of Member B's verified click-handling fixes and
    Member A's release-note clarification while keeping program-broken addresses in ordinary triage. Member A added
    Member B's attachment-strip dictation fix while opposing `RefusalLine`; Member B added Member A's program-broken
    address item and release-note clarification (flagging `Limits: avoidable`).
  - _Round 3:_ All three agreed on fixing attachment-strip dictation cancellation and qualifying
    `releasing/changelog.d/long-wrapped-addresses.md`. On `RefusalLine` click pass-through, Members B and C recommended
    fixing it (2-to-1) while Member A opposed it. On `program-wrapped-address-opens-truncated.md`, Members A (`unsure`)
    and B recommended promoting it now (2-to-1) while Member C kept it in ordinary triage (switching from
    `Limits: small` to `Limits: avoidable` to surface the unverified silent truncation).
  - _Best arguments against the two majority recommendations:_ On `RefusalLine`, Member A noted the explanation is
    click-through only while the pointer remains on the refused link and written rules accept approval-card overlap; on
    program-broken web addresses, Member C noted the item is pre-existing and already queued as high priority, current
    agents may mostly emit explicit OSC 8 hyperlinks, and safely joining plain hard-wrapped URLs without swallowing
    next-line prose is a substantial design problem.

## Members' answers

### Q1: A, first answer

#### As the user

I run a command that prints API data as one enormous line and want to open an address I can see in it, neatly inside
quotation marks. I hover and nothing happens, though the same address in a shorter reply works. I'd conclude that
Farhelm's links are unreliable. I can still copy the address by hand.

#### Decision

Make these addresses clickable again. If a character that can't be part of a web address, such as a quotation mark,
stands between the address and the point where Farhelm stops reading, the address is complete and should be a link.

#### Why

This worked before, and what's on screen shows where the address ends. The safeguard is right, but it accepts only one
kind of proof.

I checked the code. The matcher already stops at quotation marks, angle brackets, braces and similar characters. Only
the later completeness check insists on a space, and a comment there admits other characters would do. So this is a
small change to one check, with no new states. It needs tests on both sides of the address, and one showing that a
cut-off address is still refused. The unreleased changelog note about minified JSON has to change too.

It's less common than it sounds, because one space on the right side of the address is enough today. The fix is simple
enough to do anyway.

#### What the user would still run into

- An address surrounded only by characters that addresses may contain, such as commas, stays unclickable in such a line.
  Farhelm can't know where it ends.
- An address longer than 8,192 characters is no link. That is a chosen limit, and a typical user won't meet it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I see an address in quotation marks inside a huge one-line API response in my terminal, and clicking it does nothing. It
should open. In an agent's chat I seldom read raw one-line output. I'd have to open the folded result and scroll through
thousands of characters to find an address there.

#### Decision

Make these addresses clickable again in terminals whenever something that can't be part of an address separates them
from the point where Farhelm stops reading. Leave the chat's limit for very long lines as it is.

#### Why

The terminal part repairs something that worked before, by changing one check.

The chat limit is different. This plan didn't cause it, and it was chosen on purpose: the chat rebuilds a line each time
more of it streams in, so skipping huge lines keeps it fast. Lifting it means deciding which part of a growing line to
search and when. That is new design work for a case few people meet. Agents' replies have line breaks, so in practice
the limit affects only raw tool output.

#### What the user would still run into

- In chat, a single line over 8,192 characters has no links. Nothing fundamental requires it. Removing it takes a
  bounded search that stays fast while text streams in. A typical user would rarely meet it, and can copy the address.
- In a terminal, an address with only commas or similar characters around it stays unclickable in such a line. Its end
  can't be known.
- An address over 8,192 characters is no link. That's a chosen limit few will meet.

#### Doubts

None.

#### What changed

My decision is the same. B is right that chat differs, and I had missed it. I looked at why the limit exists, and I
count it as small.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I run a command that returns a large JSON response. Near the beginning is a short address for downloading the result. I
can see exactly where it starts and ends, but clicking does nothing. Formatting the same response with line breaks makes
the link work. I'd find that baffling.

#### Decision

Restore clickable addresses inside long terminal output whenever their boundaries are clear. Keep refusing addresses
that might have been cut short.

#### Why

The quotation marks around a JSON value give Farhelm all the information it needs. The amount of unrelated output before
or after that value shouldn't matter.

The terminal already knows which characters exclude an address. Use those same characters to establish separation from a
scan limit, on either side. Keep the existing limits on the address itself. In particular, finding another `https://`
inside a long address is insufficient evidence that a separate address starts there.

This is a small correction to the existing recognition rule. It needs neither a JSON parser nor a larger scan.

#### What the user would still run into

An address exceeding the length or row limit still won't open. Raising those limits costs more work on every hover and
redraw.

Directly integrated chat separately rejects entire overlong lines, including short addresses inside them. Fixing that
would require bounded recognition there too, without repeatedly scanning enormous streaming tool results. Someone
inspecting raw tool output could reasonably encounter both behaviors and be bothered by the difference. I'd investigate
that alongside the terminal fix.

#### Doubts

None about restoring the terminal behavior. The cost of bringing chat into agreement is less clear.

Option: B Confidence: confident Limits: avoidable

### Q1: B, final answer

#### As the user

I run a command that returns a large JSON response. Near the beginning is a short address for downloading the result. I
can see exactly where it starts and ends, but clicking does nothing. Formatting the same response with line breaks makes
the link work. I'd find that baffling.

#### Decision

Restore clickable addresses inside long terminal output whenever their boundaries are clear. Keep the existing length
limit for directly integrated chat.

#### Why

The quotation marks around a JSON value give Farhelm the evidence it needs. The terminal already recognizes those
characters as boundaries. Use that same knowledge when deciding whether an address might extend beyond the scan limit,
on either side.

Chat has a different cost. It recognizes links while building the displayed text, potentially rebuilding a growing line
with every update. Its existing limit bounds that work. Recognizing addresses around the pointer instead would require a
separate change to how chat displays and handles links.

#### What the user would still run into

An address exceeding the terminal's length or row limit remains unclickable. Raising those limits would increase the
cost of inspecting exceptionally long addresses.

Chat still offers no links on lines exceeding 8,192 characters. Someone inspecting raw tool output could encounter this,
but tool calls normally sit inside closed work groups, and the user would have to open one containing an exceptionally
long individual line and want a link inside it. I'd accept that limitation for now.

#### Doubts

None.

#### What changed

I previously recommended investigating chat alongside the terminal correction. Checking how chat presents tool output
convinced me that the difference affects a narrower activity than I initially allowed for. The separate recognition work
can wait.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I am reading an API response, agent JSON tool dump, or structured log in a terminal—a single minified JSON line longer
than 8,192 characters with no spaces. Right in front of me is `"url":"https://github.com/org/repo/pull/123"`. I move my
pointer over it to open the link, and nothing underlines or clicks, even though quotation marks clearly bound the
address and shorter JSON lines right above it open fine. Before this update, clicking it worked, so this feels like a
confusing regression in output coding agents produce constantly.

#### Decision

Plan a small follow-up so web addresses inside long minified JSON and similar spaceless lines are clickable again
whenever characters that cannot appear in a web address separate them from the scan limit, while genuinely cut-off
addresses remain unlinked.

#### Why

Minified JSON and compact logs are everyday developer output, and refusing a clearly quote-bounded address violates user
expectations and the 2026-12-24 principle that terminal links work in the cases programs really use. The fix is small
and safe: `URLS` in `crates/gui/farhelm-grid-model/src/links.rs` already excludes whitespace, `"`, `{`, `}`, `|`, `\`,
`^`, `<`, `>`, `` ` ``, box-drawing characters, and `CJK_MARKS`. Using one shared URL-breaker check instead of `' '` in
`url_window` and `row_links` (and updating `R-1A6GH`) restores links in minified JSON, HTML, and CJK/tab-separated lines
without ever opening a truncated address, and makes scanning long JSON faster by stopping at the first quote.

#### What the user would still run into

- An address that itself exceeds 8,192 characters or 128 wrapped rows is not linked. Necessary: scanning must stay
  bounded, and refusing is safer than opening a truncated address.
- A short address in a spaceless line over 8,192 characters bounded only by URL-legal characters (such as a huge
  single-quoted array `['https://a.test/x','...']`) stays unlinked. Necessary: those characters can legally appear
  inside addresses, so Farhelm cannot prove the address ended without scanning further.
- In a directly integrated agent's chat view, any single line over 8,192 characters still offers no links (`R-NGDBY`).
  Avoidable by windowing chat link scans per hover; small, as it is a pre-existing bound to keep streamed chat redraws
  fast.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I run a command that prints an API response or agent JSON tool dump as one minified line longer than 8,192 characters
with no spaces. Right in view is `"url":"https://github.com/org/repo/pull/123"`, clearly bounded by quotation marks, yet
hovering does nothing—even though shorter JSON lines right above it open fine and this worked before the update.

#### Decision

Plan a small follow-up so web addresses inside long single-line minified JSON and similar spaceless terminal output
become clickable again whenever characters that cannot appear in a web address separate them from the scan limit, while
genuinely cut-off addresses remain unlinked. Update the unreleased changelog entry to match.

#### Why

Minified JSON and compact logs are everyday terminal output, and breaking clearly quote-bounded links regresses a case
programs really use. `URLS` in `crates/gui/farhelm-grid-model/src/links.rs` already excludes whitespace, `"`, `{`, `}`,
`|`, `\`, `^`, `<`, `>`, `` ` ``, box-drawing characters, and `CJK_MARKS`. Using one shared URL-breaker check instead of
`' '` in `url_window` and `row_links` (plus updating `R-1A6GH` and `releasing/changelog.d/long-wrapped-addresses.md`) is
a tiny, zero-risk fix that also stops scanning long JSON earlier.

Bringing directly integrated chat into agreement is a separate problem: `direct_agent/links.rs` scans rows eagerly
inside `linked()` on every streamed update, so removing `within_link_limit` there requires redesigning chat link
discovery around lazy hover-window scanning rather than widening a character check.

#### What the user would still run into

- An address over 8,192 characters or 128 wrapped rows stays unlinked. Necessary: scanning must stay bounded, and
  refusing beats opening a cut-off address.
- A short address in a >8,192-character spaceless line bounded only by URL-legal characters (like
  `['https://a.test/x','...']`) stays unlinked. Necessary: Farhelm cannot prove the address ended without scanning
  further.
- In directly integrated chat, a single line over 8,192 characters still offers no links (`R-NGDBY`). Avoidable by
  redesigning chat link recognition to scan lazily around the pointer; small, because formatted chat replies rarely
  contain >8 KB single-line minified JSON, it is not a regression, and copying still works.

#### Doubts

None.

#### What changed

Held Option B, `confident`, and `Limits: small`. Member B's concern about chat's 8,192-character line limit is real, but
checking `direct_agent/links.rs` shows chat builds link ranges eagerly on every streamed delta, so matching the terminal
requires a much larger architecture change for a rarer, pre-existing case—not enough to mark Q1 `avoidable` or bundle it
into this small regression fix. Adopted Member A's catch to update `releasing/changelog.d/long-wrapped-addresses.md`.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I'm looking at tightly packed code or a database dump where a sentence in single quotes ends with an address, and more
code follows without a space. I click and get a "not found" page with junk at the end of the address. I'd delete the
junk and carry on. I'd rarely be there, since most code puts a space after the comma or before `*/`.

#### Decision

Leave it as it is. Addresses containing quotes, asterisks and parentheses keep opening whole, and this rare packed form
may take some trailing text along.

#### Why

The common neighbors already work. By my reading of the code, these all end correctly:

- an address directly inside single quotes
- one in double quotes
- one followed by `',` and a space
- one followed by `')`, `';` or `','`

What's left needs three things: an opening mark further back, an address right at the end of the quoted text, and no
space after the closing mark.

Option B's simple form would break real addresses. Some data services use addresses such as `Items(ID='a',Name='b')`,
which contain `',`. Site patterns can contain `*/`. Looking back for an opening quote is better, but then apostrophes in
ordinary sentences and asterisks used as bullets need exceptions. That's a growing set of guesses for a rare, visible
and harmless mistake.

#### What the user would still run into

- In the packed form, the click opens a wrong page. Better guessing could avoid some cases, at the cost of others. Few
  users would meet it, and the underline shows the extra text.

#### Doubts

It did work before, and it opens a wrong page rather than nothing. If people report it, matching an earlier opening
quote is the better fix.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I click an address at the end of a packed code comment or inside a quoted sentence in code. A "not found" page opens
because Farhelm added the closing marks. It worked before the update. I'd rarely meet it, but there is no preview to
warn me.

#### Decision

Fix it by checking only the address itself:

- A single quote followed by a comma ends the address when that quote has no partner inside the address.
- A `*/` ends the address when it is the last thing printed there and the asterisk doesn't follow a slash.

#### Why

C objects that this takes guesses about the rest of the line and trips over words like "Don't". This rule never looks at
the rest of the line. It asks only whether the quote is paired inside the address, as Farhelm already does for
parentheses.

C's own examples come out right. `Items(ID='a',Name='b')` stays whole because its quotes are paired. `docs/*/index.html`
stays whole because the `*/` isn't at the end.

B worries about addresses that wrap over several rows. The terminal's wrapped rows are joined into one text before this
step, so wrapping makes no difference.

It is a few lines in a function that Q1 and Q3 bring us to anyway, and it repairs something this plan broke.

#### What the user would still run into

- Text stuck directly to a closing quote, as in `'See https://a.test/x'and`, still joins the address. This is necessary,
  since an apostrophe can be part of an address.
- An address with an unpaired quote before a comma, or one ending in something like `x*/`, is cut. This is a cost of
  guessing, and very rare.

#### Doubts

I worked the cases out by reading and didn't run them. If the rule needs more than this, leaving things as they are is
fine.

#### What changed

Nothing. C's and B's concerns apply to rules that look at the surrounding text, and this one doesn't.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

An agent shows me a source excerpt containing a documentation address. I click it and land on a missing page. Looking
closely at my browser, I discover that Farhelm included the end of the comment in the address. I'd expect to be able to
follow links in code, especially in an app where I spend much of my time reading code.

#### Decision

Recognize common closing marks in code strings and block comments. Preserve apostrophes and asterisks that belong inside
addresses.

#### Why

Opening a different address is worse than making me copy one. Both examples in the brief are credible, and both worked
before.

The recognizer already handles a closing quote before a semicolon and between quoted list items. Extending that
treatment to the common cases in the question is reasonable. I'd use surrounding evidence where available, particularly
for `*/`, which can also occur in a legitimate path containing a wildcard.

I wouldn't try to determine whether an arbitrary earlier apostrophe opened a string. A contraction in prose can supply
one, and the opening mark might be outside the text being inspected. A language-aware parser would be disproportionate.

#### What the user would still run into

Some printed text admits two legitimate readings. An address ending in `*/` might really name that path. Without more
information from the program printing it, Farhelm cannot always know. Unusual quoting conventions and comments spanning
multiple lines will also defeat simple rules. Supporting more of those would require more context and language-specific
matching.

#### Doubts

The examples justify a fix. I'm less certain where to draw the boundary for an unaccompanied `*/`, given its legitimate
use in paths.

Option: B Confidence: unsure Limits: small

### Q2: B, final answer

#### As the user

I click a documentation address in a source excerpt and get a missing page because Farhelm included the end of the
comment. Elsewhere I'm working with an API whose addresses contain quoted arguments. I'd expect those arguments to
survive a click too.

#### Decision

Fix both compact code examples using Member A's pairing rule. Preserve paired quotes inside addresses and wildcard
segments within paths.

#### Why

The important improvement is that the proposed rule can work from the address itself. It doesn't need to search earlier
prose for an opening quote or determine whether a preceding apostrophe belonged to a contraction.

In `Items(ID='a',Name='b')`, the quote before the comma has a partner inside the address. In
`f('see https://a.test/x',arg)` it doesn't. Similarly, a final `*/` after a filename is much stronger evidence of a
comment ending than the same characters inside `docs/*/index.html`.

These distinctions fit the existing treatment of balanced parentheses. They recover two previously working cases without
requiring a language parser or additional context across wrapped rows.

#### What the user would still run into

A genuine address ending in `x*/` could lose its last two characters. An apostrophe earlier inside an address could also
confuse quote pairing. These require particular combinations of literal punctuation and position. More knowledge of the
surrounding code could resolve some cases, at disproportionate cost.

#### Doubts

None.

#### What changed

Member A supplied the missing constraint I wanted in the previous round. The rule avoids the concrete regressions that
persuaded Member C to prefer A, while staying local and understandable.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I am looking at source code, a diff, or grep output in a terminal or chat—for example a block comment
`/* https://a.test/x*/` or a compact call `f('see https://a.test/x',arg)`. I click the web address expecting to open
`https://a.test/x`. Because plain printed links open immediately without a preview, my browser silently opens
`https://a.test/x*/` or `https://a.test/x',arg` and hits a 404. Both worked before this update, so this is a noticeable
regression in ordinary code output.

#### Decision

Plan a small follow-up so printed web addresses stop before common code-closing sequences like `*/` and `',` (and
similarly clear closers like `':` or `**`), restoring clean opens in block comments and compact code without breaking
apostrophes or parentheses inside real addresses.

#### Why

Opening a broken page from everyday source code directly undermines trust in terminal links. Extending the existing
`CLOSERS` list in `crates/gui/farhelm-grid-model/src/links.rs`—adding `"*/"`, tightening `"','"` to `"',"`, and
considering `"':"` and `"**"`—takes a few lines and zero new state, with `R-D3RVW` updated to match. Checking specific
closing pairs is also far safer than scanning for any unmatched `'` earlier on the line, which would wrongly truncate
real apostrophe URLs in prose like `Don't visit https://en.wikipedia.org/wiki/O'Reilly`.

#### What the user would still run into

- Unusual spaceless text immediately after a closing quote or asterisk opened further back on the line (like
  `'See https://a.test/x'and` or `'See https://a.test/x'+s`) can still attach. Avoidable for specific operators like
  `'+` by adding them to the closer list, though arbitrary glued words after `'` are a necessary ambiguity with
  apostrophes in URLs; small because real code rarely glues identifiers directly onto closing quotes.
- A URL that legitimately contains literal unescaped `*/` or `',` in its path would be cut there. Necessary tradeoff of
  heuristic delimiting, and vanishingly rare.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I am reading source code or a block comment where a single-quoted string or comment opened earlier on the line ends
flush with a web address and non-space text immediately follows, such as `f('see https://a.test/x',arg)` or
`/* https://a.test/x*/`. Because plain printed addresses open immediately without a preview, clicking sends me to a
broken 404 with the closing syntax attached—even though both opened cleanly before this update. At the same time, real
web addresses containing quoted parameters or wildcard paths still need to open whole.

#### Decision

Plan a small follow-up that stops a web address at `',` only when that single quote has no opening partner inside the
address, and strips a trailing `*/` only when the asterisk does not follow a slash—fixing both regressions without
breaking real quoted-argument or wildcard addresses.

#### Why

Member A's local pairing rule resolves the tradeoff cleanly. In `crates/gui/farhelm-grid-model/src/links.rs`, `url_end`
already walks the matched text tracking parenthesis balance. Tracking single-quote parity in the same pass cuts
`f('see https://a.test/x',arg)` cleanly while leaving OData addresses like `Items(ID='a',Name='b')` intact (where the
quote before the comma closes one opened inside the address). Stripping a trailing `*/` only when not preceded by `/`
fixes `/* https://a.test/x*/` while preserving wildcard paths like `https://a.test/*/edit` and `https://a.test/docs/*/`
(and leaving `**` alone preserves `**/...` globs). It adds a handful of lines in code Q1 and Q3 already touch, with no
cross-line lookback or language parsing.

#### What the user would still run into

- Unusual spaceless text directly after a closing quote opened further back, such as `'See https://a.test/x'and`, still
  joins the address. Necessary: apostrophes can appear inside URLs, so Farhelm cannot reliably separate arbitrary glued
  words from a URL without a parser.
- A rare URL that itself contains an unpaired single quote immediately before a comma, or ends in something like `x*/`,
  would be cut there. Necessary tradeoff of plain-text delimiting; very rare.

#### Doubts

None.

#### What changed

Changed back from Option A to Option B (`confident`, `Limits: small`). My round-2 switch to A was driven by
unconditional `',` and `*/` breaking OData and wildcard URLs, and by not wanting cross-line lookback heuristics. Member
A's local pairing rule (unpaired `',` inside the address, trailing non-slash `*/`, and no `**`) removes both regressions
cleanly in a few lines.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I work in Japanese or Chinese, and the agent writes a file name followed by a wide colon and an explanation, or puts it
in wide brackets. The file can't be clicked, though it works before a wide comma. In English, an address in curly quotes
opens a missing page. I'd notice, and I couldn't guess the rule.

#### Decision

Finish the job in one small follow-up: all these marks end a link, and a path right after an opening one can be clicked.
One refinement: a web address with `…` attached should not become a link, because the `…` often means the program
shortened it.

#### Why

These are the leftovers of a fix the maintainer already chose, split off only because the decision named some marks and
not others. Users who write Chinese or Japanese would meet them in ordinary replies. Terminals and chat share the same
recognition code, so one change covers both.

Triage would only ask the same question again. Doing it with Q1 means touching this code once.

Removing the `…` and linking the rest would open a shortened address, which the landed plan calls worse than no link.
File paths are safe to trim, because the host confirms that the file exists. A curly apostrophe inside a file name must
be kept.

#### What the user would still run into

- An address or file name that really contains one of these marks, such as a Japanese page title ending in `！`, is cut
  there. The text alone can't settle it, and the marks already handled have the same cost.
- An address followed by `…` in ordinary prose isn't clickable. This is avoidable by guessing, but rare.

#### Doubts

The `…` refinement differs from the fix suggested in the queue.

Option: C Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

An agent writes `文件（src/main.rs）` and I want to download the file. The path looks perfectly ordinary, but nothing
happens when I hover. Elsewhere the agent gives me an address in curly quotes, and clicking opens a page with the
closing quote in its name.

I'd expect both to work just as they do with familiar ASCII punctuation.

#### Decision

Handle all three groups of punctuation together in terminals and directly integrated chat. Preserve apostrophes inside
names and treat an ellipsis as surrounding punctuation when it follows a complete link.

#### Why

For someone working in Chinese or Japanese, brackets and punctuation without intervening spaces are everyday writing.
The landed change recognizes the closing half of a bracket pair while leaving its opening half attached to a file name.
There's little justification for that distinction.

The terminal and chat already share the recognizers. Extend their common boundary rules, including the recognition of
paths broken across rows. Check what happens on both sides of a mark, as in `文件：src/main.rs`.

Curly apostrophes deserve some care. A name like `O’Brien/report.pdf` is perfectly plausible. Splitting at every such
character would introduce another problem while fixing this one.

#### What the user would still run into

A literal punctuation mark in an address or file name can look identical to punctuation in the surrounding sentence. An
ellipsis might also mean the program shortened an address before printing it. Farhelm cannot recover omitted text or
always infer the writer's intent. It should preserve explicit link destinations when the program supplies them.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

In English replies, documentation, and truncated terminal output, agents and tools routinely print curly quotes
(`“https://example.com”`, `‘src/main.rs’`) and ellipses (`https://example.com/docs…`). Clicking those opens a broken URL
with `”` or `…` attached, or leaves the file path unclickable. In Chinese or Japanese replies, `（src/main.rs）`,
`「src/main.rs」`, and `src/main.rs：修改` still fail right after this update fixed closing brackets and full
stops—leaving the fix visibly half-finished in a way no user could guess.

#### Decision

Plan a small follow-up (which can be bundled with Q1 and Q2) so curly quotes, ellipses, full-width opening brackets, and
full-width `！`, `？`, `：`, and `；` cleanly delimit printed web addresses and file paths in both terminals and chat.

#### Why

Curly quotes and ellipses hit English users constantly, and leaving opening full-width brackets and `：` broken after
fixing closing brackets and ASCII `:` creates arbitrary inconsistencies. All three share the same small character lists
in `links.rs` and `paths.rs` (plus `R-N67K8` and `R-D3RVW`), and `R-E1B0S` already states that quotes and brackets
delimit paths without limiting them to ASCII. Trimming `’` only at the end of a path or URL preserves typographic
apostrophes inside filenames while fixing quoted links.

#### What the user would still run into

- A file name or unescaped address that literally contains one of these marks is cut there. Necessary tradeoff of
  plain-text delimiting, matching what is already accepted for ASCII brackets and closing CJK marks.
- Less common non-ASCII punctuation glued directly to a link without spaces (such as guillemets `«»` or an em-dash `—`)
  can still attach unless Unicode quote and bracket classes (as `link_claims/scan.rs` already uses) are adopted instead
  of an explicit list. Avoidable by matching those Unicode classes; small for typical output.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I double-click a link out of habit, as I would on a desktop icon. In a terminal I get one page. In the agent's chat I
get two tabs, or a second copy of a file in Downloads. It's a small annoyance, but it looks sloppy, and I'd expect both
places to behave alike.

#### Decision

A double-click on a link in the chat should act once, exactly as in a terminal. Remove the sentence in the written rules
that makes chat an exception.

#### Why

The maintainer already decided this. On stray clicks they wrote that the principle is "clearly correct", and that the
only reason not to fix one is tiny consequences combined with a ton of complexity. The consequences here are small, but
so is the fix. They also chose to fix the same fault in terminals.

I checked the chat code. It never learns whether a click is the second of a pair, and it opens the address on each
release. The terminal's approach carries over, including its one special case: a second click must not wipe out the
explanation of a refused click. The exception in the rules describes what the code did and gives no reason for it.
Triage would add a step without adding a question.

#### What the user would still run into

- Two slower clicks still open the link twice. This is necessary, because they look deliberate.
- Double-clicking an address just to select it still opens it once. Avoiding that means delaying every link click or
  adding another way to copy an address. It's a separate item in the review queue, and small because an extra page is
  easily closed.

#### Doubts

The second saved copy depends on the file's preview reappearing between the two clicks. I confirmed the two browser tabs
only by reading the code.

Option: C Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I double-click a report in an agent's reply because that's how I open files elsewhere. Two copies appear in Downloads. I
try a documentation link and get two browser tabs. In the terminal beside that conversation, the same gesture works
once.

I'd want one action everywhere.

#### Decision

Only the first click of a double- or triple-click should open, download or copy a chat link. Keep an explanation visible
when Farhelm refuses the action.

#### Why

Changing how an agent is connected shouldn't change what constitutes one gesture. There's no useful reason for a
double-click to create two copies of a file.

The chat handler receives the click count at the row and loses it before deciding whether to act on the link. The
terminal already makes this distinction. Carry it through chat's link handling, including tunnel requests and modified
clicks, without interfering with selection or expanding a shortened path.

Two ordinary browser opens follow directly from the code. A second file transfer also requires the preview to have
returned in time. That qualification doesn't change the decision.

The written exception should go. It records an implementation difference, and the maintainer has already agreed that
accidental repeat clicks should be ignored.

#### What the user would still run into

Someone deliberately trying to open two copies very quickly will get one if the system classifies the clicks as a
double-click. Conversely, a sufficiently slow accidental second click still counts. Farhelm cannot distinguish those
intentions from the gestures alone.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I am reading a directly integrated agent's reply in chat and accidentally double-click a web link or file path—or
double-click out of habit. Farhelm opens two browser tabs or downloads the file twice with a numbered duplicate in
Downloads. Right next to it in a terminal tab, the exact same double-click opens or downloads once. There is no reason
chat links should behave worse than terminal links.

#### Decision

Plan a small follow-up so double- or triple-clicking a link in a directly integrated agent's chat acts only once—while
keeping repeat clicks on a held-back refused link showing its explanation—and remove the chat-only exception from the
link rules.

#### Why

Users expect identical click behavior across Farhelm's surfaces, and this matches the 2026-12-24 stray-input principle.
The fix is tiny and low-risk: `crates/gui/farhelm-gui/src/direct_agent/view.rs` already has `event.click_count` at its
single `view.links.pressed(...)` call site. Passing the click count into `TranscriptLinks::pressed` and ignoring repeat
clicks on release except on held-back refusals mirrors `AttachedTerminal::link_released` in a few dozen lines and
removes the awkward `R-M5XPE` exception to `R-Z6HX9`. It also pairs cleanly with Q6.

#### What the user would still run into

- Two clicks slower than the system double-click interval still open two tabs or save the file twice. Necessary: Farhelm
  cannot distinguish slow accidental double-clicks from two deliberate clicks.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

An agent lists several very long file paths in a narrow window, each broken over two lines. I hover one to download it
and nothing happens. I'd be mildly disappointed, then ask the agent for the file or copy the path in two pieces. I
wouldn't see this often: bulleted lists and paths starting with `~/` aren't affected, and neither is output that the
terminal itself wraps.

#### Decision

Leave it in the review queue for ordinary triage. Nothing needs scheduling from this review.

#### Why

A convenience is missing in an uncommon layout. Nothing wrong opens and nothing is lost. This plan didn't cause it, and
it's already written down with a possible fix.

The fix needs more thought than the others here. Farhelm must decide which line belongs to which, and the obvious hint,
a line ending in a file extension followed by one starting with `/`, can also occur in the middle of a real path. The
host check would stop a wrong file from being offered, but a wrong guess could remove links that work today. That is a
reason to weigh it beside the other missing-path cases in the queue, such as paths with line ranges or brackets, which
people probably meet more often.

I wouldn't close it for good, because a cheap and safe rule may exist.

#### What the user would still run into

- Several long paths, each broken over two lines by the program, aren't links. Nothing fundamental requires this.
  Removing it takes a rule for recognizing where one path ends. A typical user would rarely meet it and has easy ways
  around it.

#### Doubts

I don't know how often agents print unbulleted absolute paths this long.

Option: B Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

An agent lists several reports with long paths, each broken over two lines, and none can be clicked. I'd find it odd and
ask for the file another way. It takes a narrow window, an unbulleted list and a program that breaks lines itself, so
I'd rarely see it.

#### Decision

Leave it in the review queue for ordinary triage. Add the narrow rule from last round to the item, so whoever triages it
can weigh a cheap fix.

#### Why

Nothing wrong opens and nothing is lost. This plan didn't cause it, and nobody knows how often it happens. Links that
open a wrong address deserve the attention first.

I still think the narrow rule is sound. C's objection about folders such as `github.com` applies to using it everywhere.
I'd use it only where Farhelm currently joins nothing, so it can't take away a joined link that works. That makes the
item easier to decide later, but it isn't a reason to hurry.

#### What the user would still run into

- Several long paths, each broken over two lines by the program, can't be clicked. Nothing fundamental requires this.
  The narrow rule would cover paths with file extensions, and the rest would need more checks with the host. A typical
  user would rarely meet it, and can ask for the file or copy the path.

#### Doubts

If current agents often print such lists, it should move up.

#### What changed

I moved back to B. My case for acting now rested on the fix being cheap, not on users needing it. B's point about
priorities is right: this matters less than links that silently open the wrong place.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I ask an agent where it put several generated reports. It prints their absolute paths, each spilling onto a second line
in my narrow terminal. None is clickable. Asking for just one report makes that same path work.

This is particularly annoying with remote files. Copying a long path across a line break and finding another way to
fetch the file defeats much of the convenience of the link.

#### Decision

Investigate supporting consecutive two-line paths. Offer a joined path when the surrounding text and the host's file
checks establish a credible, unambiguous result.

#### Why

Listing several outputs together is ordinary work. A second output shouldn't disable the first one's link.

The important distinction is that ordinary terminal wrapping already works. This problem requires a program to insert
its own line breaks, with the end of one path looking like it could continue into the next.

There is useful evidence beyond the appearance of the text. Farhelm can check whether a proposed neighboring pair names
a readable file, as it already does for an isolated pair. I'd investigate bounded checks around the hovered row, keeping
the full destination preview and requiring consistent results from either half. Counting rows in pairs or treating a
file extension as proof of an ending would be unreliable.

#### What the user would still run into

Two different joins can both name real files. Without information about the program's intended breaks, Farhelm cannot
always choose correctly. Leave genuinely ambiguous joins alone. Extra checks could also delay a hover on a remote host.
Checking alternatives concurrently could reduce that delay at the cost of more requests.

#### Doubts

I don't know how often real output satisfies all the conditions for this failure. If resolving it requires tracking an
entire changing list across redraws, ordinary triage would be preferable.

Option: C Confidence: unsure Limits: small

### Q5: B, final answer

#### As the user

An agent lists several generated reports in a narrow terminal. Each absolute path takes two lines, and none is
clickable. Asking for one report at a time makes its path work. I'd find that inconvenient, especially with files on a
remote host.

#### Decision

Keep the finding in ordinary triage. Don't schedule the proposed extension-based rule from this review.

#### Why

Member A's restriction to ambiguous chains protects existing isolated joins. It doesn't establish that every link
currently available within a chain remains available.

Farhelm still considers each row's own path when it refuses a chain. A newly guessed join takes precedence over those
individual candidates. If the guessed path happens to exist, the host confirms its existence without establishing that
the program printed it as one path. Even an unsuccessful guess adds a host round trip before the ordinary path appears.

A directory ending in `github.com` or `conf.d` remains a plausible false boundary. The narrower rule reduces the scope
of that problem without resolving it.

I'd keep the proposal with the finding. It is worth considering if triage establishes that agents regularly produce this
layout.

#### What the user would still run into

Consecutive paths broken by the program can remain unclickable. Ordinary terminal wrapping, bulleted lists and paths
beginning with `~/` avoid the particular ambiguity. A better boundary rule or additional host checks could recover more
cases. The narrow circumstances and availability of copying make this a small limitation.

#### Doubts

None about retaining the finding for triage.

#### What changed

Member A improved the proposal by protecting isolated pairs. I remain with B because the existing chain behavior also
preserves individual path candidates, which the proposed rule can displace.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Normal commands (`find`, `rg`, `git status`, compilers) let the terminal soft-wrap long lines, and soft-wrapped paths
already link cleanly across any number of consecutive rows. Bulleted lists, `~/` paths, isolated two-line broken paths,
and consecutive single-line paths also all work. Only when a full-screen TUI emits its own hard line breaks on an
unbulleted consecutive list of long paths that each wrap across two rows do those paths stop being clickable, requiring
me to copy the path by hand.

#### Decision

Leave consecutive hard-broken two-line file paths unlinked for good and close the queue item, keeping hard-break path
joining limited to isolated pairs of rows.

#### Why

The case is narrow and low-consequence: no wrong file is ever opened, and the user can still copy the path or widen the
pane. Fixing multi-row chains reliably is much harder than an isolated pair: simple syntax guesses (such as refusing to
join when the upper row ends in a file extension and the next starts with `/`) break real cuts through dotted
directories like `github.com/org/...` or `conf.d/...` and miss relative paths, while asking the host to disambiguate
overlapping candidate pairings across four or more rows adds subtle multi-round-trip hover state to a deliberately
conservative exception (`R-1TGWM`).

#### What the user would still run into

- An unbulleted list of consecutive long paths hard-wrapped into two lines each by a TUI is not clickable. Avoidable by
  probing candidate multi-row pairings against the host (which adds hover-state complexity and extra round trips) or by
  fragile syntax heuristics that risk regressions on dotted directories; small because normal terminal wrapping,
  bulleted lists, and `~/` paths already work and the fallback is copying the path.

#### Doubts

If a popular agent TUI routinely prints unbulleted consecutive hard-wrapped two-line path lists in narrow panes, users
would encounter this more often than expected.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

Normal commands (`find`, `rg`, `git status`, compilers) let the terminal soft-wrap long lines, and soft-wrapped paths
already link across any number of rows. Bulleted lists, `~/` paths, isolated two-line broken paths, and consecutive
single-line paths also work. Only when a full-screen TUI emits its own hard line breaks on an unbulleted consecutive
list of long paths that each take two lines do those paths stop being clickable, requiring me to copy them by hand.

#### Decision

Leave this finding in the review queue for ordinary triage rather than closing it permanently or adding a narrow
heuristic from this review.

#### Why

Both Member A's narrow heuristic and Member B's earlier host-probing idea run into real limits for a pre-existing edge
case whose frequency we haven't verified. Member A's chain-only rule (splitting where a line ends in a file extension
before `/`) misses relative paths like `crates/...` or `src/...`—the paths coding agents print most—and extensionless
files. More subtly, restricting the split to chains in `crates/gui/farhelm-grid-model/src/paths.rs` (`path_links`) means
deciding whether `cuts[0]` or `cuts[2]` belongs to a chain depends on rows outside the current four-row window
(`line - 2..=line + 1`); without widening that neighborhood and `CellText::link`'s evidence range, adjacent rows can
disagree on whether a boundary was split.

Leaving the item in ordinary triage costs nothing now, avoids rushing a fragile partial rule, and lets triage weigh it
beside other queued missing-path findings.

#### What the user would still run into

- Consecutive unbulleted long paths hard-wrapped into two lines each by a TUI are not clickable. Avoidable with wider
  multi-row chain disambiguation or a carefully scoped path-ending rule; small because normal terminal wrapping,
  bulleted lists, and `~/` paths already work, nothing wrong opens, and copying remains available.

#### Doubts

I do not know how often real agent TUIs print unbulleted consecutive hard-wrapped two-line path lists in narrow panes.

#### What changed

Held Option B (`confident`, `Limits: small`). Member A's chain-only heuristic avoids breaking isolated dotted-directory
cuts, but it still misses relative paths and extensionless files and introduces neighborhood-symmetry subtlety in
`path_links` for an unverified edge case, so ordinary triage remains the right home.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

A tunnel fails and a red notice appears over my terminal. I double-click Dismiss. The notice goes away, but the second
click lands on whatever was behind it: it selects and copies a word, presses something in the running program, or opens
a link I never saw. I'd wonder what I had just done.

#### Decision

Dismissing the failed-tunnel notice should never do anything else, however fast I click. This should hold in terminals,
in the chat, and for the same notice inside the list of open tunnels.

#### Why

The maintainer's view on stray clicks is that they get fixed unless the effect is tiny and the fix very complex. Neither
applies fully here. The guard already exists for the message bar in the same spot, and both views already draw it. The
notice only has to use it.

The brief misses a third place. When the tunnel list is open, the notice is drawn inside it, above the tunnels.
Dismissing it moves the tunnels up, and each has a close button on the right, near where Dismiss was. From the code, a
second click could close a tunnel without asking, and that breaks pages I have open. The guard for the terminal doesn't
cover the list, so it needs its own small protection.

Nothing tracks this, so leaving it means forgetting it.

#### What the user would still run into

- A second click slower than a double-click still reaches what is underneath. This is necessary, because it looks
  deliberate.

#### Doubts

I read the layout of the tunnel list but didn't run it. Whether the close button lands exactly under the pointer may
depend on the length of the notice.

Option: B Confidence: confident Limits: necessary

### Q6: B, first answer

#### As the user

Opening a development server through a tunnel fails. I double-click Dismiss out of habit. The error disappears, and
another browser tab opens or the program underneath reacts to a click. I never saw what I supposedly clicked.

I would consider that a Farhelm mistake.

#### Decision

Dismiss the failed-tunnel notice once and consume the rest of that double-click in both terminal and chat views. Apply
the same principle when the notice appears inside the list of tunnels.

#### Why

The second click belongs to the notice that was on screen when I started the gesture. What happens to occupy that
position afterwards is irrelevant.

The notice blocks input while present, but Dismiss removes it without remembering the gesture. The ordinary message bar
already retains enough information to protect the newly exposed surface. Reuse that behavior, keeping Dismiss as the
control that removes the tunnel notice.

The same notice also appears above the tunnel list's controls. Check that dismissing it cannot turn a repeat click into
a request to close a tunnel. Protecting the button itself from repeats would be insufficient once it has disappeared.

The combination of a failed tunnel and a double-click is uncommon. The existing protection makes the cost low, and a
running program can give a stray mouse press consequences Farhelm can't predict.

#### What the user would still run into

A deliberate immediate click at the newly exposed position may be classified as part of the double-click and ignored. A
subsequent fresh click works. Farhelm has no reliable evidence distinguishing the two intentions.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

A remote localhost tunnel fails, placing a red notice banner with a Dismiss button over the top of my terminal or chat
view. I double-click Dismiss out of habit. The first click immediately removes the banner, and the second click hits
whatever was hidden behind it—selecting a word and overwriting my clipboard, sending a mouse click to a running terminal
program, or opening a link or toggling a section in chat. Meanwhile, double-clicking the status or refusal banner right
above it cleanly swallows both clicks.

#### Decision

Plan a small follow-up so double-clicking Dismiss on the failed-tunnel notice swallows the second click in both terminal
and chat views, keeping it from reaching the text or program underneath.

#### Why

This is a textbook case of the 2026-12-24 stray-input principle, which the maintainer endorsed unless the fix is
disproportionately complex. Here the fix is trivial: both `AttachedTerminal` and `DirectAgentView` already render
`MessagePresses::guard()` directly beneath the exact top overlay holding `tunnels::notice_line`. Arming that existing
guard when Dismiss is activated by mouse click—scoped to `notice_line` over a surface rather than inside the tunnels
popover—takes roughly fifteen lines plus tests, removes the inconsistency with the status bar right above it, and cleans
up `R-6V6DF`.

#### What the user would still run into

- A second click slower than the system double-click interval still lands on the surface underneath. Necessary: Farhelm
  cannot distinguish it from an intentional click after dismissing the banner.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q7: A, first answer

#### As the user

I'm holding Right Option and dictating when "Download failed" appears at the top. I click it away and keep talking. I'd
be upset if that threw away what I had said. I would never think of clicking a message as a way to cancel dictation.

#### Decision

Leave it as it is. Clicking the message puts it away, and my dictation goes on.

#### Why

What I said is my work, and losing it to an unrelated click would be far worse than anything this protects against. The
new behavior is better than the old one.

Clicking the terminal's text cancels dictation for a good reason: on a Mac, holding Option while dragging selects text,
so a click there suggests I wanted Option for that and not for dictation. A message can't be selected this way, so a
click on it says nothing of the kind.

The written rule names only presses on the terminal's text, so code and rule agree. There are other ways to cancel, such
as Escape. Nothing needs to change.

#### What the user would still run into

- If I hold Right Option to select text and start the drag exactly on the message, dictation isn't cancelled and may be
  sent when I let go. Farhelm could cancel once such a click turns into a drag. It's avoidable but very unlikely, since
  a message must be up and the drag must start on it, and the recording is visible on screen.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I'm holding Right Option while dictating a longer request. A download message obscures something I want to read aloud,
so I click it away. I expect to finish speaking and release the key to send my request. Losing everything I've said
would be a substantial surprise.

#### Decision

Keep recording when I dismiss the top message. Leave the existing cancellation behavior for a Right Option press
combined with a click on terminal text.

#### Why

Dismissing a message communicates no intention to discard speech. The maintainer's earlier decision about interrupted
dictation strongly favors keeping speech when the user hasn't indicated they want to throw it away.

There's a separate reason for treating the terminal text differently. Option is also used for terminal mouse gestures.
Someone starting such a gesture shouldn't accidentally dictate and submit a prompt. The message consumes that click and
starts no terminal gesture.

The written dictation rule makes this distinction already. Restoring the old behavior would reintroduce an unnecessary
way to lose a recording.

#### What the user would still run into

Someone who previously relied on clicking anywhere near the top of the terminal to cancel could dismiss the message and
then send the recording on release. The recording indicator and explicit Cancel control remain available. I doubt many
people deliberately learned to cancel by clicking a transient message.

A click just outside the message still cancels a hold. That follows from sharing the modifier with terminal gestures. A
separate dictation shortcut avoids that ambiguity.

#### Doubts

The distinction depends on the message actually taking the click. There are exceptions worth addressing separately in
Q8.

Option: A Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

On macOS, I hold Right Option to dictate a prompt into an agent terminal. While speaking, I notice a "Download failed"
or refusal message covering the top line of the terminal and click it away so I can read that line. If clicking that
status banner cancelled and discarded my active recording, I would lose what I just said for no good reason. When I
actually want to cancel a held dictation, the on-screen hint tells me to press any other key—not click a status banner.

#### Decision

Leave clicking the top message bar while holding Right Option as it is, so dismissing the banner does not cancel an
active voice dictation.

#### Why

Keeping spoken work safe from accidental discard is far more important than cancelling on banner clicks. Calling
`cancel_modifier_combo` on terminal grid presses (`R-6VHWT`) exists specifically so Option-drag (local selection) and
Option-click (cursor move) on terminal text aren't misread as a lone Right Option dictation gesture. Other overlays and
chrome—the failed-tunnel notice, recording pill, scrollbar, tabs, and the chat view—already leave dictation running when
clicked. Keeping the top message bar consistent with them preserves user speech and matches the written rule.

#### What the user would still run into

- If someone holds Right Option specifically intending to Option-drag starting on top of the solid top message bar (over
  hidden top-row text), clicking dismisses the bar without cancelling the Right Option hold, so releasing Right Option
  can start hands-free dictation or send a short clip. Avoidable by calling `cancel_modifier_combo` in `put_away`, but
  small: users do not intentionally Option-drag hidden text behind a banner, the recording indicator is visibly active,
  and cancelling there would hurt anyone who dismisses a banner while speaking.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

An agent or a login command shows a long sign-in address over three lines. The release notes say such links now open
whole, so I click it. If the program broke the lines itself, only the first line is the link, and the browser gets a
cut-off address. The sign-in page rejects it and nothing tells me why. Copying doesn't help either, because the copy
contains line breaks.

#### Decision

Plan one more follow-up: a web address that a program broke over several lines should open whole, or not open as if it
were complete. Everything else in the report is settled or tracked.

#### Why

This is the main remaining gap in what the plan set out to do. It fixed addresses that the terminal wraps, and its own
principle is that opening part of an address is worse than no link. For addresses the program wraps, Farhelm still opens
the part. File paths and programs' own hyperlinks are already joined across such breaks.

The problem is older than this plan and sits in the review queue (`program-wrapped-address-opens-truncated.md`), but the
report doesn't mention it. It deserves to go ahead of Q5, because a wrong page opens silently. It isn't trivial, since
joining must not swallow ordinary text on the next line. At the least, the release note should say which addresses it
covers.

I checked the other leftovers. The second click on a refused file link is in the TODO list, and the unrelated failing
test is recorded.

#### What the user would still run into

- Where it's unclear whether the next line continues the address, Farhelm has to show the address first or offer no
  link. This is necessary, because the screen doesn't say.

#### Doubts

I couldn't check how often today's agents print long addresses this way. Some send proper hyperlinks, which already
work. If most do, ordinary triage is enough.

Option: B Confidence: unsure Limits: necessary

### Q8: A, final answer

#### As the user

A login command prints a long sign-in address and breaks it over three lines itself. I click it, the browser gets only
the first part, and the sign-in fails without saying why. Separately, I click a message about an attached file while
holding the key to dictate, and what I had said is gone.

#### Decision

Do three things:

- Plan the fix for addresses that a program broke over several lines. They should open whole, or not open as if
  complete.
- Make a click on an attachment message leave dictation alone. A drag that starts there still cancels it.
- Correct the release note, so it promises whole links only where the terminal did the wrapping.

Leave the explanation of a refused link as it is.

#### Why

**(a) Refused-link explanation: no change.** B and C say a click on it can reach something hidden. I checked, and the
explanation lets clicks through only while the pointer stays on the same spot of the refused link. Moving to another
spot ends that. So the click lands on the link I just clicked, which is normally refused again. The written rules state
this on purpose. Changing it means new behavior around approval cards for very little gain.

**(b) Broken addresses: plan it now.** C is right that it's older and harder. But it silently opens a wrong address,
which this plan set out to stop. Showing the joined address before opening it is a safe way out when the text is
unclear.

#### What the user would still run into

- Where it's unclear whether the next line continues an address, Farhelm must show it first or offer no link. This is
  necessary, because the screen doesn't say.
- Clicking a refused link's explanation without moving the pointer may bring it straight back. It's avoidable by letting
  it take the click when no approval card is open. It's small, because moving the pointer first makes the click work.

#### Doubts

I couldn't find out how often current agents break long addresses themselves. If they rarely do, C's choice of ordinary
triage is better for (b).

#### What changed

I looked again at (a) because both others want it, and the code supports leaving it. I now count its one visible effect
as a small limit. On (b) I haven't moved.

Option: B Confidence: unsure Limits: small

### Q8: B, first answer

#### As the user

A file link near the top of my terminal refuses to download. An explanation appears under my pointer. I click the
explanation to dismiss it and the program underneath receives another click. If I move away first and come back, the
same-looking message behaves differently.

I'd also be upset to discover that clicking an attachment message while dictating could throw away my recording.

#### Decision

Make a visible refusal explanation protect what it covers throughout its lifetime, including while it is displayed above
an approval card. Also keep an ordinary click on an attachment message from cancelling held dictation.

#### Why

The report understates the refusal exception. `RefusalLine::draw` leaves the raised explanation transparent to presses,
including during the transition to it. Raising depends on the refused link remaining under the pointer, even without an
approval card. Both new message-click tests deliberately move away before clicking. That misses the case where the
explanation appears over the original link.

Keep the explanation readable without letting a press act through it. Preserve the ability to answer an approval once
its controls are visible.

Separately, `AttachedTerminal::press` cancels a modifier recording before checking whether the attachment strip took the
click. Defer that cancellation until the gesture actually belongs to the terminal, including a drag that starts on the
strip.

The silent second refusal already has a separate plan, `file-link-refusal-advice`, marked complete in the queue. It
needs no duplicate assignment.

#### What the user would still run into

A covered control may require dismissing the explanation first. Placing the explanation clear of the control where space
permits would reduce that inconvenience.

#### Doubts

The code establishes the input behavior. I couldn't establish how often the raised explanation overlaps an actionable
approval control.

Option: B Confidence: confident Limits: small

### Q8: B, final answer

#### As the user

A refusal explanation appears over the link I just clicked. I click the message to dismiss it and the running program
receives another click. Elsewhere, clicking an attachment message while dictating loses my recording.

A long sign-in address can also look continuous on screen while the browser receives only its first line.

#### Decision

Make refusal explanations consume clicks throughout their lifetime, including over approval cards. Preserve held
dictation on attachment-message clicks, while cancelling it when a drag begins. Qualify the release note and promote the
existing finding about addresses broken across lines by programs.

#### Why

Member A is correct that the pointer initially remains over the refused link. But clicking that link again can reach a
mouse-reporting program. The user now sees an explanation and reasonably expects to dismiss it. The existing tests move
the pointer away before clicking, missing this distinction.

Avoid raising the explanation unnecessarily. When it must appear above an approval card, protect the covered area while
leaving visible controls usable. The accepted visual overlap doesn't justify passing clicks through it.

The attachment issue risks losing speech and has a straightforward correction.

Program-broken addresses deserve a separate investigation because opening a truncated destination silently is materially
worse than withholding a file link in Q5. Ask for a conservative solution that shows the proposed destination when
continuation is uncertain. Qualify the release note immediately.

#### What the user would still run into

Until that investigation produces a fix, program-broken addresses can still open incomplete. A preview or refusal where
continuation is plausible could reduce that risk. Some breaks will remain genuinely ambiguous.

#### Doubts

I couldn't establish how often current agents emit these addresses without explicit hyperlinks.

#### What changed

I retain both click fixes and the address investigation. Member C's complexity argument favors separating the
investigation from the smaller corrections. Being queued doesn't reduce the consequence of opening the wrong address.

Option: B Confidence: confident Limits: avoidable

### Q8: C, first answer

#### As the user

Looking across everything that landed—CJK boundaries, parentheses and bold links, long wrapped URLs, trailing colons,
stacked long paths, double-click and Option-click fixes, the drag-copy hint, top-message clicks, and cleared-scrollback
selections—every realistic user-facing regression or inconsistency is already raised in Q1–Q7, and the remaining
repeat-click behavior on refused file links is already planned on the roadmap.

#### Decision

No further follow-up or decision is needed beyond Q1–Q7 (Q1–Q3 fit naturally into one small link-boundary follow-up, and
Q4 and Q6 into one small double-click follow-up).

#### Why

Reviewing the plan, report, and all eight commits shows cohesive implementations and thorough automated coverage
(including the hosted macOS suite, so no manual Mac pass is warranted). Two minor technical edges observed in the code
do not merit their own follow-ups: `web_addresses` in `links.rs` can take quadratic time (~28 ms at 8 KB) on contrived
spaceless runs of hundreds of single-quoted or parenthesized URLs, while normal text, JSON (`"`), and HTML (`<`/`>`)
stay linear; and `tunnels::notice_element` uses `.occlude()`, blocking wheel scrolling over the tunnel notice unlike the
status line above it (an easy opportunistic tweak during Q6 if desired).

#### What the user would still run into

- Scrolling with the mouse wheel while the pointer sits directly on a failed-tunnel notice does not scroll the terminal
  or chat underneath. Avoidable by using `.block_mouse_except_scroll()` for the surface notice; small, because the
  banner is narrow and easy to scroll beside or dismiss.
- Contrived spaceless lines packed with hundreds of single-quoted or parenthesized URLs can briefly stutter hover
  redraws. Avoidable with a linear-time scan in `web_addresses`; small, because typical logs, JSON, and HTML break in
  linear time.
- Sessions on an older host supervisor still shift selections after clearing scrollback until that host updates.
  Avoidable by updating the host; small and expected for a host-side fix.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q8: C, final answer

#### As the user

Three issues sit right beside what landed. First, on macOS, clicking an attachment message strip at the bottom of a
terminal while holding Right Option throws away my active voice recording, even though clicking the strip does nothing
to the terminal and clicking the top message bar leaves dictation alone. Second, when a link on the top rows of a
terminal or chat is refused, the solid refusal explanation pops up right under my pointer, yet clicking it passes
straight through to the link or running program underneath—even when no approval card is open. Third, the upcoming
release notes imply that all long wrapped sign-in links now open whole, whereas links that a program itself hard-wraps
across lines still open truncated without warning.

#### Decision

Plan a small follow-up to (1) keep a plain click on the attachment message strip from cancelling held dictation while
still cancelling if the click becomes a drag, (2) stop clicks from passing through a refusal explanation over top-row
content (at minimum, do not raise it when no approval card is open, and ideally let clicks on a raised explanation
dismiss it rather than reaching covered approval controls), and (3) qualify the unreleased changelog note alongside Q1
so it clearly names terminal-wrapped addresses. Leave program-wrapped web addresses in ordinary triage rather than
scheduling a design from this review.

#### Why

All three members agree on fixing the attachment-strip dictation bug (`AttachedTerminal::press` in `attached.rs:4432`
calls `cancel_modifier_combo` before checking `attachments.covers(event.position)`; moving it to `grid_press` is a
one-line fix that prevents losing dictated speech) and on qualifying `releasing/changelog.d/long-wrapped-addresses.md`.

On `RefusalLine`, Member A's objection misses what happens on row 0: for a file link under mouse reporting (`R-AKPGS`),
the pointer-transparent refusal sends the click straight to the running program; for a web link, clicking the solid
banner re-refuses instead of dismissing it—even when no approval card exists (`attached.rs:3755` raises
unconditionally). Raising only when an approval card is present fixes the common case without changing `R-FQ0R9`, and
letting clicks on a raised explanation dismiss it rather than hitting covered approval buttons (`R-FV5SS`) is safer
still.

On `program-wrapped-address-opens-truncated.md`, I disagree with promoting it now: it is pre-existing, already queued as
`high`, unverified against how current agents emit long URLs (CLI tools soft-wrap; Codex emits OSC 8 hyperlinks;
box-drawn tables are tracked in `TODO.md`), and joining plain printed URLs across hard breaks without swallowing
next-line prose is a substantial design problem of its own. However, because silent URL truncation in TUI-wrapped output
cannot be dismissed as rare without verifying current agents, leaving it in triage is an avoidable limit worth surfacing
to the maintainer.

#### What the user would still run into

- Long plain-text web addresses hard-wrapped by a program itself still open only their first line silently until
  triaged. Avoidable with a dedicated multi-row URL join and preview design; flagged `avoidable` because we have not
  verified how often current agent TUIs emit plain hard-wrapped URLs and silent truncation breaks sign-in links.
- Scrolling with the mouse wheel over a failed-tunnel notice is blocked (`.occlude()` in `tunnels.rs`), unlike the
  status line above it (avoidable opportunistically in Q6; small). Contrived spaceless runs of hundreds of single-quoted
  or parenthesized URLs can briefly stutter hover redraws, and older host supervisors keep old cleared-scrollback
  numbering until updated (both avoidable; small).

#### Doubts

Whether to promote `program-wrapped-address-opens-truncated.md` ahead of ordinary triage depends on how often current
agent TUIs print plain (non-hyperlink) hard-wrapped URLs, which we did not verify live.

#### What changed

Held Option B (`confident`) and moved `Limits` from `small` to `avoidable`. Kept both of Member B's verified
click-handling fixes—answering Member A on `RefusalLine` by showing that top-row file links under mouse reporting pass
clicks straight to the running program even with no approval card. I still keep
`program-wrapped-address-opens-truncated.md` in ordinary triage (with the changelog note qualified), but Members A and B
convinced me not to wave off silent URL truncation as `small` without knowing how often current agents trigger it.

Option: B Confidence: confident Limits: avoidable
