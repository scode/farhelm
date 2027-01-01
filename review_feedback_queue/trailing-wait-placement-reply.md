# The placement test accepts an absent reply below the wait line

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

The test can pass when the reply below the prompt disappears.

## Details

See the assertion in crates/gui/farhelm-gui/src/direct_agent/tests/waits.rs:334. Unlike the prompt parts above,
places("line 1") for the following reply needs only to pass .all, true on empty results. tests.rs:17487-17497 supplies
the reply. Assert presence before comparing positions. Source only.

Suggested bucket: other, narrow test gap. Confidence: confirmed.

Possible cover: none

Introduced in 6ded7d91cbb569d51e213fc00649b588702678db.

Trailing review waiting/f2.
