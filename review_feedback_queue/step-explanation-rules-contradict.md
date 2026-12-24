# The rules contradict each other on whether live progress shows every step's explanation

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

While a host is being set up, updated or uninstalled, the hover card shows a line of explanation under ordinary steps
(for example 'Existing shared directories keep their permissions.'). One written rule requires that and two others say
those explanations never enter progress. Nobody loses anything; the risk is that a later change follows the wrong rule
and removes, or adds, text.

## Details

Bucket: `other`. A spec contradiction with a small visible effect and no harm.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/progress.rs:675`.

`CONTRACT/hosts-ui.md` R-CM77P (detail) requires the card to show 'every step with its status and explanation'.
`crates/gui/farhelm-gui/src/hosts/INTERNALS.md` R-EZSBF says 'Only this step's explanation enters live progress;
ordinary setup, Update and Uninstall explanations stay confirmation detail', and
`crates/farhelm-helm/src/tensorlake/CONTRACT.md` R-38S1R says the same in its summary, with no reasoning in its detail
section. The helm does what the two module rules forbid: `ProvisioningView::for_plan` copies step.explanation for every
step of every SSH plan (`crates/farhelm-helm/src/provisioning/http.rs:159-175`), as do progress() and
`replace_tensorlake_steps` (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:304-325`, 1494-1515); ordinary steps
do have explanations (`crates/farhelm-helm/src/provisioning/plan.rs:341-440`). In the GUI the Hosts row's list filters
to the snapshot step, but `Surface::Card` passes every explanation through (`progress.rs:664-686`). The tests pin both
sides: `the_card_shows_the_host_its_count_time_and_every_step` (`progress/card/tests.rs:193`) expects explanations on
two ordinary steps, while `the_step_list_explains_snapshot_preparation_and_no_other_step` (`hosts/tests.rs:982`) says
'Other steps' explanations belong only in the setup confirmation' and checks the row only. The helm test cited for
R-38S1R (`lazy_preparation_explains_its_wait_and_fresh_cache_skips_installation`) checks only that the snapshot
explanation is present, so it cannot fail when other explanations enter progress. Verify by reading those lines; not
observed in a running app. Fix: decide which is meant. If R-CM77P stands, reword R-38S1R and R-EZSBF to say the
restriction is on the Hosts row's list (expanded and folded), not on live progress; otherwise filter in the helm or in
`Surface::Card` and correct R-CM77P and the card test.

Confidence: confirmed from source.
