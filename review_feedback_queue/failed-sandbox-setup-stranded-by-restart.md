# After the app is reopened, a sandbox whose first setup failed can no longer be set up

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When setting up a Tensorlake sandbox fails, Farhelm keeps the host listed so the user can run setup again. Once the app
has been quit and reopened, the menu no longer has Re-run. The host's error and its Update both say to 'run setup
again', which nothing in the app can do any more. The user has to delete the sandbox and add it again. For an SSH host
whose setup failed, Add host likewise says 'To set it up again, open its menu in Hosts', but after a restart that menu
has only Update.

## Details

Bucket: `high`. Borderline `high`/`other`. Simply reopening the app turns a failed setup into a dead end whose messages
point at a missing control, and starting over costs repeated billed preparation. The sandbox never became usable, so no
sessions are lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-1/f6`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/offers.rs:590`.

- The menu offers Re-run only from a retained failed run: offers() uses `failed_operation`(progress), which needs a run
  with an id and status Failed (`hosts/offers.rs:293` and 590).
- The helm keeps runs only in memory (ProvisioningMemory, `crates/farhelm-helm/src/provisioning/service.rs:93-121`,
  'Gone with the helm process, like every run'); runs() 'Reads only the in-memory runs'. The helm is embedded in the
  app, so quitting the app ends it.
- A sandbox's install paths are recorded only once setup has passed the copied-state check (`admit_tensorlake_install`,
  `provisioning/tensorlake_add.rs`, about 1828). A setup that failed before that leaves them empty, or one cut off by
  quitting.
- With them empty, every connection attempt fails with 'initial Tensorlake setup has not passed the supervisor state
  check; run setup again to continue' (`manager.rs`, attempt(); words at `environment/mod.rs:379`), so Retry cannot
  help, and planning an Update is refused with the same words (`service.rs`, start of `plan_update_owned`). offers()
  still offers that Update, since it does not know of the missing paths.
- The only sender of the helm's 'tensorlake-host' setup request in the window is that Re-run
  (`hosts/add/tensorlake.rs:114` through `hosts/setup.rs:731`). The helm itself would accept the request after a
  restart: `probe_tensorlake_owned` works from the stored row.
- `CONTRACT/tensorlake-hosts.md:135` R-RHMWC: 'Failed sandbox setup keeps host and sandbox listed for rerun', with no
  limit to one run of the app.
- SSH hosts: `hosts/add.rs:477` sends the user to the menu 'to set it up again', and `CONTRACT/hosts-connection.md:313`
  (R-0JSSM) says an existing entry 'is set up again from its own row'. After a restart the menu has Update, 'Install the
  newer Farhelm version'. That does plan a full install on a host without a supervisor (`provisioning/plan.rs` from
  663), so SSH hosts have a way back, but the words do not say so.

How to verify: in a panel test, give a Tensorlake host in the Unreachable state with that error and no retained run,
open its menu, and look for a setup item. Fix: have the helm say on the host's view that initial setup is unfinished (it
already knows from the missing paths), and offer the setup rerun from that as well as from a failed run, in place of
Update.

Confidence: confirmed from source.

Startup check: the serving sequence (`crates/farhelm-helm/src/lib.rs`, about 1545-1700) opens the store, starts the
connection manager, builds the app state and starts the seal finisher, mute expiry, configuration and announcement
watchers and the idle timer. None of these is given an unfinished setup. The manager starts one connection task per
stored host (`manager.rs`, `sync_registry_with_startup` and `spawn_actor`), and that task fails each attempt on the
missing install paths. The only provisioning task started is automatic updates, which considers only hosts that are
connected or refused for an older version (`provisioning/automatic.rs`, `connection_needs_update`). The stored traces of
an unfinished setup (`tensorlake_pending_create_at`, `tensorlake_prepared_install_json`) are read only by setup,
deletion and binding code, all entered by a request.

Rules and tests: R-DMMTA (`CONTRACT/tensorlake-hosts.md`) says of the refusal to connect before setup is admitted that
it 'holds after the helm restarts too', so the block outlives the restart while the offer that lifts it does not. The
helm's own tests treat setup after a restart as a supported case
(`prepared_create_recovers_its_exact_install_facts_after_restart`, cited by R-Q9K79). For Uninstall the same problem was
foreseen: R-HGJ51 says 'process-local memory of progress would not survive a helm restart'.
