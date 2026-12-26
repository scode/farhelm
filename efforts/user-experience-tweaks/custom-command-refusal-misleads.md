# A custom agent command with arguments or spaces is refused with advice already followed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The natural mistake when registering a custom agent is to enter its command line, such as
`/opt/acme/agent --profile work`. Farhelm refuses with "use a program name on PATH, an absolute path, or a path
beginning with ~/". The entry is an absolute path, so the user looks for the mistake in the wrong place. A trailing
space from a paste, or a folder name with a space, gets the same answer. The help under the field says "Used as-is" and
does not mention arguments. The way out, a small wrapper script, is only in the online docs.

## Details

`validate_command` (`crates/farhelm-proto/src/custom_agents.rs:87-101`) has one sentence for every cause: an empty
command, whitespace, invisible characters, a leading dash, a trailing slash, a relative path and a placeholder. The
editor runs it before sending and shows the sentence unchanged
(`crates/gui/farhelm-gui/src/settings/custom_agents.rs:459-472`). The field's help is `COMMAND_HELP`
(`crates/gui/farhelm-gui/src/settings/custom_agents.rs:34`).

A fix gives whitespace its own message, for example "Enter one program, without arguments or spaces. To pass arguments,
register a small wrapper script.", says the same in the help, and trims the ends of the field before checking.

Confidence: confirmed from source.

Suggested bucket: `other`. The save is refused at once and nothing typed is lost.

Possible cover: `R-VAHF4` states the restriction ("without arguments or placeholders") and not the message.

This came from the whole-product user-experience review. It was read in source, not run.
