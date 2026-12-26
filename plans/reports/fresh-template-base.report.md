## What this was about

A template that named an agent but omitted permissions could silently reuse YOLO from an earlier launch. It could also
reuse a wrapper command and run on the open session's machine or in a recently used folder.

You chose the same starting point for all five direct shortcuts. Command-J, a template sequence outside New, the
lightning button, a number shortcut and the switcher's Quick Launch row now start in the home folder on the machine
running the helm, with the chosen agent's own default permissions and no wrapper.

## Things you should know

A template can still set any of those choices. If only the host changes, the folder defaults to home there. Later
templates keep earlier choices unless they override them or the new agent cannot use them. An incomplete launch opens
New with those choices intact. Host confirmation and what a successful launch remembers are unchanged. Some agents
default to YOLO.

A sequence inside New edits the visible form. Picking from the switcher's templates section also opens ordinary New for
editing. Both still use New's usual defaults.

## Open questions and possible follow-ups

The launch templates guide still says direct launches follow the open session and recent folders. The next docs refresh
should correct “What a direct launch fills in”. Code plans leave that page to the docs flow.

Only tests now supply a hidden draft that waits for folder history. I kept that behavior because this plan explicitly
preserves the rule for drafts that depend on history. Removing it would require retiring that rule separately.

## PRs

- [#6884](https://github.com/scode/farhelm/pull/6884/changes) fixes direct template defaults and closes the report about
  inherited approvals.

## Checks run, reused and skipped

Both runs used Ubuntu x86-64 and
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^templates::|^launcher::|^main_view_tests::|^switcher::/)'`.
The recorder IDs were `9377912b-a80c-4155-b05d-6e6b235aa9ab` before review fixes and
`e9749a2f-40c8-40c9-8041-d5c48c1be060` at f90332ef.

All 1,459 selected GUI tests passed before and after review fixes. They compare the five shortcuts with ordinary New,
including prior YOLO, explicit overrides, custom agents, sandbox placement, delayed replies and refused launches. Reused
the second run at f90332ef because the last edit only added the PR link to the archive. Rust formatting, test delay
checks, changelog format, instruction links and spec structure passed. The spec checker reported 385 warnings. Markdown
formatting passed for changed text. Checking the entire archive also flagged older entries, which I left untouched.
Skipped screenshot comparisons and unrelated suites because no drawing or backend code changed.

## Review gate

Opus High found no blocking bug. I extended the sandbox and custom agent checks, clarified which switcher action
launches, made the choice of defaults explicit and corrected stale descriptions. Spec review deferred to landing
(#6855). Skipped the wording review because no in-app text changed.
