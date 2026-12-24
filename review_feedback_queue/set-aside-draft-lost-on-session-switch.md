# A draft set aside by a prompt-history walk is lost when the user switches sessions

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You are writing a long prompt, press Up to look up an older one, and send that or type over it. The half-written prompt
is now reachable only with Up. If you then open another session and come back, it is gone, with no warning.

## Details

Bucket: `highest`. A half-written prompt is lost with no other copy and no notice. It could be high, or lower, if an
unsent draft counts as unsaved form input the user can recreate in a moment.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-tests-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: R-F8PMQ says the set-aside draft goes to "the view's in-memory prompt
history (not `drafts::PromptDrafts`, matching a draft cleared with Ctrl+C)". The spec history entry of 2026-12-18
repeats it. Neither says that the draft is lost on a session switch, and neither accepts that.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:2555`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

- `HistoryExit::apply` (view.rs:1955 on) moves the set-aside text to `self.cleared`, a plain field of the view
  (view.rs:2091-2094). `end_history_walk` (4639) then calls `keep_draft`, which overwrites the per-session kept draft
  with what the editor holds now: nothing after a send, or the edited entry after an edit. So the view's list has the
  only copy.
- On a session switch, `SessionPane::park` (crates/gui/farhelm-gui/src/session_pane.rs, from about 660) keeps the view
  only if `parks_on_switch` holds (view.rs:2555-2557). That asks for a prompt in flight, a retraction, a put-back, or a
  note naming a prompt. `names_unsent_work` (2531) never looks at `cleared`, and leaving a walk posts no note. Once the
  sent prompt has settled the view is dropped, and one parked while it was in flight is dropped by the watch when it
  settles.
- The view made for the return seeds its editor from the kept draft and starts with `cleared: Vec::new()`
  (view.rs:2297). The draft never went out, so the transcript lacks it too.
- The pane already treats the same storage as worth keeping for prompts handed back: park's comment says 'the prompt
  history the note points to is the surface's own, so dropping the set would lose the prompt'.
- Routes in shipped controls: type a draft; Up; Enter, or any typed character, or running a recalled /clear, /model or
  /effort; click another session; click back.
- Tests: the walk tests in crates/gui/farhelm-gui/src/direct_agent/tests.rs
  (`sending_a_recalled_prompt_keeps_the_set_aside_draft_in_the_history`, 8233; `running_a_recalled_built_in_...`, 8274;
  `an_edit_during_a_walk_...`, 8408) check the history on the same view only. None makes the view again, though the
  neighbouring walk tests do. The first test's reason is that 'a long prompt half written, with no other copy, was
  gone'; that still happens after a switch.
- How to verify: in the test at 8233, remount after the echo and check the history.
- Fix: keep set-aside drafts with the per-session draft in `drafts::PromptDrafts` for the UI session and seed the new
  view's history from them, or count them when deciding whether to park.

Confidence: confirmed from source; not observed in a run. A draft cleared with Ctrl+C is lost the same way, but there
the user chose to clear it.

Possible cover: R-F8PMQ, R-CZFGC; HISTORY.md 2026-12-18.

The comment on the field (view.rs:2091-2094) says the list 'lives and dies with the view; only the editor's own draft is
kept for the UI session', so the lifetime is deliberate in code, but no reason is given and the loss on a session switch
is not mentioned. The parking tests read (crates/gui/farhelm-gui/src/terminal/set/tests.rs, about 6440-6700) cover
notes, sends and exits, not a set-aside draft.

Reasons to read R-F8PMQ as cover: it states where the draft goes, 'appends a non-empty set-aside draft to the view's
in-memory prompt history (not `drafts::PromptDrafts`, matching a draft cleared with Ctrl+C)'. Reasons against: the
rule's title is 'The draft outlives the view, not the UI session', it does not say that the draft is lost on a session
switch or call that accepted, and its only reason is consistency with a draft the user cleared on purpose. The spec
history entry of 2026-12-18 says the change was made because leaving a walk 'dropped the draft typed before Up for
good'.
