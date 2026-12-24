# A nested Grok or Codex can overwrite the session agent's waiting conversation report

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm's background process on a host is down. In a Grok session the user starts a new conversation, and then a second
Grok is run inside that session. The second one's note replaces the first one's on disk. When Farhelm returns it rejects
the second note and never sees the first, so Restart goes back to the old conversation.

## Details

Bucket: `other`. It needs the supervisor down, a conversation switch and a nested run of the same agent before it
returns. Restart then resumes the conversation the user left, and both conversations survive in the agent's own files.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-status-2/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover for triage: R-H7ARM says such a runtime 'can take the slot within one pass
or across an outage. The existing pin can refuse it when applied.' Only its summary says '(accepted gap in detail)'; the
detail neither accepts losing the session agent's own report nor gives a reason. TODO.md's "Keep a nested Grok from
erasing the session's conversation switch" describes the Grok half in full and wants it fixed, but it is not in the
`Planned` bucket, so it does not count as cover. The Codex half is in neither: that TODO entry says Codex is not
affected.

Location: `crates/farhelm-supervisor/src/hook_report.rs:321`.

write_report (crates/farhelm-supervisor/src/hook_report.rs:321) renames into a slot chosen only from the vendor and the
event (conversation_report_slot, crates/farhelm-supervisor/src/agent_kind/mod.rs:2861). Who wrote the report is judged
only when it is drained, after the earlier report is gone. The nested process is refused by the stored pin (grok.rs,
PinDecision::Refuse) and the report is deleted. Later events do not repair it: Grok's UserPromptSubmit and Stop can only
enrich the selected conversation (R-J5WYD; GrokLocator::merge_report), and Codex's Stop only confirms the same runtime
(R-EFH4B). Only another SessionStart from the session's agent does. Claude, Muse and Antigravity recover at the next
Stop, which selects.

Who can write the nested report: Grok's hook files are global to the user once set up (R-HR0F4), and a nested process
inherits the session's report destination. For Codex the hooks are in the launch's own profile (R-T7RS3), so a nested
Codex reports only if the user's own configuration or command line gives it a reporting hook; that route is narrower.

Fix: keep a report from being replaced by one from a different process while it is unjudged, for example by naming the
slot after the reporting process and bounding the count, or have the hook leave a waiting selection alone when the
waiting one's writer is its own recorded ancestor.

Suggested bucket: other. It needs the supervisor down, a conversation switch, and a nested run of the same agent before
it returns; both conversations survive in the vendor's own files. Confidence: confirmed from source; not executed.

possible_cover: R-H7ARM. R-6HGQG promises such reports are applied on return, subject to the harness parts' limits;
R-WVNE3 promises it for Codex. R-Q6EV7 lists the accepted exceptions and this is not among them.

The reviewer proposed a drop under R-H7ARM (crates/farhelm-supervisor/src/service/capture/CONTRACT.md), detail: "A
nested runtime that carries no sub-agent marker (a second Grok started inside a Grok session, or any `agy` run inside a
Farhelm session, whose user-installed hooks are global) can take the slot within one pass or across an outage. The
existing pin can refuse it when applied." The summary calls this an accepted gap. Against the drop: the detail never
says the session agent's own report is lost by it, and gives no reason for accepting that.

`TODO.md` has an entry for the Grok half, "Keep a nested Grok from erasing the session's conversation switch", with
possible fixes. It says Codex is not affected because Farhelm adds its reporter to the one launch it builds; the Codex
route above therefore needs the user's own configuration or command line to give the nested Codex a reporting hook. A
fix should remove that entry.
