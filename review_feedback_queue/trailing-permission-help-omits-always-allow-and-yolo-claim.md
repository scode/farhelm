# Permission help drops "always-allow answers" (R-X68AF) and states YOLO as a runtime claim rather than classification (R-PE5YE)

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

The shared permission help for launcher and session-row permission shields dropped "always-allow answers" from the
Guarded-mode caveat and changed the YOLO shield text from Farhelm's classification ("treats this launch as
bypassing...") to an unqualified claim ("runs with approval and sandbox checks bypassed") even for custom or YOLO-only
agents.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### permission_help drops 'always-allow answers' (R-X68AF) and states YOLO bypasses checks rather than Farhelm's classification (R-PE5YE)

Reviewer record `copy-launcher-and-templates/l4` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/permission/words.rs:103`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (neither change weakens a security guard or misleads a user into an unsafe action: the caveat
  still warns Farhelm cannot guarantee what the agent allows and lists allow rules/hooks/plugins/sandbox/mode
  changes/updates, and the YOLO wording is conservatively strict rather than understated)
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In commit 6add9ae0fa3031f713300ec3e064f2615a818e5d, crates/gui/farhelm-gui/src/permission/words.rs changed two parts of
permission_help (which feeds both the launcher's ? help per R-5TBDD and session-row permission shield descriptions via
crates/gui/farhelm-gui/src/session_list/row_marks.rs:205):

1. Lines 116-119 removed 'always-allow answers' from the Guarded caveat and weakened 'can loosen it' to 'can all change
   the behavior'. CONTRACT/session-status-row.md R-X68AF explicitly requires that every guarded hover 'explains that
   allow rules, hooks, plugins, always-allow answers, sandbox settings and in-session switches can loosen it, and that
   agents may change behavior between versions.'
2. Line 103 changed Some(LaunchPermission::Yolo) from "YOLO: Farhelm treats this launch as bypassing approval and
   sandbox checks" to "YOLO: runs with approval and sandbox checks bypassed". CONTRACT/session-status-row.md R-PE5YE
   states 'The YOLO hover describes Farhelm's classification and shows the recorded command.' Because row_marks.rs:205
   uses permission_help for all agent launches (including Custom agents and YOLO-only harnesses like Pi/OpenCode/Cursor
   where Farhelm classifies the launch as YOLO without inspecting a custom agent's checks), the rewritten text states an
   unqualified runtime claim rather than Farhelm's classification. (Note: AntigravityAcp's guarded_mode wording at
   words.rs:168-171 was also checked against CONTRACT/harness-antigravity.md R-X38P6 and R-BEGHB and accurately reflects
   Antigravity's auto mode.) Verify by comparing crates/gui/farhelm-gui/src/permission/words.rs:103,116-119 with
   CONTRACT/session-status-row.md R-X68AF and R-PE5YE. Fix by restoring 'always-allow answers' and 'loosen' wording (or
   updating R-X68AF if intended) and restoring classification phrasing for YOLO in permission_help (or aligning
   R-PE5YE).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-launcher-and-templates/l4` (finding), group `copy-launcher-and-templates`, findings log line 10
