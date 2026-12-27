# A stopped stream can keep a live Thinking heading beside Not connected

Reviewed commit: b359d2984b8e09a5a88ee5123555a6b15c63d660

## TLDR

If the session disconnects during a thought, the last work row can indefinitely tell the reader the agent is still
thinking.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-2/l6` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:3713`.

Source trace confirms the lead. In crates/gui/farhelm-gui/src/direct_agent/, view.rs:3709-3747 clears live on a stalled
detach and :8358 shows Not connected. transcript/work.rs:355-359,120-133 derives Thinking from the retained turn,
thinking flag and transcript.rs:2325-2331, which only covers exit and failed/lost phase. view.rs:7211 renders that
summary unconditionally. Trace tests.rs:29441-29471 with a thought instead of a read and check the heading too. Gate
live wording on stream liveness and refresh the heading, accessible name and copy together when disconnected.

Suggested bucket: other, conflicting status, the disconnect is still visible.

Confidence: confirmed from source for stopped streams.

Possible cover: R-P2FZ3 says no current activity claim across missing output. R-F20D9 distinguishes Thinking from
Thinking details.

Proposed drop: none
