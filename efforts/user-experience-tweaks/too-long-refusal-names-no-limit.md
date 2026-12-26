# The "too long" refusal gives no limit and no way round

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You paste a 90 KB build log under "why does this fail?" and press Enter. Farhelm says that the prompt is too long and to
shorten it. You can't tell whether to cut ten lines or most of the log, so you cut and try again, more than once.
Farhelm could have sent the same log as an attached file with Paste via File Upload, but the message doesn't say so.

## Details

`TOO_LONG_TEXT` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:905`) is a fixed sentence, shown when the encoded
message is over its bound (4143-4147). The bound is 60 KiB (`DIRECT_AGENT_MAX_PROMPT_MESSAGE`,
`crates/farhelm-proto/src/direct_agent.rs:59-70`). It counts the encoded text, in which quotes and line breaks take more
room, so the user can't work it out. The encoder's error carries both sizes, and the editor drops it.

An attachment sends only a path, so the bound doesn't stop it. The refusal for too many files already names its limit
and is a pattern to follow. A fix: "This prompt is about 90 KB and the limit is 60 KB. Shorten it, or attach the long
part as a file with" and the shortcut.

Confidence: confirmed from source.

Suggested bucket: `other`. The draft stays and there is a way round.

Possible cover: `R-ATSYP` says that the app keeps the draft and says why. `R-0GZCQ` in `CONTRACT/global.md` asks for a
concrete, actionable error, which this isn't.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
