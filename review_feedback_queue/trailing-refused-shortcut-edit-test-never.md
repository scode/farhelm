# The refused shortcut edit test never checks the number-key binding it asks to change

Reviewed commit: 58ea88627efd9f0093b55f5afada4c9167bad272

## TLDR

The test could pass if Farhelm reassigned a shortcut while telling the agent the edit failed.

## Details

Review launch-4/l6 at 58ea88627efd9f0093b55f5afada4c9167bad272

Source only. crates/farhelm-helm/src/agent_requests.rs:16738-16748 asks only to set key 1 on legacy. The helper at
:16475-16509 promises no store change but compares launch_templates() alone. The shortcut is a preference
(store.rs:6917, agent_requests.rs:3932), independent of the template fields. The caller never checks it afterward.
Compare TemplateBindings::from_preferences before and after the refusal as well. The successful shortcut test at :17704
exercises a separate path.

Suggested bucket: other, test omission. Current validation returns before binding changes at :3922-3933. Confidence:
confirmed by source.

Possible coverage: none
