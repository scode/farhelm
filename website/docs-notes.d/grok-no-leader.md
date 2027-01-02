Farhelm now passes Grok's `--no-leader` through `{farhelm_args}`, so a command declared as Grok Build gets it as well
(R-SJG9F in `CONTRACT/harness-grok.md`). The Grok page's "Farhelm always supplies `--no-leader` itself" used to be wrong
for such commands. The custom commands page says only that Grok needs its hook setup, which is now all it needs. A
wrapper or command that swallows `{farhelm_args}`, or puts it after a bare `--`, still runs but offers Restart only if it
passes `--no-leader` itself.
