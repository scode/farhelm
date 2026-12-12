# Failed startup can leave a blank unsent-prompt notice

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

A send with only files or a blank first line can leave an empty delivery warning after startup failure or a clear.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### Failed startup can leave a blank unsent-prompt notice

Reviewer `ready/r6`, log line 48, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1137-1150,3112-3116`

TLDR If the first waiting prompt consists of files or starts with a blank line, a failed start leaves a “this one was
not sent” notice without saying which prompt.

Details: crates/gui/farhelm-gui/src/direct_agent/view.rs:1432-1467 accepts empty text with files, clears the chips and
queues it (crates/farhelm-proto/src/direct_agent.rs:754 validates attachments, no nonempty text requirement). On failure
or lost session drop_unsendable at :1137-1150 keeps just the text, not the files. :3112-3116 and first_line at
:3285-3287 use only its first line. R-A70GF, same directory CONTRACT.md:99-102, requires “the note names the first one
that never went”. Keep an escaped preview of the first nonblank line or a file identifier/count through sending and
closure.

Check these cases alongside the text-only startup failure test.

Bucket other, confirmed by source, no runtime observation. The drop itself is specified and the original files survive.

possible_cover none. proposed_drop false. Tip view.rs:1190-1204,3429-3431 still loses the identity. Synthesis: at tip
direct_agent/view.rs:1512-1515,1539-1551,1196-1204,3256-3261,3429-3431 and transcript.rs:1345-1353 confirm empty text
yields an empty line and a leading newline yields an empty first line. tests.rs:6107-6132 asserts a text-bearing first
prompt only. This is the closed-session drop path, distinct from queue q12's before-clear uncertainty path at
view.rs:1167-1174. A shared preview fix could cover both.

Bucket other retained, proposed_drop false.

### A missing file-only send gets an empty uncertainty notice after /clear

Reviewer `queue/q12`, log line 53, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1142-1158,1397-1418,1493-1496,3396-3399`

21123d0a545e5c3502fb3924dd0631ef3d02af7c source only. TLDR A missing file-only send gets an empty uncertainty notice
after /clear. The editor accepts a prompt with only chips, which the codec accepts
(crates/farhelm-proto/src/direct_agent.rs:739-754). flush moves paths into the outgoing message, retaining only the
empty text. After dispatching a clear and reattaching to a snapshot with no matching prompt, the new uncertainty line
ends after the dash. An initial blank line also gives no useful name. If a prior file-only prompt is last in the
transcript, text equality even suppresses the notice despite different files. Keep an escaped file name or count and a
nonblank preview with the send, and compare attachment identities where available.

Check two file-only submissions and a missing send.

R-ATSYP CONTRACT/direct-agents.md:165-167 and R-A70GF GUI direct_agent/CONTRACT.md:101-104 require naming the uncertain
prompt.

Bucket other.

Confidence confirmed by source.

possible_cover R-A70GF GUI direct_agent/CONTRACT.md:114 “Accepted gap: a lost prompt whose text equals the last prompt
the agent did get reads as delivered.” This does not address a blank notice with no earlier prompt, and gives no reason
for ignoring attachments. The existing text-only equality is context, the new blank warning is the primary finding.
proposed_drop false. Source confirmation at reviewed hash GUI direct_agent/transcript.rs:634-639,1340-1347,
host_text.rs:97-101 and proto src/text.rs:149-155. Empty text produces an empty first line and escaped output; no
placeholder is used. Synthesis at f677bd92fbe8e8a2e05117c293808c31e9ce5f61. GUI
direct_agent/view.rs:1512-1515,1539-1551,1423-1437 accepts a file alone and retains only text while sending.
:2033-2035,1167-1174 gives it a separate uncertainty message. Same blank preview problem as ready:r6, but :1190-1204
applies only to closed runs and cannot fix this pre-clear branch. No earlier identical prompt required. Retain other,
proposed_drop false.
