# A checkpoint can silently drop a pending permission’s tool details on restoration

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

Recovery can restore an approval question without the command or diff saved alongside it.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

The existing trim item covers eviction from the desktop history. Here a restore of the saved host state loses details
before the desktop ever receives them.

Reviewer `restore/r19`, log line 72, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:462-490`

Reviewed commit 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f and startup snapshot commit
74a9e325c794b4e56ff7cc3c38e36343b2642878. TLDR A permission question can survive recovery without its command or diff
even though the host saved those details.

At tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61 crates/farhelm-supervisor/src/direct_agent/acp.rs:1996-2008,2108-2124
stores tool details in a separate ToolCallStarted event. transcript.rs:105-115 allows up to 64 locations with paths up
to 4096 bytes. :159-195,221-239 reduces body text only, leaving a readable event over 128 KiB possible even when the
entire snapshot fits the 1 MiB frame. runtime.rs:1076-1080,1370-1378 saves this event. checkpoint.rs:462-490 silently
skips it on restore if still over the event limit, without the unreadable notice. The separate permission persists
(acp.rs:682-709,2519-2524). GUI direct_agent/view.rs:2829-2835 obtains details from the missing tool row, defaulting to
none. Bound the actual encoded event on creation and keep the permission details independently of lossy transcript
fitting.

Check the same pending ask before and after adoption with a large location list.

R-PS4ZX supervisor direct_agent/CONTRACT.md:321-324 “A single event is cut to fit its own bound”, R-HADPJ:308-310 “while
the rest are kept”, R-N40W8 CONTRACT/direct-agents.md:149-150 requires untruncated details.

Bucket highest conservatively for approval without the required action details, caveat no automatic approval, user
action still required.

Confidence confirmed source for loss at restoration, no execution. Existing issue in the restoration and snapshot paths
used here.

possible_cover normal oldest-first trimming does not explain this loss within a small transcript. proposed_drop false.
Reviewed revision checkpoint.rs:460-490, acp.rs:1825,1922-1939,2509-2519.

At tip acp.rs:2698-2734 passes tool locations and body independently. Even if the initial tool event survives, dropping
a subsequent readable ToolCallUpdated at restore can leave older details: acp.rs:2142-2164 updates the same tool, and
GUI transcript.rs:412-441 only applies new details if that update arrives. The permission still references the tool by
ID.

R-FTVTY supervisor direct_agent/INTERNALS.md:111-118 tolerates stream evolution, not silent removal of readable events.
Retain highest for the incomplete approval display, not a demonstrated acceptance of a different option. proposed_drop
false. GUI crates/gui/farhelm-gui/src/direct_agent/view.rs:2811-2813,2829-2857,2858-2898 omits missing details but
enables the live permission choices independently, conditional on the viewer being active and not already answering. The
failure is incomplete disclosure while those choices are actionable. No stale option reuse as in r5 is needed. Interface
check at pinned tip: ready/r18 relies on retaining an older run's tool and no new content. send/s27 relies on an
already-open carried ID skipping new content at acp.rs:1999-2004. Here the caller supplies content on a previously
unopened tool, :2003 creates the correct row, and checkpoint.rs:473-477 alone loses it. No previous turn, run, colliding
identifier or cached choice is needed. A shared remedy can preserve the exact disclosure with the permission separately
from best-effort transcript history. No change to bucket or disposition.
