# A prompt file with Windows line endings is refused as containing control characters

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone writes a task description in an editor that saves Windows line endings, or downloads one, and starts a session
with it as the first message. The command refuses the file because of control characters. The text looks ordinary, the
characters are invisible, and the message says that newlines are allowed, so nothing points to the line endings.

## Details

`check_initial_prompt` (`crates/farhelm-proto/src/launcher.rs:543-556`) allows only `\n` and `\t` among control
characters. `read_initial_prompt` (`crates/farhelm/src/main.rs:1255-1275`) passes the file's text on without touching
line endings. The same check covers `--prompt-file` for `agent create`, `spawn`, the template commands and
`agent prompt`.

Fix: turn `\r\n` into `\n` when a prompt file or standard input is read. The other option is to name the character and
the line, and suggest converting the line endings.

Suggested bucket: `other`, because the file can be converted once the cause is known, and nothing is lost.

Confidence: confirmed from source.

Possible cover: the manual states the rule on control characters without mentioning line endings. The queue item
`pasted-line-endings-lock-prompt.md` is about pasting in the app.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.

`read_agent_prompt` uses the same reader, so the conversion covers it too. A lone carriage return could be converted in
the same step. The approval card and the create should both see the converted text. The plan `direct-composer-keys`
changes only the field in the app. R-CJ1T5 is the rule to compare.
