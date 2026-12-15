# R-EY4Z6 in CONTRACT/durability-and-upgrades.md was made stale by changing agent clone's legacy-session remedy to name Clone only

Reviewed commit: 0be30b0d5b07e664b3a939ac54281f8dfc6aa4af

## TLDR

The specification still says refusing an agent clone of a legacy session tells the caller to use Replace with or a new
launch, even though the code was deliberately changed to suggest only Clone so agents do not steer users toward
destructive replacement.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### R-EY4Z6 in CONTRACT/durability-and-upgrades.md was made stale by changing agent clone's legacy-session remedy to name Clone only

Reviewer record `retired-cursor-and-experimental-labels/l1` (finding, log line 3); location:
`CONTRACT/durability-and-upgrades.md:130`.

Reviewed commit: 0be30b0d5b07e664b3a939ac54281f8dfc6aa4af Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: The specification still says refusing an agent clone of a legacy session tells the
caller to use Replace with or a new launch, even though the code was deliberately changed to suggest only Clone so
agents do not steer users toward destructive replacement. Details: Commit 0be30b0d5b07e664b3a939ac54281f8dfc6aa4af
changed both clone_for_agent (crates/farhelm-helm/src/agent_requests.rs:4287 at
eb65f30ac97ace103892d916d4adaabb1ef9858b) and clone_environment_for_agent
(crates/farhelm-helm/src/agent_requests.rs:4734) to pass CLONE_REMEDY ("the user can start a copy with Clone, which
chooses a launch") to crate::sessions::mode_from_source, and added implements_rules = ["R-EY4Z6"] to
crates/farhelm-helm/src/agent_requests/CONTRACT.md:6. In crates/farhelm-helm/src/sessions.rs:2509-2512, mode_from_source
formats the legacy-session refusal using that remedy verbatim: "this session was created before launch kinds, so its
launch cannot be copied as it is; the user can start a copy with Clone, which chooses a launch". That message names
neither "Replace with" nor "a new launch". However, R-EY4Z6 in CONTRACT/durability-and-upgrades.md:130 (which has no
separate detail text at lines 589-593) still states: "Plain Replace, `farhelm agent clone`,
`farhelm spawn --inherit-agent` and Restart with refuse a legacy session, with a remedy naming Replace with or a new
launch." Notice that clone_of_a_legacy_source_is_refused_with_a_remedy (crates/farhelm-helm/src/agent_requests.rs:11655)
only asserts message.contains("before launch kinds") and did not check the remedy wording. Verification: compare
CONTRACT/durability-and-upgrades.md:130 against CLONE_REMEDY in crates/farhelm-helm/src/agent_requests.rs:362 and
mode_from_source in crates/farhelm-helm/src/sessions.rs:2509-2512. Fix: update R-EY4Z6 to state that
`farhelm agent clone` names Clone (non-destructive copy) rather than Replace with, while plain Replace, Restart with,
and `farhelm spawn --inherit-agent` name Replace with or a new launch.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `retired-cursor-and-experimental-labels/l1` (finding), group `retired-cursor-and-experimental-labels`, findings log
  line 3
