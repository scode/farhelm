## What this was about

Settings gave unhelpful advice when a custom agent command or a list of file types was refused. Add tunnel could stop
working without saying why. A disconnected view made it sound as if the agent had stalled. All five reports still
applied.

## Things you should know

- `custom-command-refusal-misleads.md` — The command field and its error explain that the program name or path cannot
  contain spaces. A wrapper script can supply arguments. Farhelm still rejects a pasted trailing space.
- `custom-agent-page-lacks-docs-link.md` — The registration page links to the custom agents guide. Screen readers can
  now read the adjacent warning that custom agents always run as YOLO. Confirmation rules are unchanged.
- `file-types-error-names-field.md` — The error names File types and keeps the offending entry. It explains commas and
  using just the final extension, such as gz for tar.gz. The same extensions are allowed.
- `stall-notice-blames-terminal.md` — Terminals and chat explain that the view fell behind and offer Reconnect. The
  program may already have exited. Reconnecting is still manual and extra details from the host remain visible.
- `tunnel-limit-greys-add-button.md` — Add tunnel explains the 32-tunnel limit per host. Below the limit it says when a
  pending save is holding up another addition.

## Open questions and possible follow-ups

No other report was resolved. One more small pass on the tunnel form looks worthwhile. Keeping port labels visible and
naming the row with an invalid port would help with long lists. Those are separate reports outside the five selected
here. The five fixes use existing controls and need no new shared component.

## PRs

- [#7019](https://github.com/scode/farhelm/pull/7019/changes) clarifies settings errors, tunnel limits and stalled
  views.

## Checks run, reused and skipped

- Recorded Linux `cargo nextest run --locked -p farhelm-gui -p farhelm-proto --lib` filtered to settings, tunnels,
  command and extension validation, terminal attachments, chat disconnects and the stall message. All 911 selected tests
  passed (`43e2d189-8aec-4214-994c-3b41cf7a9ddd`) and all 912 passed after the review fixes
  (`8ba8d3e9-671f-49ad-90f4-f4a2e177e3ae`).
- Recorded `check-gui-goldens.py --update` captured 822 pictures (`6c02a5b0-a1d7-4f47-96aa-f1531a627529`). I inspected
  and published the 18 custom agent and two terminal status changes.
- After adding the spoken warning, the recorder rejected one filter before starting. The corrected registration test
  passed (`a705cd56-ae9d-479e-9aa6-0d0f214e8133`). The connection ended early. I retrieved the completed worker summary
  and test output and verified the exit status.
- All 23 command and file type tests selected after wording review passed on the final tree
  (`d58c5112-ff0d-4161-9a5d-ba2427b71a4c`).
- Formatting, whitespace, changelog, instruction, test-delay, TODO and spec checks passed after retrying interrupted
  commands. The spec checker reported 376 warnings and no errors.
- Reused the remaining tests and pictures from `6106f6ee` because the new accessible label and two error messages leave
  other controls unchanged and neither error is shown in the pictures. Skipped the rest of the workspace and end-to-end
  suites because the changes leave launch, save, connection and permission behavior intact.

## Review gate

Opus found no blocking issue. I clarified command and file type help, simplified how the stall message keeps extra
details and covered the guide and tunnel help. All three parts of the whole-stack spec review passed at `62fc6974`. One
reader spotted the existing screen-reader gap in the warning. I fixed it and the independent delta review passed at
`773f44fe`. The final wording review led to two corrections, verified locally at `2381c2bf`. The size error now explains
when formatting puts the list over the limit. The wrapper advice applies to both adding and editing an agent.
