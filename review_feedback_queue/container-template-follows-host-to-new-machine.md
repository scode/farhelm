# A container template follows its host entry to a different machine and sends credentials there

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A template for a new container on a host remembers only the host's entry, not which machine it was. If the entry later
reaches a different machine or a reinstall and the user accepts it, the template's shortcut starts a container there
with nothing shown first, and the recipe's selected credentials go to it. An ordinary template for the same host is
refused.

## Details

Bucket: `highest`. Selected credentials reach a machine the template was not made for, without a question. Against
`highest`: the user accepted the new machine under the same host entry. The higher bucket was taken because `R-NQMYN`
says such a machine has not been judged worthy of the tokens. The recent-setup and default-host parts alone would be
`other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-1/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-43XN2`, `R-82KPV`, `R-RHA5A` and `R-9E7MH` keep a recipe's place apart from host
identity and call only missing recipes and missing place hosts inapplicable. None mentions a place whose host became
another machine or gives a reason for accepting it.

Location: `crates/gui/farhelm-gui/src/templates/apply.rs:297`

Place::PodmanHost holds only the i64 host id (farhelm-proto/src/environment.rs:74-79). apply::check accepts a template's
place when a row with that id exists and can hold containers (apply.rs:297-309) and compares no install. The fold checks
membership of that list only (farhelm-proto/src/launcher.rs, step 5), and environment_refusal (launcher/request.rs:878)
finds the host by id again. An ordinary host is matched by install identity, excluding a mismatched row, precisely so a
template is not aimed 'at the successor' (apply.rs, install_identity; R-N5PTQ).

Adoption keeps the row id: adopt_identity updates host_identity on the same row (farhelm-helm/src/store.rs:10211 on),
clears the host's credential choices, permissions and per-install histories, and calls
podman::release_unused_place_claim (store/podman.rs:340), which drops the old machine claim when nothing references it.
It does not touch or refuse launch templates.

Recent setups: environment_launch_history stores the target as JSON with the host id
(farhelm-helm/src/store/environment_history.rs:23-34, :52-75). The identity it stores is the disposable container
host's, not the container host's machine. The table is not among those adoption purges, and environment_launch_history()
returns every setup with no host check (:107). The launcher offers them all (launcher/view/history.rs, recent_history
and recent_offered).

Remembered container host: preferences.last_container_host is a bare id (environment_history.rs:81-89), adoption does
not clear it, and ProviderUi::launch_place (gui environment_ui.rs:825-838) uses it whenever that id is usable now. A
configuration import does reset it (store/config_bundle.rs:447).

What limits it: while the identity is unaccepted, new container work is refused (R-EC0HD); a host that still holds
containers, recipe images or helpers for the old machine refuses new work (R-EC0HD) and cannot be retargeted (R-S6JK2).
The new machine also needs a passing Podman check. Recent setups and the remembered host exist only after a container
launch there, so its images must have been cleaned up first; a template can be saved without ever launching. Template
route: template saved for a container host; nothing of the old machine's left there; the row reaches another install;
the user adopts it; the user presses the template's key. The launch is unseen on success
(templates/dispatch_tests.rs::a_container_template_on_a_number_key_launches_at_its_place sends one create with nothing
shown).

Why it matters: R-NQMYN resets permissions and credential choices on adoption because 'a new identity, whether a
reinstall or a different machine, is one they have not judged'. A recipe's credentials are sent to environment hosts
made from it (R-52Y2H), and a container starts with YOLO launches allowed without asking (R-Y05PR), so the template
route hands both to the unjudged machine. For recent setups R-505C2 is direct: the New dialog's default host and recent
setups are tied to the install the user saw, and 'neither follows the entry to a new identity'.

Tests: a_missing_recipe_or_removed_place_host_is_refused_with_nothing_applied covers a removed host only. R-505C2 is
enforced by review only.

Verify by reading the lines above.

Fix: store the container host's install identity (or its recorded machine and account) with the place in templates and
setups and refuse when it differs, as for an ordinary host; or make adoption mark such places unavailable, as an import
does by mapping unknown hosts to id 0. Clear last_container_host on adoption when it names that row.

Confidence: confirmed from source for every step, credentials included: a container host takes its recipe credentials
(farhelm-helm/src/store.rs:1398-1403), and they are delivered when it connects (environment/podman.rs:1822-1823,
provisioning/credential_delivery.rs:1243). Not executed.

Possible cover: R-43XN2, R-82KPV and R-RHA5A keep a recipe's place apart from host identity and call only missing
recipes and missing place hosts inapplicable; R-9E7MH says the same of recent setups. R-N5PTQ says an environment target
does not use the host field. R-SM6K2 says recipe setups never carry the disposable host's identity, which is not the
container host's. None mentions a place whose host became another machine, and none gives a reason for accepting it.
