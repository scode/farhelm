# Changing a template's command through an agent keeps the old resume command

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A command template holds a start command and a matching resume command. A user asks an agent to switch it to another
model. The agent changes the command. The card lists the whole template, the old resume command included, with nothing
to show that it is unchanged or no longer fits. Sessions start on the new model. Days later the user restarts one, and
it comes back on the old model.

## Details

`merge_template_fields` (`crates/farhelm-helm/src/agent_requests.rs:3996-4055`) keeps every field the edit does not set,
`resume_command` among them. The caller already guards the neighbouring field: `--command` is refused without `--yolo`
or `--no-yolo`, because keeping the old answer "would carry 'not YOLO' over to a command nobody said it about"
(3476-3485). The resume command has no such check. The agent is unlikely to notice, since the listing shows only "resume
command (set)" and the confirmation says only that the template was changed. The manual does not mention the pair.

Fix: when an edit gives `--command` and the stored template has a resume command, require `--resume-command` or
`--no-resume-command`, or say in the answer that the old one was kept. `template-resume-edit-keeps-yolo-answer.md`,
planned in `approval-cards-tell-everything`, is the reverse case, where only the resume command changes.

Suggested bucket: `other`, because the card shows both commands and a second edit corrects it. It is close to `high`,
since the wrong command runs without a message, long after the edit.

Confidence: confirmed from source.

Possible cover: R-FVC4K ("sets only the given fields") specifies the merge and R-WVMVV that an edit cannot unset a
field. Neither addresses a resume command that no longer fits.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
