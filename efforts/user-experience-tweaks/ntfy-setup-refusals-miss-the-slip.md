# Ordinary slips in the ntfy server and topic get messages that do not say what is wrong

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone setting up phone alerts copies the topic with a trailing space. Save answers that a topic must contain at most
64 letters, numbers, underscores or dashes, and the topic on screen looks exactly like that. Someone else types the
server as `ntfy.example.com` and is told to enter a valid server URL, with no word about the missing `https://`.

Two more slips are reported late or badly. Pasting the whole address `https://ntfy.sh/mytopic` as the server saves
without complaint and sends alerts to the wrong address. A server that redirects to its https address answers Send test
with "refused the alert (HTTP 301)", which reads like a permission problem.

## Details

`Config::saved` (`crates/farhelm-helm/src/ntfy.rs:64`) parses the server as sent. A name without a scheme fails to parse
and gives the message at line 67. With a port, `ntfy.example.com:8080` parses with the host as the scheme and gives the
one at 76, about credentials, query and fragment that nobody typed. The topic is checked byte by byte with no trimming
(79-84). `Form::save` (`crates/gui/farhelm-gui/src/settings/ntfy.rs:257`) trims only the token, and `typed_token`'s
comment gives the reason that applies here too. A server URL with a path is allowed on purpose.

Redirects are not followed, for security (R-TJ3KT), so any 3xx becomes the general refusal in `post` (`ntfy.rs`, about
1058). That behavior should stay and only its message change.

Fix: trim the topic and the server; say "start the server URL with https:// or http://"; for a redirect, say that the
server sends requests elsewhere and that its https address should be entered; when the server's path ends in the topic,
say that the topic belongs in its own field.

Confidence: confirmed from source for the messages, not run. What a given server answers for a doubled topic path was
not checked. Suggested bucket: `other`: recoverable, but it hits first-time setup.

Possible cover: none. R-7YYNM and R-8FS5D fix the limits and forbid echoing the input, and better fixed sentences meet
both.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
