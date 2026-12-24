# While Farhelm downloads the release for a host, its row shows zero steps done and no current step

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The first setup or update after installing a new Farhelm downloads tens of megabytes before it touches the host. On a
slow link that takes minutes, and all the user sees is a count of zero steps and a growing timer, with every step
Pending.

## Details

Bucket: `other`. The run works and a stalled download still ends after 60 seconds; only the explanation is missing. A
slow link makes the unexplained wait last minutes, so a triager could argue for `high`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-payloads-1/c4`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-helm/src/provisioning/service.rs:3867`

`execute_actions` awaits `prepare_payloads` (`service.rs:3867`) before its loop marks the first step Running (`set_step`
in the loop below it). A cold release cache makes that await the whole release download, which has no overall limit
(`crates/farhelm-helm/src/provisioning/payloads.rs:962-988`, R-AZHTV), and
`crates/farhelm-helm/src/provisioning/release_payloads.rs` reports no progress. In the window, `counts()`
(`crates/gui/farhelm-gui/src/hosts/progress.rs:356-369`) takes the current step from the first Running step, so it is
None and the inline status has no step name; the hover card lists every step as Pending with none pulsing
(`progress/card.rs:231-236`). R-0JGEP says an updating row 'shows the current step, the completed-step count and
client-measured elapsed time', R-ZCG2R says the same of setup, and R-CTVMY separates the upload 'so the user can tell
when network transfer is still underway'. This transfer has no such sign. Every new Farhelm version starts cold, since
the cache is keyed by version.

Verify: hold the archive response open in a fixture release and read the run's steps.

Fix: a run message or a step for the download.

Route: Add host, Update, Update all or an automatic update on a cold cache.

Confidence: confirmed from source, not observed.

Possible cover: none found; R-0JGEP and R-ZCG2R promise a current step without naming this phase.
