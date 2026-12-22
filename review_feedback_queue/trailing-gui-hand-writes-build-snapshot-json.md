# GUI hand-writes only_missing JSON instead of serializing farhelm_proto::recipes::BuildSnapshot

Reviewed commit: 251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a

## TLDR

The desktop app hand-crafts the JSON body for missing-only snapshot builds instead of serializing the shared wire type
defined in `farhelm-proto`, violating the shared wire-type rule and risking silent compile-time drift into runtime HTTP
400 rejections if the wire field ever changes.

## Details

Bucket: `other` (code/contract hygiene and compile-time wire-drift risk; currently matches the serialized field name at
runtime).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`, Antigravity CLI `agy -p`, `gemini-4-neon` at xhigh effort under
`persistent-review`). Source and contract analysis only.

### `build_command` bypasses `farhelm_proto::recipes::BuildSnapshot`

Reviewer record `launcher-recipe-build/l7` (finding, closed from lead at log line 15); location:
`crates/gui/farhelm-gui/src/settings/recipes/build.rs:48` (commit `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a`, still
present at `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`, line `49` after
`649b5362`).

- Reviewed commit: `251ee4a514e17cd31c4aae92d9e4ff2f0f3f137a` (still present at
  `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source and contract analysis only.

Commit `d2cbcf281e87b92785e9df1ad282fbcc392faf19` added `pub struct BuildSnapshot { pub only_missing: bool }` with
`#[serde(default, deny_unknown_fields)]` and `Serialize`/`Deserialize` in `crates/farhelm-proto/src/recipes.rs:334-348`
so the helm and desktop app share one strict wire type (`R-5MTN3`: "Wire types live in one framework-free crate ...
There are no hand-written mirrors on either side"; `R-MV2BV`: "Recipe wire types and validation live in the shared proto
crate").

However, `build_command` in `crates/gui/farhelm-gui/src/settings/recipes/build.rs:48` hand-writes:

```rust
let body = only_missing.then(|| serde_json::json!({ "only_missing": true }));
```

leaving `BuildSnapshot`'s `Serialize` implementation unused in production GUI code (unlike
`settings/recipes/editor.rs:140,147`, which serializes proto structs via `serde_json::to_value`). Because
`BuildSnapshot` carries `deny_unknown_fields`, any rename in `farhelm-proto` would still compile the GUI and fail at
runtime with HTTP 400.

How to verify: Inspect `crates/gui/farhelm-gui/src/settings/recipes/build.rs:45-50` and
`crates/farhelm-proto/src/recipes.rs:339-354`.

Fix: Serialize `farhelm_proto::recipes::BuildSnapshot { only_missing: true }` via `serde_json::to_value` in
`build_command`.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `launcher-recipe-build/l7` (finding, closed from lead), group `launcher-recipe-build`, findings log line 15
