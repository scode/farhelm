# The quote of an undelivered prompt has backslashes in it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You queue "don't touch the tests, it's fine" and the agent's start fails. The warning says that a queued prompt was not
delivered and quotes it as "don\'t touch the tests, it\'s fine". It looks as if Farhelm damaged the message, and copying
the quote to send it again copies the backslashes. Text with combining accents or joined emoji shows codes such as
`\u{301}`.

## Details

`held_prompt_label` (`crates/farhelm-supervisor/src/direct_agent/driver.rs:91-105`) passes the first 60 characters
through `char::escape_debug`, which escapes single quotes as well as double ones, and combining and unprintable
characters. The quote is set in double quotes, so an apostrophe needs no escape. The function's comment names only
newlines and double quotes. Existing tests use plain words such as "first", so none shows it.

To verify, call `held_prompt_label("don't", 0)`. A fix is to escape only the double quote, the backslash and control
characters. The app already makes invisible characters visible when it draws host text.

`plans/queue/keep-typed-messages.md` (held) makes the whole prompt recallable with Up. Whoever carries it out should
check whether this quote survives in the new warning.

Confidence: confirmed from source.

Suggested bucket: `other`, a matter of appearance, though most English prompts have an apostrophe.

Possible cover: `R-A6JEC` says that such a warning quotes the prompt's start, "escaped and cut short". It doesn't ask
for escaped apostrophes.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
