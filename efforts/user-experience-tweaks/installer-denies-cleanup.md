# The Mac installer can say nothing changed after it cleaned up an interrupted install

Use “nothing was installed” in the three refusal messages and matching updater log after cleanup or restoration. The
earlier refusal before cleanup can still say nothing changed.

See `crates/farhelm-supervisor/src/installation/install.rs`. From plan `rules-hosts-and-app`.
