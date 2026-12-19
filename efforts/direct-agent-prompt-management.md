# Keep drafts safe when leaving direct-agent prompt history

Status: finished

Recalling an old prompt can displace unsent work. Every way out of history needs to settle the displaced draft exactly
once and keep any notice about a returned prompt accurate. A new editor action shouldn't have to rediscover all the
rules.

[#5686](https://github.com/scode/farhelm/pull/5686/changes) fixed losing drafts on several exits.
[#5656](https://github.com/scode/farhelm/pull/5656/changes) and
[#5685](https://github.com/scode/farhelm/pull/5685/changes) fixed stale notices in successive passes.
[#5630](https://github.com/scode/farhelm/pull/5630/changes) involved an upload finishing during a history walk. In
`crates/gui/farhelm-gui/src/direct_agent/view.rs`, `end_history_walk` saves a displaced draft, but its callers still
coordinate persistence, command identity and notices.

## Constraints

Keep the editor authoritative for text and undo. History never owns attachments. Leave focus, menu presentation, upload
I/O and stream settlement alone. Keep the GUI regression tests, especially for deferred paste, undo and what was
actually displayed. A useful extraction lets short tests exercise decisions without opening a window.

Preserve behavior except where the exits being consolidated have drifted on the very rule being shared. Correct that
drift in the same plan, with a regression test and a focused fix PR explaining which behavior is intended and why.
Respect spec and approval requirements. Report unrelated bugs separately.

## Direction and reassessment

Start with the ways a walk ends. Going past newest or losing the history under a walk should restore the draft without
adding it to history. Editing a recalled prompt keeps the edit and preserves a nonempty displaced draft once. Check what
survives of a completed command when its name stays intact. Cover Ctrl+C, send, paste and a setting command that empties
the editor, including a notice still justified by attached files.

After this step, can a caller still lose a draft or leave a stale notice by forgetting one of the operations? If notice
handling outside history still drifts, consider sharing that next. Only consider a broader draft replacement operation
once the common rules are clear. Stop if moving more state would duplicate the editor or obscure timing differences.

## Review of prompt-history-exit

[#5729](https://github.com/scode/farhelm/pull/5729/changes) put the decisions about the displaced draft and its notice
together. Exiting history can restore a command choice only if entering history saved it. The existing review finding
`trailing-history-walk-hidden-slash-drops-pick` describes losing the choice on entry when the menu runs out of room.
Leave undo, paste timing and the separate notice after agent exit alone.

Continue. Next TODO in Plan follow-ups

**Keep the agent’s `/clear` selected across prompt history.** Pick the agent’s `/clear`, hide the menu by shrinking the
available space, then go up into history and back down. Preserve the choice and test that Enter can’t silently run
Farhelm’s `/clear` and discard queued prompts. Cover the existing review item
`trailing-history-walk-hidden-slash-drops-pick`.

## Review of hidden-clear-history

[#5742](https://github.com/scode/farhelm/pull/5742/changes) keeps the highlighted command with the draft when browsing
history closes a hidden menu. Returning to the draft or reopening the pane now asks for a fresh choice on Enter instead
of silently clearing the queue. The remaining notice problem happens outside history.

Continue. Next TODO in Plan follow-ups

**Retire the returned-prompt notice when the editor disappears.** Reproduce the case where Farhelm returns a prompt to
the editor and the agent then exits. Reuse the existing rule for retiring the message that says the prompt is in the
editor. Test that information about other prompts in history stays accurate. Cover the existing review item
`trailing-closed-agent-leaves-put-back-note`.

## Review of closed-editor-notice

[#5751](https://github.com/scode/farhelm/pull/5751/changes) removes the message as soon as the editor closes. The draft
survives and the count of other prompts in history no longer suggests pressing Up while the editor is gone.

Finish here. All ways of closing the editor share that check. Farhelm can know the editor is gone before it knows which
prompts reached the agent, so those decisions need to stay separate. A warning that names a rejected prompt or one taken
back from the queue can still suggest Up after closure.
