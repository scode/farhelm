# "Not saved: another change was already saving" stays after Discard

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Press Save on the ntfy, Tensorlake key or checkout settings while another setting is still saving. Farhelm says "Not
saved: another change was already saving. Try again." Press Discard instead. The edit is thrown away, but the message
stays, telling the user to retry something that no longer exists.

## Details

Bucket: `other`. A stale message; the stored settings are right and nothing is lost.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `discard-keeps-failed-save-error.md` and its fix in the plan `settings-pages-keep-edits` clear this line for the file
  types and voice preamble forms only.
- `discard-revives-saved-line.md` is about the "saved" line in the same forms. Its fix resets only that.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/settings/ntfy.rs:867`, `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:457`
and `crates/gui/farhelm-gui/src/settings/checkout_field.rs:432` (`discard` in each)

Each form remembers a Save that could not start in its `refused` field and draws the line from it
(`settings/refused.rs:37`). The three `discard` functions reset the draft and leave `refused` set. The line then stays
until a save from that form starts, or Settings closes.

The checkout form is also used in a host's own settings, where the same applies.

In ntfy, `save_refused` (`ntfy.rs:852`) reads the same field, so a stale refusal can also affect which part of the page
is scrolled into view when a close is held up.

What the rules say: no rule covers this line after Discard. R-EV4ZQ keeps outcome lines across page switches, which is
not the same as after Discard. R-8YPQ2 keeps the helm's reason for refusing a checkout save, but here nothing was sent
to the helm.

Verify: extend the test in `settings/tests.rs` that checks the busy line on these forms (around `:6504`): after the line
appears, press Discard and check that it is gone.

Fix: clear `refused` in the three `discard` functions.

Confidence: confirmed from source. The other save has to be out when Save is pressed, which is normally a very short
time. Not executed.

Possible cover: none found.
