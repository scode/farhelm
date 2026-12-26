# A create that is too large because of its first message is refused without mentioning the message

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent hands a new session a long brief of nearly 64 KiB. The command accepts it, and then the host refuses: "cwd,
command, resume command, and title together are 67012 bytes". Those four are a few dozen bytes. The message, which is
the only large part, is not named, and the number is larger than the file, so the reader is sent to shorten the wrong
things.

## Details

The check on an agent's create measures all launch options as JSON, the prompt included
(`crates/farhelm-supervisor/src/service/handlers.rs:4036-4046` and `4066-4068`), but `validate_create_fields` words the
refusal for the older fields only (4252-4258). In JSON, line breaks and quotes count double. The command itself checks
the raw prompt against 64 KiB (`crates/farhelm-proto/src/launcher.rs:543-545`), so only prompts a little under that size
get here, depending on their content.

The later shared check has the right words: "The folder, launch settings, title, initial prompt, and managed checkout
fields together are …" (`crates/farhelm-proto/src/session_launch.rs:855-862`). Fix: use them here, and say that the size
is the encoded one or count the prompt as that check does.

Suggested bucket: `other`, because the window of sizes is narrow.

Confidence: confirmed from source. The example number is illustrative.

Possible cover: R-34SJ0 sets the limit, not the wording. FILTER.md's rule on rare diagnostics does not fit, since the
trigger is ordinary input.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
