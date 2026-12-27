# Claude Restart command test uses two command strings that a declared agent launch cannot store

Reviewed commit: ea40885878d75c4cad8e6046f924c19d4c465a9e

## TLDR

The card test would miss a regression that removed the required integration argument from a user-written start or resume
command.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/l18` at `crates/gui/farhelm-gui/src/approvals/model_tests.rs:1129-1138`.

crates/gui/farhelm-gui/src/approvals/model_tests.rs:1129-1138 declares Claude but omits {farhelm_args} from both
strings. crates/farhelm-proto/src/session_launch.rs:219-243 requires it once in each even for stored Command launches.
Unlike a structured launch, :569-596 preserves the user’s exact marker in the displayed text. The fixture would still
pass if both Command displays started stripping it. Use accepted strings with the marker in both positions and check
their exact spelling, preferably validating the fixture first. Additional evidence from
crates/farhelm-supervisor/src/store.rs:3630 confirms validation on the stored path. Source only.

Suggested bucket: other, test coverage only.

Confidence: confirmed.

Possible cover: R-4Y697, R-2XND9, R-6CE4M. The test still checks selection of the two boxes.
crates/farhelm-proto/src/session_launch.rs:1670-1680 separately checks the resume formatter with a marker, but not the
new fallback box or GUI-level handling.

Proposed drop: none.

### warnings-2/c18 — The legacy Claude Restart test also expects a resume command that cannot load from storage

`crates/gui/farhelm-gui/src/approvals/model_tests.rs:1140-1146`

Commit `ea40885878d75c4cad8e6046f924c19d4c465a9e`

The test would not catch losing the conversation argument on an old Claude session's Restart card.

Correcting the initial dismissal. crates/farhelm-supervisor/src/store.rs:3666 checks executable shape, but :3675-3683
also requires the conversation marker for integrated agents. agent_kind/mod.rs:1242,3164-3166 explicitly includes Claude
and requires the literal placeholder. The vector at crates/gui/farhelm-gui/src/approvals/model_tests.rs:1140-1146 lacks
it. Include {conversation} as a separate word and in the expected display. No execution.

Suggested bucket: other, test-only.

Confidence: confirmed.

Possible cover: group with l18, same test, different validation.

Proposed drop: none.
