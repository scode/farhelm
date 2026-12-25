# A placeholder followed directly by ; is refused with advice the user has already followed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On the Command tab a user writes `cd {cwd}; make`, which is ordinary Bash. Farhelm refuses it: "write {cwd} unquoted as
its own word". It is unquoted, and to anyone who knows Bash it is its own word, because a semicolon ends a word. Farhelm
wants a space before the semicolon. The message does not say so, and the same goes for a closing parenthesis. The user
has to guess.

## Details

Bucket: `other`. The launch is refused safely, and one space fixes it.

`marker_spans` in `crates/farhelm-proto/src/command_shell.rs` finds words by splitting at whitespace (174-185), so
`{cwd};` is a marker with something attached to it. `placement_error` (313-314) uses the same sentence for quoted,
attached and misplaced markers. With `{farhelm_args};` the user can instead see "must contain {farhelm_args} as a whole
argument" (`crates/farhelm-proto/src/session_launch.rs:988-1000`), although it is there. The launcher's hint only says
"Put {farhelm_args} in the command where Farhelm adds its own arguments."

Verify: validate `cd {cwd}; make` and `cd {cwd} ; make` and compare.

Fix: when the marker touches a `;`, `)`, `&` or `|`, say "Put a space on each side of {cwd}, also before ; or )."
Accepting these characters, which Bash treats as the end of a word, would remove the problem.

Possible cover: R-14MQV specifies that a marker must stand as its own word. It does not discuss the message.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
