# The card for a host that another Farhelm manages writes "farhelm" in lower case

Reviewed commit: de3e6e37b5f536e8241459c145839a2741a4f17a

## TLDR

When another Farhelm manages a session's host, the card in place of the terminal is headed "Session unavailable — host
managed by another farhelm". The product's name should be capitalized, as it is in the sidebar and in Hosts.

## Details

Bucket: `other`. Cosmetic.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source reading only;
not reproduced.

Coverage check when recorded: not covered.

- A gap in the tests let this through. The plan `tests-gui-sessions` closed it and pinned the lower-case name, so a fix
  changes that line of the test too.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/session_pane/unavailable.rs:205` (`Notice::heading`)

`heading` puts the whole cause through `to_ascii_lowercase` so that it continues the sentence. For this state `cause`
(`crates/gui/farhelm-gui/src/session_list/status.rs:528`) returns "Host managed by another Farhelm". It is the only
cause there that contains a name.

What the rules say: no rule was found about this.

Verify: in `session_pane/unavailable_tests.rs`, build a notice for a host in `HostStateView::OwnedElsewhere` and compare
its heading. `the_card_words_the_remaining_host_states` there pins the lower-case name, with a comment that says so.

Fix: lower only the cause's first letter. The other causes have no capital after it, and neither do the card's own two
("Suspended", "Starting environment").

Confidence: confirmed from source.

Possible cover: none found.

## Follow-up

Lowercase only the initial letter of the reason. Expect “Session unavailable — host managed by another Farhelm” in
`session_pane/unavailable_tests.rs` and retire this finding with that change.
