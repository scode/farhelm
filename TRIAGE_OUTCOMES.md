# Triage outcomes

## trailing-cancelling-composition-upload-turn-returned.md

- Outcome: `fix code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:4930, 6416-6439, 6900-6960, 7235`,
  `slash.rs:861-876, 936, 1038-1065`, `vendor/gpui_platform_linux/src/linux/wayland/window.rs:1512-1515`, and supervisor
  `runtime.rs:2407, 2642-2644, 3426`, not run live with an IME. A file upload finishing during IME composition after a
  returned `/clear` runs `sync_draft` on provisional marked text, permanently switching `DraftKind::Message` to
  `DraftKind::Typed`, so cancelling composition and pressing Enter runs built-in `/clear` and erases host-only
  undelivered prompts. Bucket: `highest`.
- Decision: Maintainer chose "Keep returned-message meaning tied only to committed edits during composition"
  (`fix code`) on 2026-12-28.
- Completion criteria: Prevent an async upload finishing during active IME composition (`holds_marked_text`) from
  changing a returned message's (or picked command's) `DraftKind` while preserving voice-recording offset tracking
  during composition. Add a regression test covering a returned `/clear` with an upload finishing mid-composition
  followed by cancelling composition and pressing Enter.
- Execution: planned in `plans/queue/ime-cancel-upload-returned-clear.md`

## trailing-completed-replacement-clear-receive-held.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on main (`2f226eacb`) by reading
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:4415-4514, 6731`, `outbox.rs:344-351, 495-561`,
  `session_pane/unavailable.rs:365-375` (`OwnedElsewhere`), `drafts.rs:517-527`, and supervisor `runtime.rs:2642`,
  `acp.rs:3368-3405`, not run live. When another Farhelm installation takes over an SSH host mid-`/clear`, the first
  desktop window keeps its in-memory `/clear`-held prompt alive across `OwnedElsewhere`, so taking the host back later
  sees `conversation_count == N + 1` and auto-sends the old held prompt into the other installation's conversation (or
  into a conversation already worked in elsewhere). Bucket: assessed `high` (listed in `highest`).
- Decision: Maintainer chose "Return `/clear`-held messages as unsent drafts whenever another installation takes over"
  (`fix spec+code`) on 2026-12-28 (submitted 2026-12-29T05:04Z), with explicit complexity gate: "If this turns out
  significantly more complicated during implementation, the plan should simply stop, and as a follow-up item, inform
  that it was not taken because of complexity." Update `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` R-A70GF.
- Completion criteria: When a host disconnects because another installation took it over (`OwnedElsewhere`), return all
  locally held `/clear` prompts across affected sessions to each session's prompt box (or Up history if the user has
  since typed something else), while preserving normal auto-sending across ordinary network disconnects. Update R-A70GF
  and add regression tests. Complexity gate: if implementation turns out significantly more complicated than the
  expected GUI-only change (~30–50 lines), stop and report as a follow-up that it was not taken due to complexity.
- Execution: planned in `plans/queue/host-takeover-mid-clear-hold.md`
