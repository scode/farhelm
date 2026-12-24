# One failed settings read removes the folder-trust hint for the rest of the question

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the background check of an agent's folder-trust setting fails once, the hint above the terminal disappears, or never
appears, and does not come back while the same question stays on screen, although the setting is still off. Turning the
setting off from elsewhere while the hint is away is not noticed either.

## Details

Bucket: `other`. A missing informational hint; the user can still answer the question.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The 'Rare, self-correcting glitches' filter is close, but a failed read is not a narrow
window and the hint stays away for as long as the question is up. The decision of 2026-11-16 in the module docs (tick
only while the band shows) covers the interval, not a failed read.

Location: `crates/gui/farhelm-gui/src/session_pane/trust_band.rs:267`.

read() stores `known.trust = answer.ok()` (crates/gui/farhelm-gui/src/session_pane/trust_band.rs:258-275), so a refusal
makes trust unknown and Facts::shows false. The pane then calls tick_while(trust.is_some()) (session_pane.rs:1085-1088),
which drops the 30-second clock as soon as the band is not drawn. Nothing else re-reads: follow() reads only when
(session, agent) changes, and the remaining triggers are a Settings close and Don't show again. So a failed first read
is never retried for that question, and a failed tick read ends the retries. R-FPC4P correctly forbids treating the
failure as off, but it does not say the check stops; R-45MFK says the band appears while the question is visible, the
setting is off and the hint is not dismissed; R-436ME says a trust-setting change made elsewhere updates the band live,
which cannot happen for on-to-off while the band is away. The test a_tick_reads_trust_again_while_the_band_shows
(crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs) pins that no read is sent while the band is away, but only
after an answer of on.

Verify by source: open at a question, refuse the first read, advance the clock.

Fix: hold the clock while the open session is at an eligible, undismissed question whose trust is unknown (or is not
dismissed or hidden at all), rather than only while the band is drawn.

Confidence: confirmed from source; how often the local helm refuses this read was not established.

Possible cover: the 2026-11-16 decision quoted in the module docs (tick only while the band shows, so a hidden band
costs no reads) covers the interval, not the failed-read case.
