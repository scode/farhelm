# A refused test alert shows the server's raw reply, with garbled line breaks, and no advice

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The access token has expired or the server address is slightly wrong, and the user presses Send test. Under the button
they read the status number followed by a line of JSON with error codes, or a piece of a web page in which every line
break has become `<U+003C>U+000A>`. Nothing says that the token was not accepted, or that there is no ntfy server at
that address. The user needs the message most at this moment, and it looks like corruption.

## Details

`post` appends the reply's body to "The ntfy server refused the alert (HTTP n)" for every failing status
(`crates/farhelm-helm/src/ntfy.rs:1017` and following).

The line breaks are escaped twice. The helm's `diagnostic` (`ntfy.rs:1104`) writes a line feed as the text `<U+000A>`.
The app then takes the refusal through `refusal_words` and `HostText::from_host`
(`crates/gui/farhelm-gui/src/operations.rs:702`), which escapes again, and `escaped_units`
(`crates/farhelm-proto/src/text.rs:136`) turns the `<` of a literal `<U+` into `<U+003C>`, so that no one can fake an
escape. The helm's test `refusal_and_redirect_do_not_leak_or_retry` pins only the first step. To verify, add an app test
whose helm answers with `<U+000A>` in the text.

Fix: turn line breaks and runs of blanks into one space before escaping, and leave the escaping to one side. Show only
the error text of an ntfy JSON reply, and drop HTML. Lead with advice for the common cases: 401 and 403, check the
access token and topic; 404, check the server URL; 429, the server is limiting you.

Confidence: confirmed from source for the raw text and the double escaping, not run. That ntfy answers with JSON holding
`code`, `http` and `error` is general knowledge. Suggested bucket: `other`: only after a failed test.

Possible cover: R-KWMXF and R-PX0ES (`crates/farhelm-helm/src/notices/INTERNALS.md`) specify a bounded, masked, escaped
excerpt. Neither asks for escaping twice or discusses advice.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
