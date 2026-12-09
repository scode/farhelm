---
kind: fixed
---

When Farhelm refuses to remove a host, the refusal no longer moves keyboard focus to Cancel if you pressed a key or
clicked anywhere in the app while you waited. Focus stays where you left it, and moves to Cancel only if you did nothing
in the meantime. If what you pressed moved no focus (Escape, or a click on the dimmed background), focus stays on
Remove, so Enter sends the removal again.

Context for curation: before, the move to Cancel was skipped only when focus had ended up on another control, so a click
on the dimmed background or the question's empty space, Escape, or on the Mac a click that focused nothing still sent
focus to Cancel. The maintainer decided on 2026-12-08 that any key press or click counts as moving on here, as it does
for every other result that arrives later. Remove host is the only centered confirmation whose answer can be refused.
Niche; no highlight.
