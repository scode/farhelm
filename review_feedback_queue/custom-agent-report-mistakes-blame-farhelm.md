# A mistake in a custom agent's report script is presented as a problem with Farhelm

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who connects their own agent writes a small script that tells Farhelm which conversation is open. If the script
makes a mistake, the reporting command prints nothing and appears to succeed, and Restart never becomes available. The
app says to send feedback about it. The exact reason is already in a log on the host, and neither the app nor the
command's help mentions that log.

## Details

Farhelm has no expected timing for custom agents (`crates/farhelm-proto/src/lib.rs:2235-2236`), so the greyed Restart
uses its general words: Restart becomes available once Farhelm captures this session's conversation. `feedback_note`
(`crates/gui/farhelm-gui/src/session_list/restart.rs:355-377`) then adds the invitation to send feedback, because it
leaves out only the agents that need a hook setup. The notification about a missing report is not raised for custom
agents.

`farhelm custom-agent report-conversation --help` says only "Record a conversation ID from the current custom agent
session." (`crates/farhelm/src/main.rs:192-195`). It mentions neither that the command is always silent nor where it
logs. Only the last section of the custom agent contract page tells the reader to look at the hook log and explains its
lines.

To verify, report an ID that contains a space from a custom agent session and look at the app, the command's exit status
and its output.

Fix: for custom agents, replace the feedback invitation with a pointer to the session's hook log and to the
troubleshooting section of the contract. Say in the command's help that it prints nothing on failure and where it writes
the reason.

Suggested bucket: other. It affects people who are building an integration, and the contract page has the answer.
Confidence: confirmed from source.

Possible cover: R-1DHJ0 specifies the invitation because Farhelm cannot tell a late report from one that never comes. It
does not discuss custom agents, whose reports are the user's own work. R-6GZAH covers only the command's silence.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
