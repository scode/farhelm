# Remote uninstall can delete a hook it explicitly lists as kept through a linked parent folder

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A hook listed as staying on the host can disappear with the program.

## Details

### Source from `uninstall/l6`

Change under review: 94cefe745f8470ce946f536d68330fd5f44e3285

Location: `crates/farhelm-helm/src/provisioning/service.rs:2843-2848`

Consider ~/.grok/hooks linked to a subfolder of the host's private Farhelm lib directory. Hook installation writes
through the parent (crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs:54-64). Inspection returns containment
but service.rs:2843-2848 saves only existence and the named path.
crates/farhelm-helm/src/provisioning/plan.rs:588-589,1030-1075,1103-1117,1157 protects state and mounts only, retaining
the hook promise alongside recursive removal (backend.rs:4078). A linked parent needs no mount. Refuse when the kept
hook would be removed, using the host's existing containment evidence.

Suggested bucket: other, regenerable hook in an unusual layout, confirmed by source. Confidence: confirmed.

Possible cover: CONTRACT/hosts-provisioning.md R-D9RM5 requires these standard hooks to stay. Its custom GROK_HOME
exception does not apply.

Proposed drop: none
