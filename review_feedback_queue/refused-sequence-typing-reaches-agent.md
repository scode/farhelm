# While a launch is under way the sequence shortcut is refused silently, and what is typed next goes to the agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts a session in a new sandbox or container from a template, which can take minutes, and goes back to an
agent's terminal. To start another one they press the sequence shortcut (Cmd+X, or Ctrl+Shift+X on Linux), type "review"
and Enter, as they always do. This time the shortcut is refused because a launch is still running. Nothing says so
except that the amber bar does not appear. The word "review" and Enter go to the agent, which starts working on it as a
message. If the agent had a permission question open, the Enter alone can approve it, because "Yes" is already selected.
The same happens while a host is being set up, updated or removed.

## Details

`begin` (`crates/gui/farhelm-gui/src/templates/armed.rs:233-246`) returns without a message when
`quick_launch_available` (`crates/gui/farhelm-gui/src/launcher/entry.rs:88`) is false. That is the case while any
launcher is held for a launch or a host change is in flight. The main view still consumes the shortcut, no capture of
the keyboard is started, and focus stays in the terminal, so the following keys take their normal path. The progress
pill for a running launch does not say that template shortcuts are unavailable.

Fix: show the sequence pill in a refused state with the reason, such as "Wait for the current launch to finish", and
keep taking keys until Escape or Enter. Starting the sequence as usual and refusing at Enter would also do. Verify: hold
a create open, press the shortcut over a terminal, type a word and Enter, and check that the terminal receives nothing.

Partly planned: PR 11 of `plans/queue/launch-answers-tell-the-truth.md` brings a waiting failed launch back when a
template shortcut is pressed. It keeps "a pending launch still takes the press without effect", so this item remains.

Confidence: the routing is confirmed from source, not run. Suggested bucket: `highest`, uncertain. Unintended input can
approve a command. The captured permission screens show it: Codex opens with "1. Yes, proceed" selected and says "Press
enter to confirm" (`crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/waiting-permission.txt:38-42`), so
the Enter that ends any template name can approve, without a digit. Claude Code's opens on "1. Yes"
(`crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/waiting-permission.txt:26-31`). It needs such a
question to be open at that moment. Triage found that `high` "fits better" for a similar approval by a stray Enter, so
it may lower this one too. That finding, `history-walk-blocks-permission-arrows.md`, has since been fixed in pull
request 6171 and is no longer in the queue; its outcome is in `TRIAGE_OUTCOMES_ARCHIVE.md`.

Possible cover: R-NJ651 and R-66PF9 say that the prefix starts nothing while the launcher is busy, and R-HMNHB protects
typing only while a sequence is running. None mentions where the typing goes.

Source: the whole-product user-experience review of the commit above; source analysis only.
