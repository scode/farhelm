---
kind: changed
---

New Guarded Codex sessions ask Codex to review eligible actions for you. This overrides a personal setting for manual
review and keeps the workspace sandbox in place.

Reviews can use extra model calls. Codex can still refuse or ask you, and managed policy can restrict review. Guarded
Codex sessions started before this change also get the review at their next Restart or Replace.

Context for curation: that last sentence holds once `codex-profile-launches.md` ships with this entry. Its per-session
profile carries Guarded's settings, the reviewer included, for every Guarded Codex launch, a plain Restart or Replace
of an older session included (accepted by the maintainer on 2026-12-14). In 0.47.0-rc.6 alone, plain Restart and
Replace kept the saved commands, so older sessions stayed without the review.
