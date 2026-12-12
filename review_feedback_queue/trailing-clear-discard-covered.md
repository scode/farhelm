# A failed upload can cover the host’s discard totals after /clear

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

An upload error can cover the last line showing how many attachments the host discarded.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The attachment plan deals with warning rows beside the editor. This count is inside the transcript, underneath the
upload overlay.

Reviewer `queue/q26`, log line 87, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:3539,3736-3745 (tip 3571,3768-3777)`

Reviewed 21123d0a545e5c3502fb3924dd0631ef3d02af7c, pinned f677bd92fbe8e8a2e05117c293808c31e9ce5f61. TLDR: After /clear
the user can see how many prompts the desktop removed but cannot read the attachment count the host reports because the
upload error sits on top of it.

Details: crates/farhelm-supervisor/src/direct_agent/acp.rs:579-594,1271-1283 adds a warning with the attachment total
after the words “queued prompt at the agent” when clearing held work during a pending opening or turn. The refresh
delivers it at the transcript tail (runtime.rs:984-988,1895-1903). With a long transcript, no subsequent rows, a
still-open turn or pending opening and a failed upload, this is the bottom row. GUI
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:498-500,962-968 renders it as ordinary text.

At tip view.rs:2028-2041,3167-3186 only local counts get a protected line. :3305-3307,3339-3342 follows to the bottom.
:3527-3536,3568-3571,3762-3778 gives the scroller no trailing clearance and draws the strip over it. GUI
src/terminal/attachments.rs:283-328,681-689,886-892,898-917 positions an opaque bottom-right strip up to 80% width with
multiple failure lines and no dismiss action. Actual failures persist through catch-up. Where the strip spans the right
80% and the final wrapped lines, it covers the totals or the explanation for keeping the conversation. Scrolling up only
moves that last row farther down.

R-QHC43 CONTRACT/direct-agents.md:230-235 calls for each side to report counts, GUI direct_agent/CONTRACT.md:240-243
R-F20D9 “Report discard counts separately from warnings about uploads and uncertain sends.” Check a long transcript with
a final queue-only discard warning, several upload failures and no local rows. Make room for the strip at the bottom of
the scroller or display host discard feedback separately.

Bucket other.

Confidence confirmed layout conflict by source, conditional on panel geometry and strip extent. No execution or claims
of specific measured dimensions. The warning remains in transcript data and later output or another upload can reveal
it.

possible_cover the existing overlay is intentional for terminal grids (attachments.rs:286-290), but no accepted
exception to direct-agent discard feedback. Different from q23 omission in the snapshot. proposed_drop false. Reviewed
GUI view.rs:1996-2009,3138-3152,3308,3539,3736-3745. Concrete route in a long conversation with a prior completed turn:
while opening, a prompt with chips goes to the driver's queue (supervisor acp.rs:1633-1645,2266-2287), then a second
/clear discards it before the opening answers. This viewer has no local queue, and when that send settles missing, its
separate uncertainty line does not add any spacer to the transcript. The ready cue also requires a fresh run (tip
view.rs:2761-2769). Multiple failures from the same file offer append in terminal/attachments.rs:753-767, with the strip
background from theme.rs:267,363. GUI direct_agent/tests.rs:4659-4725 checks the position of local counts against the
strip but supplies an empty replacement transcript, so it cannot check host counts.
