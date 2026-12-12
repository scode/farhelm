# Enter can send an agent command and its attachments while the screen still says to choose again

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

Enter can send a command and files while the menu still asks you to choose again.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `queue/q7`, log line 50, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1444-1475,1861-1888`

21123d0a545e5c3502fb3924dd0631ef3d02af7c source only. TLDR Enter can send an agent command and its attachments while the
screen still says to choose again. Pick the agent’s /clear with /cl, let the agent withdraw it, and press Enter for the
refusal as in tests.rs:5300-5340. A SessionMetaUpdated can re-advertise that same command before another Enter but
before paint (view.rs:991-997,1035-51,1105). slash_shown_open checks layer presence and room, then finds the row in live
transcript.meta(). selected is Some, bypassing the new stale-pick refusal, so the missing row triggers a real prompt
with any chips (view.rs:1476-1534).

R-51AQN GUI direct_agent/INTERNALS.md:280-285 says “The refusal ends when the pick is shown again or the user edits,
chooses another row or dismisses the menu.” Cache the drawn row identity and require it to match before accepting a
reappearing pick.

Check a metadata delivery and Enter in one frame. No crossing of a new trust boundary is necessary for this wrong
submission.

Bucket high.

Confidence confirmed by source.

possible_cover R-P8XKC gui direct_agent/CONTRACT.md:170-177 defers missing picks to R-51AQN. No acceptance of a
reappearance before redraw. proposed_drop false. Timing clarification: before presentation, not necessarily before draw.
vendor/gpui-pre/src/window.rs:6509-6515 draws a dirty frame before key dispatch but does not present it. GUI
prompt/CONTRACT.md:154-166 R-DT3YT/R-TS3VJ explicitly distinguish shown from drawn. direct_agent/view.rs:3635-3646
retires refusal at render; Enter can therefore act on unpresented metadata. CONTRACT/helm-connection.md:321-341 R-5NHH8
and R-XRNS6 may cover early background changes generally, but R-YT23K retains named guards and R-51AQN:283-284 requires
the pick to be shown again. proposed_drop false. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61 GUI
direct_agent/view.rs:3667-3677 removes the prior refusal at draw, :1893-1920,1465-1499 uses the live selected row,
:1512-1551 sends with chips.

R-51AQN INTERNALS.md:307-311 explicitly says “shown again”. This guard distinguishes reappearance from slash:l4 changing
a default, q10 navigating changed rows, and ready:r7 unchanged command newly admitted. No change in the identity of the
originally intended agent or proof of independent loss. Retain high. proposed_drop false.
