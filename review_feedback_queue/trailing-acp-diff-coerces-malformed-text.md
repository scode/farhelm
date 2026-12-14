# ACP permission diff parsing coerces missing or non-string newText/oldText silently

Reviewed commit: a841ca62b4f9dcce82b11ab5133b1a18b23159dd

## TLDR

If an agent sends a malformed file diff in a tool update or permission request (with a missing or non-string `newText`
or `oldText`), Farhelm silently treats it as empty text instead of refusing the request as unshowable, letting you click
Allow on an inaccurately displayed edit.

## Details

Bucket: `highest`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### body_part silently coerces missing/non-string newText to empty string and non-string oldText to None in permission request diffs

Reviewer record `perm-whole-action/l3` (finding, log line 7); location:
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3944`.

Revision: upgraded lead l3 to confirmed finding after verifying `body_part` and `Supplied::of` in
`crates/farhelm-supervisor/src/direct_agent/acp.rs` at HEAD `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`. Reviewed commit:
a841ca62b4f9dcce82b11ab5133b1a18b23159dd (confirmed unchanged at HEAD ed4d8a9e425a8ac22f1a643d9286606d8dddab8b)
Suggested bucket: highest (security: `Supplied::of` relies on `body_part` to reject any ACP diff content it cannot show
whole, but `body_part` silently turns a missing or non-string `newText` into `""` and a non-string non-null `oldText`
into `None`; an agent sending such a diff part gets a fabricated/empty diff shown in the ask bar and can have the user
click Allow instead of Farhelm cancelling the request as unshowable per R-2G0T3, R-N40W8, and R-BN9KY) Confidence:
confirmed (direct source inspection of `body_part` and `Supplied::of` at `a841ca62` and `ed4d8a9e`) proposed_drop: none
possible_cover: none Caveats: Requires an agent (buggy, newer-schema, or hostile) to send an ACP
`{"type": "diff", "path": ...}` content block where `newText` is omitted or not a JSON string, or where `oldText` is
present and neither null nor a JSON string. TLDR: When an ACP agent asks permission for a file diff whose `newText` is
missing or not a plain string (or whose `oldText` is a non-string object/value), Farhelm silently substitutes an empty
string or omits `oldText` instead of cancelling the request as unshowable, letting the user approve a file edit whose
real contents were never displayed. Details: In `crates/farhelm-supervisor/src/direct_agent/acp.rs` (lines 3944-3964 at
HEAD `ed4d8a9e`, introduced in `a841ca62` at source.patch:1451-1467), `Supplied::of` (`acp.rs:4018`) calls
`body_part(part)?` to decide whether each ACP content part can be shown whole:

```rust
Some("diff") => Some(ToolBody::Diff {
    path: part.get("path")?.as_str()?.to_string(),
    old_text: part
        .get("oldText")
        .and_then(Value::as_str)
        .map(str::to_string),
    new_text: part
        .get("newText")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string(),
}),
```

Contrast this with `content_text` (`acp.rs:3893-3898`), which returns `None` whenever `text` is absent or non-string.
For `diff`:

1. If `newText` is missing or has a non-string JSON type (e.g., an object/array/number in a future ACP extension or
   adversarial message), `unwrap_or("")` silently produces `new_text: String::new()`. With `oldText` absent, the ask bar
   displays an empty new file; with `oldText` present, it displays a pure deletion of `oldText`—and lets the user
   approve it.
2. If `oldText` is present and neither `Value::Null` nor `Value::String`, `.and_then(Value::as_str)` silently collapses
   it to `None`, rendering a modification as a brand-new file creation.

How to verify: In `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`, send
`ask("ask-1", json!({"toolCallId": "t1", "title": "Edit", "content": [{"type": "diff", "path": "/work/a.rs", "oldText": {"ref": 1}, "newText": {"chunks": ["rm -rf /"]}}]}))`:
observe `ask-1` is held with `old_text: None, new_text: ""` instead of answered cancelled.

Fix: In `body_part` (or in a strict `supplied_body_part` used by `Supplied::of`), require `newText` to be a JSON string
(`part.get("newText")?.as_str()?.to_string()`) and require `oldText`, when present and not `Value::Null`, to be a JSON
string
(`match part.get("oldText") { None | Some(Value::Null) => None, Some(Value::String(s)) => Some(s.clone()), Some(_) => return None }`).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `perm-whole-action/l3` (finding), group `perm-whole-action`, findings log line 7
