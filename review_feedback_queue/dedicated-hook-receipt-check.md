# Uninstall labels a non-directory as a Farhelm Antigravity plugin folder and advises deleting it

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

When a file occupies the expected Antigravity plugin folder path, uninstall says Farhelm set up a plugin folder there
and tells the user to delete it.

## Details

The reviewer confirmed the deletion advice. A file at that path can belong to the user, so following the advice could
discard work. Lower this if the instructions cannot apply to a user file.

### Source from `uninstall/l4`

Change under review: 94cefe745f8470ce946f536d68330fd5f44e3285 (#6387)

Location: `crates/farhelm-proto/src/lib.rs:2203-2209`

crates/farhelm-supervisor/src/agent_kind/antigravity.rs:22-34 refuses to set up the plugin at a non-directory. Local
detection in crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs:90-104 and remote detection in
crates/farhelm-helm/src/provisioning/service.rs:2843-2848 check only existence. Trace that non-directory case through
crates/farhelm-proto/src/lib.rs:2203-2209 to see the unconditional attribution and deletion advice. Check the type in
both detectors and describe an unexpected item without attributing it to setup or recommending its deletion. Revising
the prior candidate because the incorrect diagnostic stands independently of whether anyone follows it. The earlier Grok
observation is unchanged.

Suggested bucket: other. The established consequence is misleading manual cleanup advice. No automatic deletion by this
guidance or actual loss is established.

Confidence: confirmed by source inspection for the diagnostic.

Possible cover: R-HR0F4, CONTRACT/harness-grok.md:131-136 says “Opt-in hook setup may replace the whole Grok file, and
the Antigravity removal instructions may tell the user to delete the whole folder.” That covers a dedicated plugin
folder. It does not establish that a non-directory is a folder created by setup.

Proposed drop: none
