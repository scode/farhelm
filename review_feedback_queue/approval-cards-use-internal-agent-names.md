# Approval cards name agents by internal words such as antigravity-acp and by custom agent IDs

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to start a session and the card says "Agent: antigravity-acp". The launcher offers "Antigravity" and
"Antigravity (Farhelm)", which are different, and nothing in the app links "acp" to either. An old Grok shows as "grok",
which looks like the current one, but the app calls it "Grok (old)" and calls the current one "Grok Build 2.x". For an
agent the user registered, the card says "custom" and its registration ID, and never the name the user gave it. The user
has to guess what they are approving.

## Details

Bucket: `other`. The command on a launch card lets an experienced user work it out, and Claude and Codex read well.

`launch_facts` passes the agent and the declared agent through `word`, the serialized spelling
(`crates/gui/farhelm-gui/src/approvals/model.rs:831` and `859`), and shows a custom agent's ID (`832-834`, `860-862`).
`template_facts` (`886-985`) does the same. The product names are in `crates/farhelm-proto/src/launch.rs:209-227`, and
the shell row of the same function already uses them (`model.rs:825`). The comment on `word` (`999-1005`) says that the
launcher uses the same word, which is not so for these agents. `harness::custom_name`
(`crates/gui/farhelm-gui/src/harness.rs:23`) looks up a registered agent's name; the card builder does not have the
registrations today.

A fix uses `harness::name` in those places, shows a custom agent's own name with the ID only as extra detail, and
corrects the comment. Tests in `approvals/model_tests.rs` pin the present words.

Confidence: confirmed from source.

Coverage: no rule or queue item found that specifies these words.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
