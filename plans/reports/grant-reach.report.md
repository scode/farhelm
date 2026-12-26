## What this was about

An agent asks to rename one session. If you choose **Always allow from …**, agents on that host can also manage sessions
on other machines and change or delete launch templates. The button named the host, but you had to look in settings to
find out how much access you were giving it. You asked to have that explained before the choice.

## Things you should know

The approval dialog now describes each lasting choice it offers and names the switch under Permissions in the requesting
host's settings that turns it off. The same-host choice excludes other hosts and templates. Public and local-network
links each have their own permission. The permissions themselves haven't changed.

The request identifies the host but doesn't say whether it's a sandbox or container tied to a session. The explanation
therefore describes both cases. Confined agents still can't manage sessions elsewhere. In a small window you may have to
scroll above the answer buttons to read all of this.

## Open questions and possible follow-ups

A confined agent may still get two Always allow choices with the same effective reach. Removing one would change the
available answers. That's a separate open finding, outside this wording change.

## PRs

- [#6893](https://github.com/scode/farhelm/pull/6893/changes) explains lasting permissions in approval dialogs.

## Checks run, reused and skipped

- Recorded `cargo nextest run --locked -p farhelm-gui -E 'test(approvals::)'` on Ubuntu x86-64. Three tests assumed a
  shorter request (4e00e8d6-dbba-433d-98fb-8d8b759bcb02). After adjusting the fixtures, only those three ran and passed
  (focused control, prompt lines and stable position) (c86420ed-0041-440d-be74-361fa3f2fc65). Another full approval run
  found a disagreement at the scroll indicator's one-pixel boundary (3e13b124-b449-4276-99ea-9b80b74410d6). The isolated
  more-below test confirmed exactly one pixel (5504f9b4-bb70-40a5-9a6c-58e4456a4c52) and passed after aligning the test
  with the indicator's existing tolerance (d8ff7292-a45b-49c3-800f-61d19c3e8492).
- All 147 approval tests passed before and after the wording review (4bf748ae-1c92-40b7-844c-6bc877707d28 and
  699641d7-8efd-43a8-b94d-6041a7bf72d9).
- Ran two recorded full GUI screenshot updates with `python3 scripts/check-gui-goldens.py --jobs 16 --update` on Ubuntu
  (ae152c60-5868-4026-bbc5-1f90fbccc1b2 and 86446473-5d8d-4dd2-9de7-33747686d5b8). Inspected all 16 changed pictures
  from the final render, including narrow dialogs and the terminal with an approval covering a link.
- Rust formatting, changed Markdown including the new archive entry, test delays, changelog format, instruction links
  and spec structure passed. The spec checker reported 385 warnings. No earlier work was reused. Skipped native macOS
  and unrelated suites because the change affects shared dialog text and layout. The permission checks didn't change.

## Review

Spec review deferred to landing (#6855). Opus High flagged the space used by the explanations, screenshot coverage,
permission exceptions and how the release note described the change. The descriptions now use the smaller text used for
permissions, and the template examples no longer offer a session-only choice. An independent review checked the
one-pixel test correction. The final Neon High review led to five wording changes, including naming the requesting host
and explaining how to undo each choice.
