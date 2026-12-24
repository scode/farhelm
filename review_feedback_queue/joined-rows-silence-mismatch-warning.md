# A mismatch found on one row of a link is dropped when joining the rows hides the site name

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm finds that a multi-line link names a different site, then drops the warning because, with the lines run
together, the name no longer looks like a site. The panel shown when hovering the link still names the real destination.

## Details

Bucket: `other`. A missed spoofing warning, while the hover still shows the exact target with its real host. Harm needs
a person to ignore that correct display, and R-6KVKF calls the warning 'an aid, not a guarantee'. Uncertain: a triager
who counts a missed warning as security-impacting would choose `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6P3VV ('warns only when both readings mismatch') and R-QFVNG ('the mismatch stands only
when both do') describe this result when read literally. Their stated purpose is a host or path broken over rows, and
neither accepts losing a whole address.

Location: `crates/gui/farhelm-grid-model/src/link_disclosure.rs:598`

`judge_complete` (`link_disclosure.rs:588-622`) cancels a first-reading mismatch when the all-joined reading has
`first_mismatch` None. The comment says joining can only turn a mismatch into a match, but `first_mismatch` is also None
when the joined text mentions no address at all. Rows `Sign in/` and `paypal.com`: the second segment is an address with
no letter before it, so the seam separates and paypal.com mismatches the target. Joined, `in/paypal.com` is a path (`/`
is a barrier in `host_may_start`, `scan.rs:592-627`), so there is no address and the warning is dropped. A first row
ending in `hello@` makes the joined text an email (suppressed, `scan.rs:234-279`) with the same result.

Route: one OSC 8 hyperlink left open over those two rows; a line feed keeps the link and its id (the generated id is
made once when the link is built, `vendor/alacritty_terminal/src/term/cell.rs:283-296`, and a line feed only moves the
cursor, `term/mod.rs:1906-1916`). The hover still shows the real target.

Rules: the purpose R-6P3VV states is that `a host or path a program broke over rows is judged whole`, and R-6KVKF
describes the accepted quiet case as a host that `joins into the target`. A joined reading naming nothing is neither.
Read literally, R-6P3VV and R-QFVNG say it warns only when both readings mismatch, which this code does, so the rule
text needs clarifying too.

Tests: the quiet cases in `tests/links.rs:1313-1412` all join into an address that matches, so a stricter condition
would keep them passing.

Fix: cancel only when the joined reading mentions at least one address and all of them match.

Confidence: confirmed by source reading, not executed.

Possible cover: R-6P3VV and R-QFVNG, literal wording `the mismatch stands only when both do`.
