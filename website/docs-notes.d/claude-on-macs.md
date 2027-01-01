Claude (Farhelm) now runs on Apple silicon Mac hosts too, including the Mac the app runs on. The Claude agent page's
"Linux x86-64 SSH hosts only" bullet says it isn't available on your Mac. On a remote Mac, a Claude sign-in made at the
Mac's own screen doesn't reach Farhelm, in the pane or in terminal Claude, because Farhelm's background service there
can't read the login keychain. Signing in from a Farhelm terminal should, since Claude then saves the sign-in to a file.
See R-A6JEC in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` and
`review_feedback_queue/remote-mac-claude-reads-signed-out.md`. The Claude agent page tells people to sign in "the way
you normally do".
