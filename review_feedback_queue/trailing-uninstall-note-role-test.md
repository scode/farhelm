# Uninstall warning test checks neither its promised note role nor that it is drawn only once

Reviewed commit: 946db4945486882d22965a23e5686c6c3003368f

## TLDR

The warning could lose its note role or be drawn twice while the test still passes.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/l12` at `crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs:354-386`.

Under crates/gui/farhelm-gui/src, hosts/uninstall/tests.rs:354-386 promises one drawing as a note. It counts spoken
matches and checks the ID, but test_support.rs:781-785 returns the label for any non-Label role. Replacing Role::Note in
hosts/setup.rs:1141 with Role::Group would pass. The painted lookup uses find, so a second unnamed drawing after the
first also passes. Assert the role directly and count matching painted texts before comparing positions. Source only,
current rendering supplies the role.

Suggested bucket: other, test precision only.

Confidence: confirmed.

Possible cover: none.

Proposed drop: none.
