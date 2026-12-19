# Keep drafts safe when leaving direct-agent prompt history

Status: open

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
