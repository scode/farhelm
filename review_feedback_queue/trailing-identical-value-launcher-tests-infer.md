# Identical-value launcher tests infer editability from the notice and Clear button alone

Reviewed commit: 9cace0a08e98a78c996992e9d5dabdcb766d206b

## TLDR

Tests can pass with a prompt or wrapper that looks unlocked but still rejects typing, or the reverse.

## Details

Review composer-5/f1 at 9cace0a08e98a78c996992e9d5dabdcb766d206b

In crates/gui/farhelm-gui/src, launcher/view_tests.rs:4776-4790 reads the two strings and presence of the notice and
Clear control. Launcher markup uses the draft directly (launcher/view.rs:3155), while input writability is applied
separately by launcher/view/shown_text.rs:94-107 and components/text_input.rs:900-907. A stale Kit read-only setting on
equal displayed text would not fail the assertions after permission Undo (launcher/escalation_tests.rs:205-207),
identical loads (launcher/view_tests.rs:4796-4864) or recent setup (4917-4928). The typing checks for different values
at 4360-4371 and 4753-4760 do not exercise that boundary. Check actual writability too, via the editor state or focused
typing with draft assertions in both directions.

Suggested bucket: other, limited to regression coverage. Confidence: confirmed from source, no execution.

Possible coverage: none
