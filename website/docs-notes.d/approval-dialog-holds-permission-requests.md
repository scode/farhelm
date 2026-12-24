# An open approval dialog holds back permission requests

While any of Farhelm's approval dialogs waits, whichever agent asked, a permission request in an Antigravity (Farhelm)
session takes no answer, even when the dialog doesn't overlap it. Its buttons are dimmed, and its line of keys and the
buttons' hover text say "Answer the approval above first". The answer keys go to the prompt meanwhile, so `y` types.

Answers work again 0.4 seconds after the last dialog is gone. A new request, and one the user comes back to, waits the
same 0.4 seconds. The buttons are dimmed and the line of keys is blank until then.

- Look at: R-WSGMQ in `CONTRACT/agent-cli-approvals.md`, R-N40W8 in `CONTRACT/direct-agents.md`, and R-K1HWE in
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`.
- Probably affects `using/approve-agent-requests.md`, which says that waiting for approval does not block the rest of
  the app, and perhaps the key tables in `keyboard-shortcuts.mdx` and the permission paragraph in
  `work-in-a-session.mdx`.
