# Pressing Restart/Replace again after a failed resume deletes the session unasked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a reboot a user marks their interrupted sessions and presses Restart/Replace. Most resume. Two are refused with a
red message, because the folder in which the agent keeps its saved conversations isn't there yet, for example on a disk
that has not been mounted. The message says that nothing was relaunched and to refresh the session.

The user makes the folder available, marks the two sessions again and presses the same button. This time Farhelm deletes
both sessions and starts empty ones with the same titles. Nothing asks. The first refusal had quietly changed what the
button does for them. The agent's own conversation files are still on the disk, but Farhelm's record of which
conversation belonged to the session is gone, along with the session's output and attached files.

## Details

The first press sends Restart, because the session still offers to resume. The supervisor checks the saved conversation.
If the file is missing or doesn't match, it withdraws the offer for good and refuses. This happens in
`verify_codex_resume` (`crates/farhelm-supervisor/src/service/core/vendor/codex.rs:14-58`), and for Pi and OMP in
`verify_report_only_resume` (`crates/farhelm-supervisor/src/service/core.rs:8380-8466`), where any read error counts as
missing.

On the second press `How::of` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:478-500`) finds no offer and nothing
running, and picks Replace. The check meant to protect a resumable session, `bulk_replace_refusal`
(`crates/farhelm-proto/src/lib.rs:1561-1580`), looks only at the offer, so it passes. A session whose offer changes
while it waits in the same batch is protected. One marked again after the refusal is not. The withdrawal also posts a
notification, and that belongs to the old session.

How to verify: in a test, make the check of a Codex session's file fail once, restore the file, and run the marked
Restart/Replace a second time.

Fix: when a session has a recorded conversation that can't be resumed now, leave it out of the batch with a line that
points to its own Replace, which asks. The session list would have to tell "never had a conversation" from "the saved
conversation is missing". Checking the file again before treating the session as not resumable would help as well.

Possible cover: R-4B1FS says that the action runs on the click, and R-CH7N8 says to replace a session when it can't
restart and that "a session that can resume is never started over". Neither considers a session that could resume until
the previous press. The plan `restart-finds-the-conversation` keeps the offer after some read errors, and
`failed-restart-keeps-conversation` protects conversations not yet saved in the chat view. A missing file, as here, is
in neither. The more general finding, that Restart/Replace replaces sessions unasked, is reported separately by this
review. Asking there would remove this route too.

Suggested bucket: highest. A session is deleted without a question, on a complete route, after Farhelm had just refused
in order to protect it. It is a judgement: the agent's own files survive, the button does name Replace, and the user has
to mark the sessions again. If triage doesn't count this as lost user work, it is high. Confidence: confirmed from
source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
