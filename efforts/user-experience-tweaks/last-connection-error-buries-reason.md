# "Last connection error" starts with the ssh command line and puts the reason last

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A server is off or its name is mistyped, and the user opens Hosts to learn why. "Last connection error" is one paragraph
of small text. It begins with a step name and "SSH started: yes", which reads as if the connection had worked, continues
with a long ssh command full of options and a socket path, and gives the exit status and SSH's own words at the very
end.

## Details

Suggested bucket: `other`. The reason is present and Copy works. It is slow to find.

`CommandFailure::new` (`crates/farhelm-helm/src/diagnostic.rs:42-105`) writes the step, whether SSH started, the command
of up to 4096 bytes, the exit status and then SSH's error text. When a later step fails, the manager appends its
explanation after the command (`crates/farhelm-helm/src/manager.rs:5740-5754`). The app prints the string as one line of
evidence without breaks (`crates/gui/farhelm-gui/src/hosts.rs:1069-1109`).

Fix: put the reason first on its own line, with the step, command and exit status below it or only in Copy, and mention
whether SSH started only when it did not. The quoting inside the text and its repetition below are separate items from
the same review.

Confidence: confirmed from source. The order was read from the code and the string was not observed on a screen.

Possible cover: R-H3RQE and R-FNM4N require the step, whether SSH started, the command, the exit status and the error
text. They fix the content and say nothing about order or layout.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
