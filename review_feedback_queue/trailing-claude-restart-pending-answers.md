# Live Claude Restart omits the warning for approvals and answers still awaiting confirmation

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If Restart ends the chat while Claude has yet to confirm an approval or form submission, Farhelm can show the decision
in history without telling the user its delivery was uncertain.

## Details

Review report launch-2/l12 on 181c18e1fa24a35425e53e3208daa1de0a754f12 (enables live Claude Restart)

Under crates/farhelm-supervisor/src/, direct_agent/CONTRACT.md:1736–1740 (R-2G0T3) and :2625–2627 (R-FW5K0) require a
warning when the exchange ends without confirmation. direct_agent/claude/requests.rs:227–236,263–275 resolves the
decision and retains its callback pending receipt (:297–332). With a previously confirmed conversation, let a permitted
Restart finish preflight while a viewer replies and before the adapter receipt. service/core/direct_agents.rs:4741–4769
closes and copies the old run with consent to stop. direct_agent/runtime.rs:5867–5888,6060–6065,3834–3846,3895–3905
copies history and settles prompts only. service/core/direct_agents.rs:1257–1266 adds tool endings, not receipt
warnings. Compare normal exchange termination at direct_agent/claude/runtime.rs:130–150 and claude/requests.rs:339–358.
Include a read-only projection of unconfirmed decisions in the carried warnings at close. Leave the original callbacks
intact if Restart fails.

Suggested bucket: other, missing outcome information in a narrow overlap, no established loss of the underlying work.

Confidence: confirmed from source. No runtime observation.

Possible cover: adapter-2/l7 shares the close path but covers partial assistant text only.

Proposed drop: none
