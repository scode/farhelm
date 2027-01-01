# The copy restoration tests check the accessible label even if the visible filename disappears

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The new tests could pass even if a long failure hid the file name from sighted users.

## Details

Review report checkout-2/l3 on 2486f996058fa91c7bf2ac77f67614ae5c334b2f

R-NY7J3 cites the chat and terminal restoration tests. In crates/gui/farhelm-gui/src/, direct_agent/tests.rs:23227 and
terminal/files/tests.rs:4462-4494 check the combined name. More precisely, direct_agent/tests.rs:23370 and
terminal/files/tests.rs:595 use test_support.rs:941-945 for spoken text, but the terminal restoration assertion itself
at terminal/files/tests.rs:4493 uses hidden_line at :3898-3903, reading status.words().0 directly without rendering.
That makes the restored chat the right place for a drawn-bounds check. terminal/files/download.rs:456-472 passes that
label separately from the filename child, so omitting that child still satisfies those assertions. The chat fixture at
direct_agent/tests.rs:22614-19 also uses one path for both transfers, unlike the terminal fixture. Check distinct names
and the filename child’s rendered bounds below a long reason, within the frame, after restoration. This is a test
coverage issue only.

Suggested bucket: other, diagnostic or specification accuracy without loss of work. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
