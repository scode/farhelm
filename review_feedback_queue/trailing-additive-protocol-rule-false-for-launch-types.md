# The settled additive protocol rule promises older builds ignore new optional fields, which strict launch types do not

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

The protocol spec now tells developers that a new optional field with a default may be added to an already released
protocol version, because older builds of that version ignore it. That is not true for the launch description carried in
every session (agent, model, permissions, wrapper, container): older builds refuse any field they do not know. A
developer following the rule could break session creation and listing between builds that share a protocol version.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### The settled additive rule (R-GHG95, R-62WE3) promises older same-version builds ignore a new optional field, which is false for the strict launch types

Reviewer record `m13/f1` (finding); location: crates/farhelm-proto/CONTRACT.md:99.

- crates/farhelm-proto/CONTRACT.md summary (R-GHG95 at about line 99, R-62WE3 just below) and detail (### R-GHG95, ###
  R-62WE3, about lines 283-312 at the tip): "Within one protocol version, shipped or not, a new optional field with a
  decode default whose omission a receiver can ignore harmlessly is additive"; detail: "A peer on an older build of the
  same version decodes the newer messages, ignoring the field". R-62WE3: "Once a protocol version has shipped, only an
  additive field (R-GHG95) may join it". Neither rule names any exception for strictly decoded types.
- Code at the tip: `SessionLaunch` (crates/farhelm-proto/src/session_launch.rs:86, `deny_unknown_fields`),
  `CommandLaunch` (:129), `LaunchRequest` (:154), `LaunchSelection` (crates/farhelm-proto/src/launch.rs:775),
  `NamedConversationStart` (launch.rs:22), `ContainerConfigWire` (launch.rs:845) all refuse unknown fields.
  `SessionInfo::launch` is a `SessionLaunch` (crates/farhelm-proto/src/lib.rs about line 1220), and the field doc at
  lib.rs:1255-1263 says outright: "The one strict member is `launch` ([`SessionLaunch`] refuses unknown fields), so a
  new launch field is never additive: it needs a protocol bump." The spec does not carry this exception; R-1JE66 relies
  on the same strictness only for new enum values, and R-NQHRB records one bump for `wrapper_prefix`, but no rule says
  every new field inside the launch types needs a bump.
- Mixed same-version builds are a supported steady state (R-AF6SM: "mixed builds with a compatible protocol are the
  normal steady state"; the doc of `todays_messages_decode_under_a_later_same_version_decoder`, lib.rs:7368-7371:
  "builds that share a protocol version do connect (an older supervisor build shows as `old version` but stays
  usable)"). So a field added to `LaunchSelection` under the settled rule makes a newer helm's creates fail to decode on
  an older same-version supervisor, and a newer supervisor's `SessionInfo` rows fail to decode on an older same-version
  helm (the whole session-list reply is one message).
- The 2026-12-08 decision in spec-lore/crates/farhelm-proto/HISTORY.md ("a new optional field with a decode default may
  join a protocol version that has already shipped") was resolved on the maintainer's behalf as needing no product
  judgment, and its record does not consider the strict types. Before that decision the open question left the
  shipped-version case undecided, so the hazard is new in 542278a546.
- Fix: name the exception in R-GHG95's summary (fields of strictly decoded types, today the launch types under
  `SessionLaunch`/`LaunchRequest`, are never additive and need a bump), or state that the additive rule applies only to
  types decoded tolerantly and list the strict ones; optionally pin it with a test that every type reachable from
  `SessionInfo`/`ControlMsg` either tolerates unknown fields or is on a named strict list.
- Verify: grep `deny_unknown_fields` in crates/farhelm-proto/src; read lib.rs:1255-1263; compare with CONTRACT.md
  R-GHG95/R-62WE3.

Reviewer's suggested bucket: other (a spec defect whose consequence, a cross-build compatibility break in session
creation and listing, needs a future change that follows the rule; no security or data-loss route). Could be argued
high, since the break would hit every mixed-build pairing once such a field ships.

Confidence: confirmed (the strictness and the code's own contrary note are in source; the failure mode is serde's
documented behavior for deny_unknown_fields).

proposed_drop: none

possible_cover: none known

Revision (turn 2; supersedes the immediately preceding turn-2 revision of f1, whose code references were mangled by the
shell): consequence sharpened from source. The helm parses every control frame with `parse_control(&frame)?`
(crates/farhelm-helm/src/client.rs:2215), and a `ControlMsg::SessionList` (crates/farhelm-proto/src/lib.rs:3727) is one
message holding `sessions: Vec<SessionInfo>`. So a list whose `launch` carries a field this build does not know fails to
decode and ends the helm's whole connection to that supervisor, not just one row, and it recurs on every reconnect while
such a session exists: an older same-version helm would lose that host entirely. Still a spec defect whose harm needs a
future change that follows the rule; bucket unchanged (other, arguably high). `spec-for check` at the tip: 0 errors.
