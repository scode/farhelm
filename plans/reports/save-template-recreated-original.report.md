### What this was about

Someone could delete a template you were editing and create another with the same name. Saving your draft under a
different name could then remove the replacement and move its shortcuts. You chose to keep the draft as a new template
as soon as Farhelm sees the deletion.

### Things you should know

The editor keeps the text and shows “New template” and “Unsaved changes”, including to screen readers. Delete and
Duplicate disappear. An old confirmation cannot delete the replacement. Both Save buttons require a free name. If the
old name is taken again or a historical name such as `web/api` is invalid for a new template, the field warns without
moving focus. Losing the connection alone leaves the draft attached.

An update during a write can be the editor's own rename. The editor remembers the disappearance through a refusal. On
success it checks the saved name again before acting on a pending request to leave.

### Open questions and possible follow-ups

No decision needed. This protects deletions the editor sees. A name alone cannot identify a replacement if deletion and
recreation happen between catalog updates, or if the newly saved name is already reused by the time the successful reply
arrives. If another writer takes the free name after the check but before the save, the draft can overwrite their
template. The last save wins. The plan kept the existing server behavior and added no reservation or template identity.

### PRs

- [#7254](https://github.com/scode/farhelm/pull/7254/changes) keeps the draft separate from a replacement template.

### Checks run, reused and skipped

Ran `cargo nextest run -p farhelm-gui --lib -E 'test(/^templates::/)'` through the test recorder, narrowing the filter
to the two failures for the focused retry.

The first suite run (`0859c023-e256-4ef6-928e-a87dc89f055f`) exposed two stale test assumptions about a refused rename
and when Delete was visible. Both passed on focused retry (`8f73d543-9091-4b30-a159-170e5b582859`), then all 537
template tests passed (`ea4cd260-cd7c-4d6d-be31-1348a4878a78`). The final suite passed all 538 after adding the focused
historical-name case (run `66e334d7-9224-41e4-bea7-ad2514f1344b`, same tree as the PR). No earlier runtime pass
substituted for the final suite. Broader suites were skipped because only the Templates editor changed.

Strict Clippy failed on existing large enum variants in the protocol and chat UI, and unnecessary clones in unrelated UI
tests. Those files are unchanged. GUI Clippy passed without dependencies allowing those two lints. Formatting, spec,
agent instruction, changelog and test-delay checks passed with existing warnings. The archive has unrelated formatting
differences, so only its appended entry was checked separately.

### Review gate

Opus review led to the test corrections and clearer comments. The spec review caught the missing name warning and screen
reader labels, and clarified how a successful rename differs from an external deletion. The follow-up review verified
the corrections at `df5b5174`. The warning tests check the condition and focus, with the border wiring checked by
inspection. The user-facing text review was clean.
