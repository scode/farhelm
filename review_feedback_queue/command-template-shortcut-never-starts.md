# A command template can be marked for quick launch though it can never start by itself

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user makes a template with only a command and saves it. The editor invites them to mark it for quick launch, and once
it is marked says that the shortcut "starts a session from this saved template".

It never does. Each press opens New with the command filled in, because Farhelm needs to know whether the command runs
in YOLO mode. The editor does not say that an answer is missing, or that the field to add is the one called Approvals.

## Details

Confidence: confirmed from source that the editor promises it, that the launch is refused, and that New opens. Where New
shows the reason was not traced.

`quick_launch_eligible` (`crates/farhelm-proto/src/launcher.rs:473-478`) asks only for a command that is not blank.
`quick_state` (`crates/gui/farhelm-gui/src/templates/editor.rs:1203-1231`) turns that into the promise. The launch is
refused with "Choose whether this command runs in YOLO mode before launching" (`launcher/request.rs:380-384`). Because
the template counts as complete, the banner about missing settings does not appear either. New is opened by
`launcher/view.rs:463-501`. A declared custom agent answers the question by itself and is not affected.

Fix: count a missing answer as incomplete, which also brings the banner, or have the editor say "Add Approvals so this
can launch without asking".

Bucket: `other`. New opens with everything else filled in, so one more choice starts the session.

Coverage: `R-W7W3F` specifies that a command template needs only a nonblank command to be marked or launched directly.
It gives no reason for the promise that then fails, and a fix that changes eligibility must change that rule.
`incomplete-marked-template-help-promises-launch.md` is about templates that fail the eligibility check. This one passes
it, so that fix does not reach it.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
