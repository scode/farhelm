# An agent's template delete removes the quick launch mark and number key without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user asks an agent to change a launch template that is on number key 3 or marked for quick launch. For some changes
the agent has to delete the template and create it again, as its instructions say. The user allows both cards. The
template looks the same afterwards, but the key and the mark are gone. The delete card listed the template's settings
and said nothing about shortcuts. Later the key does nothing useful, and nothing explains why. When an agent changes a
shortcut directly, the card does spell it out.

## Details

Bucket: `other`. A shortcut takes a few clicks to set again.

`delete_template_for_agent` builds the card from the name, the fields and the host only
(`crates/farhelm-helm/src/agent_requests.rs:3642-3679`). The delete clears the bindings in the same transaction
(`crates/farhelm-helm/src/store.rs:6966`). The advice to delete and recreate a template to clear a setting is at
`crates/farhelm/src/agent_instructions.rs:225-227` and does not mention shortcuts. The listing does show the agent the
current mark and key, so a careful agent can restore them. An agent's delete has no Undo.

A fix puts the template's mark and key on the delete card, such as "Also removes number key 3", and tells agents to set
them again when they recreate a template.

Confidence: confirmed from source for the clearing and the omission. That an agent forgets to restore the shortcut is
likely.

Coverage: `R-XXCZZ` specifies that a delete clears the bindings, an agent's delete included. `R-Z7K9Q` says that a
delete card shows the template. Neither says that the shortcuts may be left out.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
