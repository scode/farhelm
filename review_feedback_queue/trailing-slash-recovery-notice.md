# A refused setting command erases the previous send’s recovery notice

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

A refused setting change can erase the last readable copy of a prompt if it fit on one line.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

I kept highest after the independent check (DR12). Someone can read the first line and type it again. For a substantial
one-line prompt this can be the last copy of the whole thing. If the user has another way to recover it, high would fit.

Reviewer `slash/l7`, log line 50, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1703-1706`

TLDR: A refused model or effort change can remove the only notice that a previous prompt may never have reached the
agent.

Details: Reviewed crates/gui/farhelm-gui/src/direct_agent/view.rs:1703-1706, tip
f677bd92fbe8e8a2e05117c293808c31e9ce5f61:1974-1979 replaces the notice on local refusal. A normal send clears the draft
at tip:1539-1551. If disconnected before acknowledgment and the new snapshot lacks the prompt, :1154-1179 consumes the
stale send. With another draft present :2976-2985 retains its text solely as Unsent::Named. History :1814-1819 already
omits it. The only consumer at :3249-3262 and :3429-3431 exposes only the first line. A user can submit a typed
unavailable value (slash.rs:496-507) on a ready agent without sending anything and erase even that warning while
scrolled away. This differs from ready r11 where an unsent note takes precedence over file refusals, and from the
separate before-clear uncertainty note at :1167-1173.

R-A70GF direct_agent/CONTRACT.md:96-104 says “names it in the note when the editor holds a draft, and the user decides
whether to send it again”. Keep both warnings visible independently.

Check a missing send with an occupied editor followed by a refused setting.

Bucket: high.

Confidence: confirmed. Source only. Revision from highest: no incremental loss of a recoverable prompt established. The
record removed was a diagnostic without a restore action. It can be the only indication of nondelivery, a material UX
failure, but losing actual prompt access occurred before refusal. Evidence of a user-accessible recovery path destroyed
by this refusal would change the bucket.

possible_cover: ordinary successful send already retires this notice at :1544-1545, which does not authorize a refused
command to do so. proposed_drop: false. Basis: cited source and R-A70GF. Synthesis at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61: The selection path at view.rs:2259-2275 reads only cached transcript rows,
whereas :3527-3571 appends the local diagnostic separately. Even the selection control provides no full copy of
Unsent::Named. Confirmed high as revised.
