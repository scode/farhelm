# Turning on folder trust from the hint removes the hint but leaves the question waiting

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Codex asks whether to trust the folder. Farhelm's note above the terminal says "Farhelm can answer it" and has a
Settings button. The user turns the setting on and closes Settings. The note is gone, which looks like success, but the
agent is still waiting at the same question. The setting applies only to sessions started later, and neither the note
nor the setting says that this question must be answered by hand. A plain Restart asks again, because it keeps the
session's saved choice.

## Details

The words are in `band_words` (`crates/gui/farhelm-gui/src/settings/agent_trust.rs:350-388`). The notes for Claude,
Codex and Muse say that Farhelm can answer "it"; only Antigravity's says "when starting sessions". The note is drawn
only while trust reads as off (`crates/gui/farhelm-gui/src/session_pane/trust_band.rs:91-97`), so it goes away as soon
as the switch is on. The switch's help, `TRUST_LAUNCHES` (`crates/gui/farhelm-gui/src/settings/agent_trust.rs:63-68`),
lists the launches it covers and says that plain Restart keeps the saved choice. It does not mention a question already
on screen.

A fix says "for new sessions" in the three notes and adds one sentence to the help: a question already on screen still
needs an answer in the terminal.

Confidence: confirmed from source.

Suggested bucket: `other`. A look at the terminal resolves it.

Possible cover: `R-45MFK` and `R-AB9VF` specify when the note shows and `R-ZASES` what the help must keep. None covers
the question already on screen.

This came from the whole-product user-experience review. It was read in source, not run.

Keeping a short line up while the question is still on screen would help as well. A user who walks away after turning
the setting on finds later that no work was done. R-1SNM2 also specifies the hint and does not accept this
misunderstanding.
