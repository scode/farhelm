# Two installer rules disagree on when a killed run's leftovers are cleared

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Two written rules give different orders for an update's first steps. No user harm was found, but a maintainer following
the wrong one could move the recovery step to a place where it no longer protects an app that a killed run had moved
aside.

## Details

Bucket: `other`. Spec and comment text; no user harm was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-1/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover: `R-7G5AM` and `R-3BARK` contradict each other.

Location: `crates/farhelm-supervisor/src/installation/INTERNALS.md:59`

R-7G5AM lists step 1 as writing the next 'installing' generation 'durably, before anything else' and step 2 as repairing
what a killed run left, naming 'its own staging and trash folders beside the app'. The module docs of `install.rs`
(lines 18-24, item 2) say the same. The code clears those folders in `remove_own_leftovers`, the first thing run() does
(`install.rs:301-304`), before inspect(), the expectation check, the floor check and the record write
(`install.rs:648`). R-3BARK (`SHARED/updater-installer.md`) describes that order: 'existing locked recovery of an
interrupted run's leftovers still happens before inspection'. The comment in update() (`install.rs:652-654`) agrees with
the code too. The code's order is the needed one: an app moved aside must be back before the run decides what is there.
As a side effect, a run that then reports `STATE_CHANGED`, 'nothing was changed', may already have deleted leftovers or
put an app back.

Verify: compare the two rules with run().

Fix: in R-7G5AM and the module docs, take the folders beside the app out of step 2 and state that their recovery
precedes inspection.

Reviewer's suggested bucket: other, spec and comment text. Confidence: confirmed.
