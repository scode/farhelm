# Enter can launch before an agent’s higher permissions appear when Space selected it in the same frame

Reviewed commit: df8ef626f6e520d1c63f496c5f336c7334b43df1

## TLDR

A quick keyboard selection and launch can start an agent before the user sees its higher permission level.

## Details

Review launch-6/l1 at df8ef626f6e520d1c63f496c5f336c7334b43df1

Static tracing resolves the draw premise. Under crates/gui/farhelm-gui/src, components/radio_group.rs:611-629 applies
Space without calling on_enter. launcher/view/choices.rs:147-160,548-565 updates the agent without advancing
launch_revision. On GPUI's dirty draw for Enter (R-TS3VJ), :527-533 captures the new unpresented permission as shown.
:566-583 compares it with itself on reselection, so no revision change. For ordinary New with an edited folder, stable
custom list, connected host skipping the question and no pending reads,
launcher/view.rs:2081-2100,2152-2160,2184-2188,2262-2280 admits revision zero. The list guard in choices.rs:91-104
reuses the identical list per prompt.rs:1534-1539. Compare the first-agent OpenCode test with Space selecting before the
Enter key redraw. Synthesis confirms the first-pick fixture at launcher/view_tests.rs:3483-3526 has an edited folder and
focus remains on the chip. Without typed model text, view/model_field.rs:460-472 does not redirect that focus.
test_support.rs:317-346 distinguishes raw press from keys which presents first. The regression test begins with Enter,
so it exercises the revision bump but misses Space followed by raw Enter. R-WRWWN concerns background updates, whereas
this selection is a user action. Track increases when the chip changes by either input and require presentation before
submission.

Suggested bucket: highest, a higher permission launch actually goes through on a host set to skip asking. No loss of
work observed. Confidence: confirmed conditional route from source. Discovery 2 checked
vendor/gpui/src/window.rs:7254-7261. Key dispatch draws dirty state before routing to the focused chip, separately from
presentation at :4448-4462. A fresh Enter before presentation is sufficient. R-YPHS5 says to show the new mode and wait
for a fresh action. Its scope for separate selection keys is interpretive, not an unresolved execution step. Timing
frequency unmeasured.

Possible coverage: R-5NHH8 accepts early input generally but R-YT23K preserves named guards and R-YPHS5 explicitly says
after the new mode appears.
