# Refusals about `--idempotency-key` call it an "intent key" and blame "a client bug"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone repeats a create with the same `--idempotency-key` after changing its title or folder. The refusal says that
"this intent key" was already used and that a reused key is "a client bug rather than a merge". The option is not called
that anywhere, so the reader has to guess what is meant, and may take the second part for a fault in Farhelm.

## Details

The main text is `crates/farhelm-supervisor/src/service/core.rs:11044-11046`. The same term appears in `core.rs:2608`,
`2625`, `9505-9554`, `10691`, `10728`, `10813`, `11311`, `11426`, `11696`, `12487`, `12824` and `17141`, and in
`crates/farhelm-supervisor/src/service/handlers.rs:331-333` and `4261-4263`. One of them, "no compatible
managed-checkout recovery snapshot" (`core.rs:9509`), also has no next step.

Nothing rewords these on the way: the helm answers with the host's text
(`crates/farhelm-helm/src/agent_requests.rs:1026-1034`) and the command prints it. The option is `--idempotency-key`
(`crates/farhelm/src/main.rs:128-130`, `460-463`, `495-497`), and the helm's own refusals say "idempotency key"
(`agent_requests.rs:2188`, `2234`, `4430`, `4501`), so one command uses both names.

Fix: say "idempotency key" in every one of these texts, and for reuse something like "This --idempotency-key was already
used for a different request. Use a new key, or repeat the original command exactly." One end-to-end test pins "intent
key" (`crates/farhelm/tests/e2e/agent_listing_real_stack.rs:1504`); others pin only "different create request".

Suggested bucket: `other`, because only the wording is wrong, and most of the messages do name the remedy.

Confidence: confirmed from source.

Possible cover: R-H61H7 and R-E1GAQ specify the refusals, not their words.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
