# Rerunning setup on an existing sandbox shows a confirmation that contradicts itself

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a new sandbox host's first setup fails after the sandbox was created, running setup again shows a confirmation whose
numbered steps say Farhelm will find or create a sandbox and may build a snapshot, while the billing text below says
setup will not build or prepare one. The steps are wrong: Farhelm never replaces a sandbox it has recorded. A user
deciding about charges is told two different things.

## Details

Bucket: `other`. The text overstates possible work and charges; what runs is the narrower scope, so nothing the user did
not agree to happens.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-4/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-GD1VE says the rerun probe describes these steps 'from local records only'. The recorded
sandbox ID is a local record, so the rule does not accept this.

Location: `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:261`.

`prepared_host_steps` takes no `recorded_sandbox` argument and always passes false to steps() (`tensorlake_add.rs:261`).
The probe selects `prepared_host_steps` whenever saved prepared facts exist (`new_install` at :846, used at :937-938),
and those facts stay until admission even after the sandbox ID is saved (R-HMYCS; `store.rs` `set_tensorlake_sandbox_id`
does not clear them). In that state `recorded_sandbox` is true (:896), so `scope.allow_build` and `allow_prepare` are
false (:916 onward) and `setup_disclosure` prints 'Setup will not build or prepare a snapshot.'
(`environment/mod.rs:612`). The step list in the same confirmation says either 'Find the host's sandbox; use the
snapshot for recipe X only if a new sandbox is needed' or 'Find the host's sandbox; build the snapshot for recipe X only
if the sandbox is absent and any pending create has settled' (:175-184), then 'Find or create sandbox ... from the
prepared snapshot' (:194-207, :276). The ordinary branch of the same probe passes the real value and says 'Use the
host's recorded sandbox (no snapshot build)'. Execution repeats the wrong step names in live progress (:1547), where it
also passes no recorded state.

Route: Add host, Tensorlake sandbox. `create_recorded` (`tensorlake/hosts.rs`, from :420) saves the ID, then waits for
SSH before returning. A failure there, such as an SSH key that was never registered with Tensorlake, leaves the ID and
the prepared facts saved and the host unadmitted. Then run setup again. Read from source, not run.

Coverage: `prepared_create_recovers_its_exact_install_facts_after_restart` (`tensorlake_add_tests.rs:2884-3014`) reaches
this state with `recorded_id` = true but only checks that two step IDs are absent. The 'Use the recorded sandbox'
wording is asserted only at :3487, for a sandbox on the ordinary install path.

Fix: give `prepared_host_steps` the `recorded_sandbox` flag, pass it from the probe and from
`prepared_tensorlake_steps`, and leave off ' from the prepared snapshot' when the sandbox is recorded.

Confidence: confirmed from source.

Possible cover: R-GD1VE says the rerun probe describes these steps 'from local records only'. The recorded sandbox ID is
a local record, so the rule does not accept this.
