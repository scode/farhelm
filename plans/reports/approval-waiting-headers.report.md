### What this was about

When several agents on one host asked for the same action, their waiting approvals looked identical. The header now
names the asking session and gives a short target when there is one. Selecting it still only opens the request.

The sidebar might call a session's host “dev sandbox” while its card showed only a generated name. The hover card and
the explanation on an unavailable session now use the recipe label. Troubleshooting details and version advice keep the
exact name where they identify a host.

### Things you should know

Two sandboxes can share a recipe. Approval cards, bulk confirmations, skip-permissions questions and Notifications
therefore show the recipe alongside the resource name or alias. An approval keeps the exact name it carried when it
arrived. Its target facts keep their original names. If the displayed requesting host changes, the 700 ms pause starts
over so an earlier press can't answer the changed card.

Hovering the host or session ID on the From line now shows the complete text even when escaping unusual characters takes
it past eight lines.

On a narrow screen, a waiting header can be taller than the list. With that header focused, End shows the host name and
Home returns to the action. A screen reader gets full session references even where the row shortens them. A bulk
question also reflects a renamed environment when a filter hides one of its sessions. That refresh changes no targets.

### Open questions and possible follow-ups

I recommend stopping here for these two reports. Reusing the same label across these surfaces worked, but a friendly
label alone cannot distinguish two machines. A separate report asks to open the requesting session directly from an
approval. That needs a decision on navigation and focus while the question is open. This plan keeps a click on the
waiting header dedicated to opening the approval.

### PRs

- [#7450](https://github.com/scode/farhelm/pull/7450/changes) shows the environment recipe on session cards.
- [#7452](https://github.com/scode/farhelm/pull/7452/changes) distinguishes waiting approvals by requester and target.
- [#7455](https://github.com/scode/farhelm/pull/7455/changes) identifies environments in confirmations and
  notifications.

### Checks run, reused and skipped

On Ubuntu 24.04 x86-64 I ran
`python3 scripts/record-test-run.py --kind development --runner nextest … -- cargo nextest run --locked -p farhelm-gui --lib -E '<filter>'`
with four threads and no retries.

- Host identity and session cards at 76247b36 passed 171/171 with
  `test(/^(hosts::identity|session_list::(environment_tests|summary_tests)|session_pane::(unavailable_tests|environment_tests))/)`
  (9faf6ee7-9d78-4e6f-b2e7-ad011f798410).
- Approvals at a47bc77e passed 191/192 with `test(/^approvals::/)` (18b3bd5a-b2c9-4ad5-8ba2-74501359912b). A visibility
  assertion required exact equality after clipping and failed on 0.00005 pixels of rounding. With the suite's existing
  bounds tolerance, the suffix and keyboard tests passed 2/2 (d49b709b-e5d4-4d4e-ac29-44c9e0ce7617). The full selection
  passed 193/193 at 6c4488f1 (6f268fd7-f393-4eeb-b2a0-50972b675d7b).
- Confirmations and notices at 0b94397f passed 406/407 with
  `test(/^(session_list::(bulk|lifecycle_tests)|launcher::yolo_tests|operations|rail_notices::)/)`
  (83c27a13-66a2-43c8-991f-1b4a111ced25). The fixture cleared the model but left an unsupported effort, so the launcher
  never reached the warning. After clearing both, that test and three hidden-row cases passed 4/4
  (0d61b551-94c3-4278-911b-8c29671d0661). The full selection passed 409/409 at 8fea05e4
  (9fa51ff5-a423-4025-9db3-2d5001722c97).
- With the host tooltip change, all 194 approvals tests passed at fefe2585 (bf393c8c-3d81-4e38-a976-058f55781a9d). The
  test extension for session IDs at 4be98582 failed to compile (ad86b7a5-a3fb-42a1-8544-4e1090e1f4c0). After I used
  literal selectors and accounted for wider tooltips, the real-text regression passed at 9ac4920d
  (77bf8717-9faf-47ca-81ce-c62034f31bea). All 194 approval tests then passed at that revision
  (bbd2c450-cc0a-4863-9dcb-e71d0bf32f51).
- After the suspension wording change I reran the first selection at 9d76e534. All 171 passed
  (308a4b4a-ea3e-4ab1-849d-7781bfacee0f).
- I reused the approval, confirmation and notice runs because the later edits on those revisions were confined to
  approval hover help (retested above) and a suspension message on session cards. I reused the golden comparison because
  no captured scene shows either tooltip or the suspending card. I skipped the full workspace suite because the changes
  are confined to the GUI and its wording.
- Formatting, sleep checks, instruction links, spec checks, changelog and effort-index validation passed. The spec
  checker reported 366 warnings.
- **Workspace Clippy failed** at 76247b36 and 8fea05e4. `cargo clippy --all-targets -- -D warnings` stopped on a
  pre-existing size difference between variants of `DirectAgentOutput` in the unchanged protocol crate. I left protocol
  work outside this GUI plan. `cargo clippy --locked -p farhelm-gui --all-targets` passed on each PR and again at
  9ac4920d with the same warning messages and locations as the earlier run at d0150936. I reused the last lint run
  because only a string and its three test expectations changed.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` at 8fea05e4 matched all 892 Linux pictures
  (9e03c4e8-a314-4a62-991d-9da2a23d0e66). These scenes cover ordinary hosts. For waiting headers I used the real text
  layout tests at full and narrow widths.

### Review gate

Independent code review found that keyboard users could miss the end of a tall waiting header and that a filtered-out
session could retain an old environment label in a confirmation. Both cases now have regression tests and fixes.

The whole stack was reviewed for spec compliance, then verified through delta reviews. I fixed the host and session ID
tooltip cutoffs and aligned the approval summaries with the detailed rules, including the reserved line that keeps the
answer buttons from moving. I corrected the tooltip test locally after review and verified it with real text layout.

The final wording review found one ambiguity. When a container is suspending, its message now says the session will
continue when it resumes, so it no longer suggests the machine running the container has to resume.

### Landing

This was the only plan in the round. Since work started, the session list gained more status details on hover, new
sorting and clearer reasons for skipping marked sessions. I kept the new details and tests alongside the environment
label. A filtered or reordered list still uses the original targets for a bulk action. The new connection and
environment diagnostics retain their recovery advice. The template, chat, transcript and records changes did not affect
approvals.

The independent comparison with main and the full three-part review covered the rebase and approval safeguards. The
review caught a display problem. “Always allow” help names the requesting host twice. A long container name could push
the exact name and the limits of the permission past the eighth line. The card itself still explained the limits. I
removed that line cutoff and added a test that measures the visible text with real fonts. The wording and what the
permission allows are unchanged. The tooltip still has to fit inside the window, so exceptionally long escaped names can
exceed the available height. That limit applies to all help and changing it would be a separate layout decision.

Two fresh reviewers checked the correction and its regression test. Both passed it. I also corrected line wrapping in
the release drafts, a test import and a test reference.

The SSH worker was unavailable. I used Ubuntu 24.04 x86-64 Boat workers with four nextest slots and zero retries.

- `python3 scripts/record-test-run.py --kind development --runner nextest …` with
  `cargo nextest run --locked -p farhelm-gui --lib -E '<filter>'` and
  `test(/^(session_list|session_pane|approvals|hosts|rail_notices|operations_tests|launcher|layers)::/)` passed 3,640
  tests at c7c2b8fd (3ddc39c8-6714-4f2f-ae94-bb649631b766). I reused the non-approval results because only approval help
  changed at runtime. The same command with `test(/^approvals::/)` passed 195 tests at 58aaf94a
  (ab29dbc1-75b8-4e2b-a198-14411cd0e91b).
- `python3 scripts/record-test-run.py … -- python3 scripts/check-gui-goldens.py --jobs 16` matched all 892 pictures on
  both trees (913201d1-9c65-4e77-87e3-de8b10c9b2c7 and 99d6304f-814d-4f1a-b039-4b42f02e115b). The pictures don't show
  the long grant tooltip, so the layout test checks it directly.
- After correcting the wraps flagged by rustfmt and dprint, both passed. Diff, sleep, instruction, TODO, changelog and
  spec checks passed. The spec checker reported 367 warnings. Two older plans cite a missing instruction heading. I
  skipped workspace tests and a repeat of the workspace lint because the rebase changed only GUI integration and the
  protocol lint issue described above is unrelated. CI runs on demand.
