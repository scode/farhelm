# The card for an agent's host removal no longer uses the Remove dialog's words

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent asks to remove a host, the approval card describes the removal in different words from the app's own
Remove question, although the spec promises the same words. Both texts are accurate; the user reads two descriptions of
one action.

## Details

Bucket: `other`. Wording only; both texts state the effect correctly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-agent-requests-4/f2`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/approvals/model.rs:1212`

R-H5QRN (`CONTRACT/agent-cli-launch.md:160`, detail at 650) says "A host remove card repeats the GUI remove dialog's own
words." The card's note, `crates/gui/farhelm-gui/src/approvals/model.rs:1212`, reads "Farhelm will forget this host. Its
supervisor and sessions keep running, and adding the host again reconnects to them." The dialog's EXPLANATION,
`crates/gui/farhelm-gui/src/hosts/remove.rs:114`, reads "Farhelm will remove this host from your list. Its supervisor
and sessions keep running, and you can add the host again anytime to reconnect." Commit 6add9ae0f (#5669) reworded the
dialog and left the card behind.

Tests: `approvals/model_tests.rs:1355` (`host_cards_offer_allow_or_deny_only_and_say_why`) says a remove "repeats the
GUI remove dialog's words", but line 1436 compares the note's start with a literal, and `old_notes` (line 2187) pins the
whole old text. Neither compares with the dialog's text, so both passed through the drift. The rule itself is only
`enforced_by: review`.

How to verify: read the two strings.

Fix: have the card and the dialog use one shared constant, and assert against it.

Confidence: confirmed from source.
