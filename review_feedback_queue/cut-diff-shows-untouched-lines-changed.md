# A tool call with many files silently loses the ones past the 64th, and cuts long diffs that would have room

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a directly integrated agent changes many files in one tool call, the conversation shows at most the first 64 parts
of the call and doesn't say that there were more. The room for the call's text is also divided evenly among its parts,
so one long edit is cut although the short ones beside it leave most of their share unused.

## Details

Bucket: `high`. The first point leaves out what the agent did to the user's files with no sign of it, in the place where
the user reviews it. How often the shipped agent puts that many files in one call is not known. The second is `other`:
the call says that some of its changes are too long to show.

`fit_body` (`crates/farhelm-supervisor/src/direct_agent/transcript.rs`) takes the first `MAX_KEPT_LIST` parts and drops
the rest without a word. R-PS4ZX has a tool event that is cut to its bound say how many parts it left out, which
`cut_tool_event` does, but only for the parts that `fit_body` let through.

`cut_body_text` in the same file divides the total by the number of parts before it looks at their sizes. With 20 files
each side of a diff gets about 800 bytes. Diffs are reduced to their changed lines first, so most fit, but what a small
diff leaves unused does not go to a larger one.

Fix: count the parts that `fit_body` drops into the line that `cut_tool_event` adds, and hand unused shares on to the
parts that need more.

Confidence: confirmed from source. Nothing was run.

### Provenance

This is what remains of a finding about large files, whose edits showed untouched lines as changed. The maintainer
decided that part on 2026-12-24 (`TRIAGE_OUTCOMES_ARCHIVE.md`, under this file's name) and it is fixed. The
whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9` added these points on 2026-12-25,
after that decision, so nobody has decided them yet.
