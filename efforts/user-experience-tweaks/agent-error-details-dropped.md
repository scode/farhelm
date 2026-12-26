# Farhelm drops the details an agent sends with an error

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent hits a used-up quota, an expired sign-in or a network failure and reports an error. Such an error has a short
message and, optionally, details with the real cause. Farhelm shows only the message. When that is 'Internal error', the
user reads 'the turn failed: Internal error' and cannot tell whether to retry, sign in, change the model or report a
bug. Nothing says that there was more.

## Details

Bucket: `high`, because it affects every kind of failure of these agents and the chat has no other place to look. It
would be `other` if the shipped agent always puts the cause in the message.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`crates/farhelm-supervisor/src/direct_agent/acp.rs:5104-5113` reads only `error.message`. `error.code` and `error.data`,
which JSON-RPC provides for detailed information, are dropped there without a log line. All failure texts are built from
the remaining string: the opening request and a new session (`acp.rs:3624-3646`), `/clear`, loading and resuming
(`acp.rs:3647-3710`), a turn (`acp.rs:3724-3730`) and a changed setting (`acp.rs:3820-3828`).

Verify by answering a prompt in a driver test with an error whose `data` is a string and reading the notice.

Fix: when `data` is a string, or an object with a readable message, append it within the bounds and with the escaping
the message already gets. Keep the code, so that a sign-in error can be recognized
(`chat-sign-in-failure-lacks-remedy.md`).

Confidence: confirmed from source that the details are dropped. Unverified: how often `agy acp` puts the cause there.
Possible cover: none found; `R-0GZCQ` (`CONTRACT/global.md`) asks for a concrete, actionable error.
