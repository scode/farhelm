# Ready checkouts: when old copies go, and when filters run

`website/src/content/docs/docs/using/start-a-session.mdx` ("Faster checkouts") is slightly off in two places:

- It says unused copies are cleaned up automatically after 30 days. A copy that can't be deleted stays, such copies can
  add up without a limit, and only the supervisor's log names them (`CONTRACT/checkouts.md`, R-RAE6N). The 30 days are
  also checked only when the host's supervisor starts.
- It says that at launch, Git hooks and checkout filters run only for incoming updates. The check for changed files that
  now comes before the update can also run a configured Git filter, on a file that a hook changed
  (`CONTRACT/checkouts.md`, R-N2WX2).
