Grok Build now has the folder-trust switch the other agents have (R-NGR7Y in `CONTRACT/harness-grok.md`), so lists of
the agents with one need Grok. It differs from Codex, Muse, Pi and Antigravity in one way a reader has to know: Grok
saves the folder (the whole repository for a git checkout) in `trusted_folders.toml` under its home, so trust outlives
the session, applies to Grok outside Farhelm, and survives turning the switch off. `/hooks-untrust` in Grok takes it
back (Grok 2.0.31 then saves the folder as not trusted). Farhelm removes the trust given to a new checkout when it moves
that checkout to the trash, as it does for Claude (R-7WKQ4). Trusting a plain folder doesn't cover the folders below it. A
`--trust` in the user's own Custom permission flags lasts just the same with the switch off, and approval cards say so.
Trust doesn't change what Guarded checks. With the switch off,
Grok asks in a new folder once Farhelm's hook file is set up, because that file is one of the things trust lets run.
