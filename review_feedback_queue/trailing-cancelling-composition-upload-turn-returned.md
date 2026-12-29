# Cancelling composition after an upload can turn a returned /clear message into Farhelm’s clear and lose undelivered prompts

Reviewed commit: 9d0cfc453dca762633fb11d8272d77176bdf6f92

## TLDR

A file upload finishing while the user composes text after a returned /clear message can make Enter start a new
conversation after the user cancels composition. That can erase other undelivered prompts.

## Details

Review composer-1/l4 at 9d0cfc453dca762633fb11d8272d77176bdf6f92

Revised after confirming Linux cancellation and history removal in source. Paths below relative to
crates/gui/farhelm-gui/src/ unless noted. direct_agent/view.rs:6772-6813 puts a returned message in an empty editor
outside a history walk. After a file offer (7204-7247), an upload arriving while the IME shows a provisional suffix
reaches 6992-7012,7086-7105. sync_draft at 6276-6296 reads provisional text and calls direct_agent/slash.rs:1038-1066,
permanently changing Message to Typed if the suffix extends the first word. direct_agent/tests.rs:13141-13170 already
covers an upload saving marked text but checks only recording offsets. Linux cancellation removes the marked range (repo
vendor/gpui_platform_linux/src/linux/wayland/window.rs:1504-1514 and x11/window.rs:1293). Even if Kit reports a change,
Typed stays Typed. With the original /clear bytes restored, view.rs:4782-4792 and slash.rs:861-875 now request a new
conversation, or the reopened menu highlights the built-in. The live idle checks at view.rs:6550-6577 permit it.
direct_agent/tests/undelivered.rs:55-124 explicitly expects even list-only entries to disappear on success. Compare the
transition with no upload, where the unchanged first word keeps Message. Preserve committed meaning and first word
separately during composition and apply only committed edits to that meaning while maintaining provisional recording
offsets. Synthesis, host confirmation: GUI direct_agent/view.rs:6701-6734 checks waiting and in-flight messages. A
settled undelivered item is neither. Under crates/farhelm-supervisor/src/direct_agent/, runtime.rs:2190-2224 checks
repeated prompt IDs only on SendPrompt. acp.rs:3013-3022,3190-3196 accepts an idle ready clear with no requests or queue
even with undelivered history. On success runtime.rs:2633-2644 moves the old list aside and resets the transcript,
3420-3428 checkpoints the new list and 2398-2402 drops the rollback copy on acknowledgement (R-BWGME). A refusal
preserves history. GUI direct_agent/view.rs:6030-6079 builds history from transcript, local drafts, outbox and held
prompts. A session opened by a fresh app can have no local copies of an earlier run’s undelivered item. Recovery check:
supervisor direct_agent/runtime/tests.rs:6224-6263 shows a held prompt crossing restart in the undelivered list even
with an empty transcript. prompts.rs:48-68 retains no message body on PromptEntry. runtime/tests.rs:1348-1387
distinguishes a recoverable pending clear from the empty saved list. GUI direct_agent/view.rs:1727-1771 skips
duplicating another viewer’s plain row and prunes copies no longer present. The loss concerns a different
never-delivered prompt, not the returned /clear itself or a prompt still available in the sender’s local history. A
notice cannot preserve a long prompt either. Supervisor direct_agent/prompts.rs:330-354 uses driver.rs:91-104, which
clips the text and adds an ellipsis. Codex also checks readiness, recovery, pending work, queue and settings in
supervisor direct_agent/codex/open.rs:213-246. A settled undelivered prompt does not block it.
CONTRACT/direct-agents.md:1221-1226 limits removal to a successful opening and keeps the chips. GUI
direct_agent/view.rs:6587-6616 leaves them in place when dispatching. The affected work is message text.

Suggested bucket: highest, a list-only undelivered prompt from an earlier attachment can lose its only recall path.
Confidence: confirmed by static source, no runtime observation.

Possible coverage: R-51AQN covers extending a word but no committed edit happened. R-QHC43 removes old history after an
intentional clear only. No explicit acceptance found.
