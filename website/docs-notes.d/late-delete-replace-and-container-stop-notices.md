# Late Delete and Replace failures in the rail bell, and unconfirmed container stops

Two user-guide pages predate changes in `deletes-finish-or-say-why` (R-068V0 in
`crates/farhelm-helm/src/notices/CONTRACT.md`, R-1E79V in `CONTRACT/notifications-notices.md`, and R-WJ1HG in
`CONTRACT/process-cleanup.md`):

- `website/src/content/docs/docs/using/session-list.mdx`:
  - Under "When a row shows a bell" (line 112), the text says the row bell appears when "container cleanup failed during
    a stop, restart, or tab close"; the notice is specifically for an unconfirmed container stop (R-1E79V, R-WJ1HG).
  - Under "Notices about a host" (lines 163–175), the navigation rail bell list omits late Delete and Replace failure
    and unconfirmed-outcome notices (R-068V0).
- `website/src/content/docs/docs/using/stop-restart-resume.mdx`:
  - Opening summary (lines 21–24) and "What happens to folders, sandboxes, and containers on Delete" (lines 134–141)
    mention only session-row errors and late left-behind checkout notices in the rail bell, without noting that Delete
    and Replace failures or unconfirmed outcomes arriving after the 20-second reply bound go to the navigation rail bell
    (R-068V0).
