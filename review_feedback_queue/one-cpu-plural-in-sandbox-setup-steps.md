# Setting up a Tensorlake host with one CPU says "with 1 CPUs"

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Add a Tensorlake host from a recipe with one CPU. The setup steps, in the confirmation and while setup runs, say that
the sandbox is created "with 1 CPUs".

## Details

Bucket: `other`. A grammar error.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- `one-cpu-shown-as-plural.md` and its fix in the plan `recipes-and-containers-settings` cover two other places, both in
  the app: the launcher's recipe list and a host's details. The setup steps are written by the helm, which can't use the
  app's helper.
- No TODO.md or BUGS.md entry covers it.

Location: `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:204` (`steps`)

The step is formatted as `{} sandbox {sandbox} with {} CPUs, {} GB memory and {} GB disk`, whatever the count.
`prepared_host_steps` (`:262`) builds on the same steps. They appear in the setup confirmation, in the text that Copy
plan copies, and in the running setup's step list. Setup reruns and sandboxes created for a session use them too.

One CPU is an allowed size (`check_size`, `crates/farhelm-proto/src/recipes.rs:872`, accepts 1 to 64). The helm already
gets this right in another part of the Copy plan text: `setup_disclosure` (`crates/farhelm-helm/src/environment/mod.rs`)
picks "CPU" or "CPUs".

What the rules say: R-HW2HV describes the confirmation and its steps, not this wording. No rule covers it.

Verify: in `provisioning/tensorlake_add_tests.rs`, build the steps for a one-CPU recipe and check for "with 1 CPU,".

Fix: choose the unit as `setup_disclosure` does, ideally with one small helper for both, and test one and two CPUs.

Confidence: confirmed from source. Not executed.

Possible cover: none found.
