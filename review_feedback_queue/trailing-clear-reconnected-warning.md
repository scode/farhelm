# A refused /clear can still say the agent is disconnected once it is ready

Reviewed commit: 21123d0a545e5c3502fb3924dd0631ef3d02af7c

## TLDR

After reconnecting, an old refusal can say the agent is disconnected beside the Ready cue.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `queue/q17`, log line 64, reviewed `21123d0a545e5c3502fb3924dd0631ef3d02af7c`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1225-1233,1995-2010`

Reviewed 21123d0a545e5c3502fb3924dd0631ef3d02af7c. TLDR A user who tries /clear while connecting can see “The agent is
not connected right now” beside “Agent ready” after the connection succeeds. Source only at
f677bd92fbe8e8a2e05117c293808c31e9ce5f61. GUI crates/gui/farhelm-gui/src/direct_agent/view.rs:2949-2952,2970-3004 leaves
the prompt editor enabled during catch-up. Enter or a menu click reaches :1994-2014, which stores NOT_CONNECTED_TEXT
(:303-304) in clear_refusal. :1225-1233 resets recovery and the upload state only. :1125-1131 only removes
NOT_READY_TEXT and :3667-3677 removes only PICK_GONE_TEXT, so :3170-3185,3680-3692 still renders the present-tense
refusal after an idle Ready snapshot.

R-F20D9 GUI direct_agent/CONTRACT.md:248-259 expects the live ready cue then. No explicit expiration requirement found,
a contradictory diagnostic. Clear the disconnected reason on went_live without erasing a stale-selection warning or
discard counts.

Check the initial catch-up with a preserved draft through an empty ready snapshot.

Bucket other.

Confidence confirmed from source, no command or prompt loss.

possible_cover R-51AQN GUI direct_agent/INTERNALS.md:318-321 requires explaining a failed dispatch while disconnected,
not continuing to claim disconnection. proposed_drop false. The generic refusal predates this patch, which gives /clear
a dedicated persistent field. Reviewed view.rs:1113-1114,1209-1216,1965-1977,2919,2940,3138-3148. Its parent :1904 used
the shared refusal, also stale, so this is a missed case in the changed feedback lifecycle, not a newly introduced
connectivity failure.

At tip :2761-2769 a draft alone does not suppress the ready row. tests.rs:4593-4628 covers Starting → Ready and only
NOT_READY_TEXT. Use a closed menu and a submitted draft before first snapshot to separate the issue from menu
visibility.
