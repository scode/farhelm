# Actions on an offline host's sessions are refused with "host 3 is unreachable-reprobing"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's remote machine is asleep. Its sessions stay in the list, and Restart, Replace, Rename and Delete still look
usable. Pressing one gives a red line: "host 3 is unreachable-reprobing, so this operation is refused and nothing was
queued", followed by an SSH error. The user named that machine "build box", and the Hosts panel calls its state
"Unreachable, retrying". No screen says which host is number 3. With several remote hosts, the line does not tell the
user which machine is meant or what to do. A duplicate entry is worse: the message asks the user to remove an entry
because "host 5" already holds the machine, and gives only the number.

## Details

`refusal_text` (`crates/farhelm-helm/src/sessions.rs:884-958`) formats the registry's row number and
`HostState::phase()` (`crates/farhelm-helm/src/manager.rs:698-715`), whose documentation calls it a label for the
diagnostic trail. The Duplicate arm (918-924) names the other entry by number. The function's comment (874-883) says
that the label is the same vocabulary the hosts list uses. That is wrong: the app's words are in
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:43-73` ("Unreachable, retrying", "Needs update", "Sign-in needed",
"Identity unverified").

`route_session` returns the text for every action on a session, and `host_client` (1605-1610) for the launcher's Browse,
the checkout preview and the trash. The app shows it unchanged (`crates/gui/farhelm-gui/src/operations.rs:698-714`,
`session_list/outcome.rs:77-83`). For Delete and Rename there is not even the action's name in front. Only Stop is
blocked in advance for an offline host (`session_list/availability.rs`, the `needs_stop` branch of the blocker, about
306-319).

A fix passes the host's display name and the app's own words for the state, names the twin entry by name, and ends with
a next step, for example "build box is unreachable, and Farhelm is retrying. Nothing was changed. Try again when it is
connected." Greying the actions as Stop is would help too. The tests `refusal_text_names_every_non_connected_state` and
`every_non_connected_state_refuses_a_session_operation_naming_itself` (`crates/farhelm-helm/src/sessions_tests.rs`,
about 9905-10146) pin the number and the labels.

Confidence: confirmed from source and tests, not observed running. Suggested bucket: high, because an offline remote
host is ordinary and this one sentence answers most actions on its sessions. Other is defensible, because the action
fails visibly and the opened session shows the host's state nearby.

R-85V5V and R-5Z5D9 require a refusal that names the state and a clear error. Neither asks for the number or the
internal label. `helm-refusal-names-destination-of-environments.md` is another defect of the same function: it tells
users of sandboxes and containers to change a destination they cannot edit. This came from the whole-product
user-experience review.

Agents that use the `farhelm agent` commands get the same text. The create paths return it without the wrapper that
names the host (`crates/farhelm-helm/src/agent_requests.rs:1999-2017`), and so does an unreachable source of a clone.
The first session in a new environment, through `finish_session_launch`
(`crates/farhelm-helm/src/provisioning/tensorlake_add.rs`, about 1283), shows it after "Not launched."

The function reads no registry, so the caller has to pass the name in, and it must be the user's alias where there is
one. `ssh-destination-shown-behind-alias.md` changes the same function. Keep the internal phase label for the log. A
unit test can require that no refusal contains a host number or a phase label.
