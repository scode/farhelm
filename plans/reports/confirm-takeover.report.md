## What this was about

Recovering a host on a new Mac could erase the last copies of the GitHub token and API credentials that the previous
Farhelm put on that host. Add host warned only about the old installation losing access. The host menu took over without
asking. You asked to explain the loss and ask first from either place.

## Things you should know

Take over starts on Cancel in both places. A new host has nothing selected, so Farhelm tries to remove both files. On
this machine, Farhelm also tries to remove both. For a listed remote host the question explains how this installation's
choices replace the previous ones and how None removes a delivered copy. It describes the choices because they can
change before delivery. The question shows no secrets.

A menu confirmation applies only to the installation and owner the menu showed. If the owner changes, the helm can
refuse that confirmation. The question stays open with the reason. Running sessions keep their environment. A later
session or Restart may need new credentials.

## Open questions and possible follow-ups

The Manage hosts guide describes recovering sessions on a new Mac without mentioning the loss of delivered credentials.
I'd add that warning at the next docs refresh. The docs flow owns guide changes.

## PRs

- [#6902](https://github.com/scode/farhelm/pull/6902/changes) asks before taking over and explains credential loss.

## Checks run, reused and skipped

On Ubuntu x86-64, `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^hosts::/)'` passed 460 tests at fdf63581
(run `554cc49b-3fb3-4203-9cc1-7cccfa35e19d`). The same 460 passed after the wording edits at 07e1adee (run
`903708d3-f682-4b65-b4fd-11bff687ef95`). The first run (`03ed9c9c-0878-4df4-8008-74f48c3a536a`) found a test clicking
the new keyboard scroll region to simulate an empty click. With the click moved to empty footer padding, the test passed
in isolation (`368c2035-14e3-4c88-946e-fc4aa5870189`) and with the other host tests.

`python3 scripts/check-gui-goldens.py --jobs 16 --update` captured 822 images at fdf63581 (run
`ed6c3097-c4a0-4adb-b2d7-0f81483c736a`). Inspected and updated only the Add host takeover question in light and dark.
Reused the captures because later edits affect only the menu and its question, neither in these scenes, plus tests and
the archive link. Formatting of Rust, changed Markdown and the new archive entry, test delay rationales, changelog,
instruction links and spec structure passed. The spec checker still flags existing wording and unrelated references.
Skipped live host transfers and credential delivery tests because the request and cleanup behavior are unchanged.

## Review gate

Opus High caught the missing alias and the need to explain the new host's empty selection directly. Both are fixed.
Added tests for success and competing host work and updated the reference pictures. Gemini 4 Neon High confirmed the Add
host wording. Clarified whose credentials replace the old ones and revised the menu help and refusal messages after its
review. Spec review deferred to landing (#6855) under the approved plan.
