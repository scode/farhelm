# A refused uninstall that removed nothing also says the uninstall is incomplete

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If something is still running a kept Farhelm version, uninstall on a Mac correctly refuses and removes nothing. On the
same screen it also says the uninstall is incomplete and talks about what is left over, as if part of Farhelm had been
removed. The two messages contradict each other.

## Details

Bucket: `other`. Misleading text beside a correct refusal; no loss was shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/src/uninstall.rs:200`

`run_with_inputs` (`crates/farhelm/src/uninstall.rs:181-211`, error branch at 191) treats every Err from
`remove_app_locked` as a partial removal and appends the 'Uninstall is incomplete' text (198-202). But
`remove_app_locked` (230) returns errors before any mutation: `hold_versions` refusals (264, texts at 266-283, each says
'nothing was removed'), opening Contents, and `mark_removing`. Refusals raised earlier, in `lock_and_recheck`, return
through ? at line 181 and print no such text, so the same kind of refusal is reported two different ways. R-T36TS
separates 'refused before changing anything' from 'stopped partway'; R-0SAFR forbids reporting results that did not
happen; R-697Z8 says a version in use refuses with nothing removed. The Trash advice is conditional on the command being
gone, so a careful reader is not told to trash a working app. Route: any running program holding
`Contents/Versions/<v>/farhelm` at `farhelm uninstall` (for example a session still in its shell startup, whose keeper
holds the version, or a farhelm command in another terminal). Verify:
`a_version_in_use_refuses_naming_it_and_removes_nothing` discards the output buffer, so it does not see this. Fix: take
the version locks and write the removing record outside the block whose failure is reported as incomplete, or have
`remove_app_locked` report whether removal started.

Reviewer's suggested bucket: other (misleading text, no loss shown). Confidence: confirmed from source.
