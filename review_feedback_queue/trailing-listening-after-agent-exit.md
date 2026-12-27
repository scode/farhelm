# Dictation keeps listening after the session list reports the agent exited, until terminal output catches up

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

With hands-free dictation running, Farhelm can add speech to the saved take after it knows the agent has ended.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/l12` at `crates/gui/farhelm-gui/src/voice/controller.rs:1049-1057`.

R-2P4J5 requires closing the microphone at once on agent exit. Trace a current Exited row with a retained terminal while
the grid still has output to process. crates/farhelm-supervisor/src/service/handlers.rs:1262-1275 retains that stream,
and crates/farhelm-helm-client/CONTRACT.md:112-116 makes the UI stream independent. Under crates/gui/farhelm-gui/src,
session_pane/card.rs:99-107 leaves the set mounted, so session_pane.rs:593-615 does not signal agent end. The store
observer at voice/controller.rs:1049-1057 ignores Exited, even though :132 treats it as ended. Until
terminal/attached.rs:1174-1181 sees exit, controller.rs:1160-1166,860-867 can keep appending microphone samples. Check a
fresh Exited row followed by a sample callback before terminal exit, without pressing Send. Stop and keep on confirmed
end of the current run through either channel, distinguishing stale rows during restart.

Suggested bucket: other, unwanted extra audio and late microphone shutdown. No automatic submission assumed.

Confidence: confirmed by source for that ordering. Delay not measured.

Possible cover: speech-3/l15 shares the ordering but concerns delivery after Send. An admission or delivery check alone
would leave an already listening capture active.

Proposed drop: none
