# Sending a prompt while a file is still uploading leaves the file out without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user drops a 15 MB PDF into a session on a remote host, types "summarize the attached document" and presses Enter.
The upload is still running. The message goes out without the file, and nothing says so. The agent answers that it sees
no document, or goes looking for one. A moment later the file appears in the now empty prompt, ready to go out with an
unrelated message. The user has to notice, interrupt the agent and ask again.

The only hint is the small "Attaching report.pdf…" line, which was there before Enter as well.

## Details

In a chat, Farhelm owns the send. `send_prompt` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4082`, chips taken
near `:4095`) uses only finished chips and does not look at `attachments.outstanding()`. The same file does look at it
before it sends a dictated prompt by itself (`:5759`), so the condition is known and one of the two ways to send already
waits. No note is set.

In a terminal, Enter goes straight to the program, and `attachment_uploaded`
(`crates/gui/farhelm-gui/src/terminal/attached.rs:1902`) types the path into whatever prompt is current afterwards.
`typing_goes_on_during_an_upload_and_the_path_lands_after_it` pins Enter followed by the path.

Fix for a chat: hold the send until the uploads end, with a visible "Sending when report.pdf is attached" and a way to
send now; or send and say that the file is still uploading and was not part of the message. For a terminal, Farhelm
cannot hold Enter without getting in the way of the program, but the strip can say that the path is not in the prompt
yet and draw attention to itself when Enter is pressed. To verify in a chat, hold an upload's answer, send, and inspect
the prompt's attachments.

Confidence: confirmed from source for what is sent. How often an upload outlasts the typing depends on the file and the
link. Suggested bucket: `high` for chats, where Farhelm sends a prompt it knows to be incomplete and an agent turn is
spent on it; `other` for terminals.

Possible cover: R-1S9PD (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) says that submission never waits for
uploads and leaves unfinished ones for the next draft. R-FSQB0 (`CONTRACT/attachments.md`) says that a finished file
becomes a chip on the next prompt. Both specify the order of events. Neither gives a reason or accepts that the user is
not told.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.

A smaller fix refuses the first Enter with words such as "shot.png is still uploading. Press Enter again to send without
it." Escape's take-back (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4228`) and putting a prompt back (5429)
already treat an upload under way as part of the draft. The test
`submitting_leaves_outstanding_uploads_for_the_next_draft` in `direct_agent/tests.rs` pins that the file lands on the
next draft.
