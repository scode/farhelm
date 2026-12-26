# Ready checkouts: when old copies go, and when filters run

Update both `website/src/content/docs/docs/using/start-a-session.mdx` ("Faster checkouts") and
`website/src/content/docs/docs/using/settings.md` ("Checkouts").

- Turning off **Keep a checkout ready for faster launches** asks connected hosts to discard unused ready checkouts
  right away. Busy repositories and offline hosts miss that pass. While the switch stays off, each repository's next
  checkout on that host discards its ready copy. Importing a configuration with the switch off sends no request.
- Each host checks for repositories unused for over 30 days at supervisor startup and about once a day. It removes
  both the ready checkout and the shared repository cache, skipping busy repositories. Copies it can't remove can
  accumulate without limit. The supervisor logs the paths (`CONTRACT/checkouts.md`, R-RAE6N).
- "Faster checkouts" says that at launch, Git hooks and checkout filters run only for incoming updates. The check for
  changed files before the update can also run a configured Git filter on a file that a hook changed
  (`CONTRACT/checkouts.md`, R-N2WX2).
