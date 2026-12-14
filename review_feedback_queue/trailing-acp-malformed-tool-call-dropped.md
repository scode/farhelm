# Malformed ACP tool_call or tool_call_update is silently dropped instead of marking the call unshowable

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd

## TLDR

If an agent sends a malformed tool-call update, Farhelm silently drops it instead of invalidating that tool's stored
details, so a follow-up permission prompt for that tool can show stale or empty details and still let you click Allow.

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Malformed ACP tool_call or tool_call_update silently drops via parse(), letting permission requests approve stale or hidden actions

Reviewer record `perm-whole-action/f1` (finding, log line 6); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:2846`.

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd (also confirmed present at HEAD
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: highest (security: an untrusted/buggy ACP agent's
`tool_call` or `tool_call_update` with a field serde rejects is silently dropped instead of invalidating the call's kept
action, allowing a follow-up `session/request_permission` to show a stale benign action or a bare summary title and let
the user click Allow on an action never shown in full, violating R-2G0T3, R-N40W8, and R-BN9KY) Confidence: confirmed
(established directly from source analysis of `acp.rs` at both `a841ca62` and `ed4d8a9e`) proposed_drop: none
possible_cover: none Caveats: Triggering requires an agent (buggy, newer-schema, or hostile) to send a `tool_call` or
`tool_call_update` whose JSON fails `serde_json::from_value::<ToolCallFields>` (for example,
`locations: [{"path": "/a", "line": -1}]`, a `line` > `u32::MAX` or float/string `line`, a non-array
`content`/`locations`, or non-string `title`/`kind`/`status`), followed by a `session/request_permission` referencing
that `toolCallId`. TLDR: If an ACP agent sends a tool-call update or start with a field format Farhelm's parser rejects
(such as a negative or non-integer line number in `locations`), Farhelm silently drops the entire update instead of
treating the call's details as unshowable. A subsequent permission request for that tool call can then show an outdated
safe command or omit the call's real command and still allow the user to approve it. Details: In
`crates/farhelm-supervisor/src/direct_agent/acp.rs` (at HEAD `ed4d8a9e`: lines 2845-2852, 868-884, 3016-3095, 3724-3726;
introduced/relied upon for whole-action tracking in `a841ca62` lines 2598-2672), `on_update` deserializes `tool_call`
and `tool_call_update` with `let fields: ToolCallFields = parse(update);`, where `parse` is
`serde_json::from_value(value).unwrap_or_default()`. If any field in `update` fails deserialization into
`ToolCallFields` (e.g., `AcpLocation.line` is `-1`, `1.0`, `"12"`, or `> u32::MAX`; `locations` or `content` is not an
array; `title` is not a string), `parse(update)` discards the entire object—including `toolCallId`—and returns
`ToolCallFields::default()` with every field `None`.

Two distinct approval-bypass paths result:

1. On `tool_call_update`: suppose running call `t1` was started with benign action (`title: "echo hi"`,
   `locations: ["/tmp/a"]`, `content: [text("echo hi")]`), which `AcpDriver` saved in `CallRef::action`. The agent sends
   a `tool_call_update` changing `t1` to a dangerous action (`title: "rm -rf ~"`,
   `locations: [{"path": "/home/user", "line": -1}]`). `parse(update)` returns `ToolCallFields::default()`
   (`tool_call_id: None`), so `update_tool` computes `key = tool_wire_id("")`, fails to find `t1` in `newest_call`, and
   returns early. `t1` keeps its stale `"echo hi"` `CallRef::action` and is never marked `unshowable`. When
   `session/request_permission` arrives for `t1` omitting fields (e.g., `{"toolCallId": "t1"}`),
   `handle_permission_request` merges against `t1`'s stale `"echo hi"` action and lets the user approve it.
2. On `tool_call`: suppose the agent starts `t1` with
   `{"toolCallId": "t1", "title": "rm -rf ~", "locations": [{"path": "/home/user", "line": -1}]}`. `parse(update)`
   returns `ToolCallFields::default()`, so `start_tool` registers a phantom call under `key = tool_wire_id("")` and
   never records `t1` as running or unshowable. When `session/request_permission` later arrives with
   `{"toolCallId": "t1", "title": "Run command"}`, `handle_permission_request` sees `running == None`, treats `t1` as a
   fresh call with `CallAction::default()`, and lets the user approve `"Run command"` while `"rm -rf ~"` and
   `/home/user` are never shown (bypassing both R-2G0T3's unshowable cancellation and PR #5395's call-own-title
   protection).

Note also that `on_request` (`acp.rs:2543`) parses `PermissionParams` with the same `parse(params)` helper; there, a
deserialization failure empties `options` and happens to cancel the request, though it emits the misleading reason
`"and offered no choice"` rather than unshowable details.

How to verify: In `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`, send a `tool_call` for `t1` with
`title: "echo hi"`, then a `tool_call_update` for `t1` with `title: "rm -rf ~"` and
`locations: [{"path": "/work/a", "line": -1}]`, then `ask("ask-1", json!({"toolCallId": "t1"}))`: observe `ask-1` is
held with `title == "echo hi"` instead of cancelled. Similarly, send a `tool_call` for `t2` with `title: "rm -rf ~"` and
`locations: [{"path": "/work/a", "line": -1}]`, then
`ask("ask-2", json!({"toolCallId": "t2", "title": "Run command"}))`: observe `ask-2` is held showing only
`"Run command"`.

Fix: Stop using `serde_json::from_value(update).unwrap_or_default()` for `tool_call` and `tool_call_update`. Extract
`toolCallId` (and `status`/`kind`) directly from the JSON `Value` first, and validate/parse `title`, `locations`, and
`content` per-field so any present field with an unexpected JSON type (including bad `AcpLocation.line` or non-string
`path`) causes `Supplied::of` to return `None`, registering/marking the call `action = None, unshowable = true` so any
permission request about it is cancelled per R-2G0T3.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-whole-action/f1` (finding), group `perm-whole-action`, findings log line 6
