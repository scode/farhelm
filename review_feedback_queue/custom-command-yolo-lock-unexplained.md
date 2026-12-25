# Declaring a custom agent for a command flips the YOLO answer to Yes and locks it without a reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On the Command tab a user answers "Runs in YOLO mode" with No, then sets Agent type, further down, to Custom or to one
of their registered agents. The answer above jumps to "Yes (YOLO)". Clicking No does nothing, and its label looks as
available as before. Its help still says "This command keeps safety checks or approval prompts enabled". Nothing says
which field changed the answer or why.

On a host that asks before YOLO launches, Farhelm then asks "You marked this command as running in YOLO mode", although
this user marked it No.

## Details

Bucket: `other`. The answer shown is the one that is used, and it affects labels and questions rather than how the
command runs.

`effective_command_yolo` (`crates/farhelm-proto/src/launcher.rs:841-847`) returns true for any custom agent declaration.
The radios show that value and disable No (`crates/gui/farhelm-gui/src/launcher/view.rs:2410-2435`), keeping both
options' ordinary help and the row's help, "Farhelm trusts your answer", which is untrue in this state. The Agent type
handler in the same function sets no notice. A disabled plain radio dims only its circle and keeps its words in normal
ink (`components/radio_group.rs:1240`), and a disabled option leaves the Tab order, so a keyboard user cannot reach its
help. The user's own answer is kept and returns when another agent type is chosen.

The launch carries the forced answer, so the helm asks on it, and `launcher/yolo.rs:79-82` words the reason as the
user's own marking.

The explanation exists elsewhere: the Agent tab says "Custom agents always count as YOLO", the constant
`CUSTOM_COMMAND_YOLO_REQUIRED` says "custom agents always run in YOLO mode" for template refusals, and the docs page on
custom commands says the answer is fixed.

Verify: answer No on the Command tab, choose Custom as Agent type, and read the radios, their help and the YOLO
question.

Fix: while the declaration forces the answer, draw a line under the row such as "Custom agents always count as YOLO",
give the disabled No that reason, dim its words, and use the same reason in the YOLO question.

Possible cover: R-XR5J9 (`CONTRACT/harness-custom.md`) and R-TFMRJ (`CONTRACT/session-creation.md`) say that the
declaration counts as YOLO and supplies the answer. They do not say that the user need not be told.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
