# An agent command can display the same discard warning as Farhelm’s /clear while sending the draft’s files

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

Two identical clear warnings can do opposite things. One discards queued work and the other sends the draft’s files.

## Details

Recorded in `high`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `queue/q18`, log line 74, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/slash.rs:127-132,765-781,810-826`

Reviewed 21123d0a545e5c3502fb3924dd0631ef3d02af7c. TLDR The menu can show two /clear rows with the same warning and
accessible name. One discards waiting prompts and keeps the editor’s files. The other submits a prompt with those files
and leaves waiting prompts intact. Source only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61.
crates/farhelm-supervisor/src/direct_agent/acp.rs:2054-2062,2753-2767 accepts a matching command name and its free-form
description, within transcript.rs:59,76-77. GUI direct_agent/slash.rs:127-132,248-270,765-781,810-826 renders the new
warning and the agent description using the same separators, without a permanent origin label. GUI
host_text.rs:97-100,601-611,647-663 escapes and directionally isolates text but adds no origin to plain words. A
matching ordinary description therefore yields the same accessible name. Order and hover help differ
(components/option_row.rs:208-215). The rows really do different things at slash.rs:437-445 and
direct_agent/view.rs:1941-1952,1512-1551,2019-2050. No whitespace, timing or changed target needed.

R-QHC43 CONTRACT/direct-agents.md:230-236 and R-51AQN GUI direct_agent/INTERNALS.md:298-299,322-326 distinguish the
discard warning from an agent prompt.

R-569FE CONTRACT/global.md:98-102,392-411 puts agent output in scope. Prefix agent entries with a fixed origin in the
visible and accessible labels.

Check that colliding entries stay distinguishable even when truncated.

Bucket high for unintended submission or work continuing despite the displayed discard action.

Confidence confirmed for label ambiguity from source, user action contingent on picking that row. No observed vendor
behavior, cross-host disclosure or independent irreversible loss established. Files already uploaded to the session
host.

possible_cover R-51AQN requires separate rows in order and R-07RYQ CONTRACT/security.md:380-388 escaping, both
satisfied, neither addresses identical action labels. No claim of escaping failure. proposed_drop false. GUI
components/option_row.rs:179-185 gives the row that exact aria_label. Selection state changes the highlight, not the
label or origin. This is a warning ambiguity introduced by using the same format for the new destructive warning as
arbitrary advertised descriptions. No claim a user typing the exact closed-menu built-in runs the other command.
