# Credential delivery warnings use words the user cannot match to a choice or a fix

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You chose "API endpoint" for Claude Code and a GitHub token. When Farhelm cannot deliver them, the message speaks of
"the managed launch credentials", an "SSH timeout", or "Claude recipe credential cleanup is pending". You cannot tell
which of your choices is affected, whether the fault is on the server or on your own machine, or what you should do.

In one case the text gives the exact line of a broken settings file on the host but not that you have to repair it and
reconnect. If you do repair it, the warning stays, and nothing says why.

## Details

Each text follows "Credentials not delivered: " in the host's details
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:296-299`) or appears in the result of a save. Line numbers are in
`crates/farhelm-helm/src/provisioning/credential_delivery.rs`:

"could not install the managed launch credentials" (`:218`) means the Claude Code and Codex API endpoints. "credential
delivery did not finish within the SSH timeout" (`:70`) is also used for ordinary SSH hosts, whose delivery runs over
the open supervisor connection. "could not read or record the host's credential delivery state" (`:69`) is a failure in
Farhelm's own database on the user's machine.

"Claude recipe credential cleanup is pending (<reason>)" (`:509`, from `:2357` and `:2370`) means that an old credential
an earlier Farhelm wrote into `~/.claude/settings.json` or `~/.codex/config.toml` could not be removed, and that this
agent's endpoint is withheld from new sessions until it is (R-5QXB1). "Pending" suggests waiting. When the file does not
parse, the reason gives its line (`crates/farhelm-helm/src/provisioning/agent_endpoints.rs:135-150`) but not that the
user must fix it and then choose Retry for the host. When the write fails, the reason is "could not install the agent
settings" (`credential_delivery.rs:2463`) without the file's name. "Claude Code first-run setup is pending"
(`credential_delivery.rs:1784`) has the same gaps.

Fix: name the user's choices ("the Claude Code and Codex endpoints"), say "did not finish in time", say when the fault
is on this machine, and for cleanup say what is withheld, which file to edit and that Retry sends again. For example:
"The Claude Code endpoint was not delivered: ~/.claude/settings.json on this host has a JSON syntax error at line 2,
column 17. Fix the file, then choose Retry for this host."

Confidence: confirmed from source. Suggested bucket: `other`. Possible cover: R-VRQS8 accepts that a failed cleanup can
leave the old token in place; R-JP9V3 bounds the reasons. Neither accepts these words. Two related findings are recorded
apart: no message says how to send credentials again, and hosts are marked undelivered when only an extra step failed.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
