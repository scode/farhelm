# note_report clears CallRef::unshowable on body-only updates even when locations caused unshowable

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd

## TLDR

When a tool call has unshowable file paths and later sends a body-only update, Farhelm still cancels its permission
prompt safely but shows the wrong reason in the cancellation warning.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### note_report clears CallRef::unshowable on body-only updates even when locations caused unshowable

Reviewer record `perm-whole-action/l4` (finding, log line 8); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3119`.

Revision: narrowed lead l4 to confirmed finding for `note_report` clearing `CallRef::unshowable`; the second question in
l4 (`AcpDriver::restore` validating `PermissionWait::details`) was verified to be present at `acp.rs:1117-1142` (though
with a separate gap for filtered-out options when `details` is `None`, tracked separately if confirmed). Reviewed
commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd (confirmed unchanged at HEAD ed4d8a9e425a8ac22f1a643d9286606d8dddab8b)
Suggested bucket: other (diagnostic wording bug only: the call's `action` stays `None` and the permission request is
still cancelled, so there is no security or data-loss impact, only a misleading cancellation warning) Confidence:
confirmed (direct source inspection of `note_report` at `a841ca62` source.patch:1281-1293 and HEAD `ed4d8a9e`
`acp.rs:3115-3128`) proposed_drop: none possible_cover: none Caveats: Only affects the warning text when a running call
first reports an unshowable `locations` field (e.g., NUL in path, path > 4096 bytes, or > 512 locations), then receives
a partial `tool_call_update` that replaces `content` without replacing `locations` (or `title`), and is then asked about
by `session/request_permission`. TLDR: If a running tool call has an unshowable file path and later receives a
content-only update, Farhelm still cancels any permission request for it, but the warning falsely reports that Farhelm
did not keep earlier details rather than that earlier details held something Farhelm cannot show. Details: In
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3115-3128` (and `a841ca62` source.patch:1281-1293):

```rust
fn note_report(&mut self, id: &str, base: Option<&CallAction>, fields: &ToolCallFields) {
    match Supplied::of(fields) {
        None => self.keep_action(id, None, true),
        Some(supplied) => {
            let unshowable = supplied.body.is_none()
                && self.state.calls.iter().any(|call| call.id == id && call.unshowable);
            self.keep_action(id, CallAction::merged(base, &supplied), unshowable);
        }
    }
}
```

`Supplied::of` returns `None` (setting `call.unshowable = true`) for EITHER unshowable `locations` (NUL byte,
empty/overlong path, > 512 locations) OR unshowable `content` (e.g., image/terminal, bad diff path, > 512 parts). Yet
the `Some(supplied)` arm clears `unshowable` whenever `supplied.body.is_some()`, ignoring whether `locations` was also
replaced. When `locations` was unshowable and a subsequent update supplies only `content` (leaving `base` as `None` and
`CallAction::merged` returning `None`), `call.unshowable` flips to `false`. A subsequent permission request is still
cancelled, but `handle_permission_request` (`acp.rs:2664-2668`) emits
`"about a tool call whose earlier details Farhelm did not keep"` instead of
`"about a tool call whose earlier details hold what Farhelm cannot show"`, contradicting
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `R-2G0T3` ("a running call whose action was not kept, told
apart from one whose earlier report held content Farhelm cannot show").

How to verify: Start `t1` with `locations: [{"path": "/work/a\0b"}]`, send `tool_call_update` for `t1` with
`content: [text_part("ok")]`, then send `ask("ask-1", json!({"toolCallId": "t1"}))` and check the warning text.

Fix: Keep `unshowable` true whenever `CallAction::merged(base, &supplied)` is `None` and the call was already
`unshowable` (since `keep_action` already clears `unshowable` automatically whenever `call.action.is_some()`—which
requires `title`, `locations`, and `body` all to be supplied—or whenever `!call.running`). Alternatively, only clear
`unshowable` when BOTH `supplied.body.is_some()` and `supplied.locations.is_some()`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-whole-action/l4` (finding), group `perm-whole-action`, findings log line 8
