# Four launcher rules are not shown to someone who changes the launcher's main file

Reviewed commit: 3c543c9d8cf879efc7266a0c6cee6e260714ee6d

## TLDR

Nobody using the app sees this. Someone changing the launcher asks a tool which rules apply to the file they touch. For
the launcher's main file it leaves out four rules that the file helps implement, so a change could break one unnoticed.

## Details

Bucket: `other`. It affects maintainers only.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Found by reading; no
broken behavior was reproduced. The tool's output was checked by running it.

Coverage check when recorded: the wider problem is covered, these four rules are not.

- `trailing-gui-split-internals-unrouted-for-parent-files.md` reports the problem for twelve other rules. Its plan,
  `plans/queue/rules-reach-their-code.md` (PR 4), moves those twelve and says that these four stay where they are, as a
  possible follow-up.
- `plans/queue/launcher-lists-stay-steady.md` only honors R-N11WK.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/gui/farhelm-gui/src/launcher/search/INTERNALS.md:9-23`

`scripts/spec-for crates/gui/farhelm-gui/src/launcher/view.rs` lists `launcher/search/CONTRACT.md`, which holds no
rules, but not `launcher/search/INTERNALS.md`. These rules are there, and `launcher/view.rs` has a part in each:

- R-RJ347, the command field in the dialog's heading: `heading_control` on the `DialogFrame` (`:3346-3347`).
- R-SSYB3, the two scrolling regions at a wide size: `split_body` (`:3364`).
- R-N11WK, what Escape, Tab and an outside click dismiss first: the dismissal hook in `show` (`:234`).
- R-GCKJP, the mark of the last applied template or setup: set in `apply_now` (`:1246`), cleared in `reset_choices`
  (`:1778`).

Fix: moving the four to `launcher/INTERNALS.md` is the small fix, but there is hardly room. They come to about 1.6 KB,
and the plan expects that file to reach 18.6 KB of its 20 KB budget. The lasting fix is to split `launcher/view.rs` so
that each part sits with its rules, or to state what the main file must keep in `launcher/search/CONTRACT.md`, which the
tool does show.

Confidence: confirmed from source and from the tool's output. The size after the plan is an estimate.

Possible cover: none beyond the plan named above, which leaves these four out on purpose.
