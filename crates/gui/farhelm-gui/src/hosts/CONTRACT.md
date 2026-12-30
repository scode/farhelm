+++
summary = "Host management in the GUI: the Hosts panel, Add host (SSH and Tensorlake), setup confirmation and progress card, Update and Update all, uninstall, remove, suspend/resume, host settings and identity marks, per-host-kind offers, refusals and remedies, and the helm's SSH sign-in questions."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/approvals","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/settings/credentials","crates/gui/farhelm-gui/src/settings/recipes","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-input-mapping"]
wire_depends = ["crates/farhelm-helm/src/client","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/provisioning","crates/farhelm-helm/src/tensorlake","crates/farhelm-helm/src/ui_channel"]
implements = ["hosts-ui","hosts-connection","hosts-provisioning","tensorlake-hosts","keyboard-focus","desktop-chrome-and-ui","environments-recipes","environments-credentials","agent-cli-launch","security","helm-connection","settings-and-preferences","agent-cli-approvals","environments-containers","environments-sandbox-sessions","app-updates","checkouts","host-operation-waits","durability-and-upgrades","launcher-flow","launch-agent-options","open-url-and-tunnels","destructive-consent"]
implements_rules = ["R-08DR0","R-1JGRX","R-3FK26","R-SPM3V","R-4YZ96","R-PQK43","R-Y12FT","R-57D90","R-S7722"]

[[owns]]
path = "crates/gui/farhelm-gui/src/hosts.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/sign_in_form.rs"
tag = "move"
reason = "one SSH question's form shared by the attention popover, Add host and the address field in Host settings; belongs in hosts/sign_in/"

[[owns]]
path = "crates/gui/farhelm-gui/src/sign_in.rs"
tag = "move"
reason = "SSH sign-in questions for hosts; belongs in hosts/sign_in.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/sign_in/tests.rs"
tag = "move"
reason = "sign-in tests; move with sign_in.rs"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "R-VJ0D4 alone takes well over a third of the file: how each host settings draft is kept, saved, asked about and closed over. Its cases refer to each other, so splitting them would hide which one wins."

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "21 rule summaries come to 4.2 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Hosts in the GUI: contract

What other GUI areas may rely on from the hosts module: how a host's identity mark is drawn, how long an SSH sign-in
form lives, how a host's destination save relates to launches, and what the local host without a supervisor says. The
user-facing promises about hosts (Add host, setup, Update, sign-in, Tensorlake hosts) are the root parts this module
implements.

## Summary

- R-PY5XD: Every host mark in the app is drawn by `host_mark`: one of sixteen Farhelm-owned shapes tinted with the
  host's color (an untouched local host shows the laptop, an untouched SSH host the cloud).
- R-2RRB3: The seven host identity colors carry no state meaning.
- R-D7QG0: Red has its own host identity token, a shade distinct from the danger color in both themes.
- R-XBDN6: Only the host mark's picture takes the host's tint (plus the optional terminal frame); its hover text
  describes the host's locality whatever icon and color the host chose.
- R-D7K2G: An SSH sign-in answer form lives for one question ID. On expiry clear the answer, refuse submission and keep
  an inert question holding input until explicitly dismissed. Otherwise drop the form when its ID leaves the pending
  list. An automatic open is decided and placed with the window's input marks and layer stack.
- R-9XYC5: A host's reconnecting settings saves (destination, Tailscale and outbound tunnels) refuse while a launch is
  in flight, but launches do not refuse during them, so they are outside the host-registry set.

**The local host without a supervisor**

- R-PJQMQ: For the local no-supervisor state, Hosts and the unavailable-session card give the app's sentence as the only
  remedy, ahead of the evidence, which is a plain no-supervisor sentence. Once the host reads Unreachable, the card no
  longer shows the helm's raw dial failure, which Hosts keeps as the last connection error below the remedy.

## Rules

### R-PY5XD: One drawing function for host marks

Beyond R-2W26P (sixteen icons, seven identity colors), every host mark goes through `host_mark`
(`crates/gui/farhelm-gui/src/hosts/identity.rs`), so every surface draws the same Farhelm-owned shapes. The untouched
defaults are `laptop` (local) and `cloud` (SSH).

enforced_by: test:identity/tests.rs::every_host_shape_has_its_own_bundled_drawing,
test:identity/tests.rs::each_host_color_tints_with_its_palette_entry, review

### R-2RRB3: Identity colors say nothing about state

Beyond R-2W26P, the theme's seven host tokens (lavender, orchid, teal, steel, sand, copper, red) are not reused for any
state meaning.

enforced_by: review

### R-D7QG0: Red is its own token

The token is `Palette::host`'s seventh entry. Its value differs from `danger` in both themes
(`crates/gui/farhelm-gui/src/theme.rs`: `0xe69c9c` against `0xee8a8a` dark, `0xa14646` against `0xa63e4d` light), so a
change to either color keeps them apart.

Why: host identity colors carry no state meaning (R-2RRB3), so the red host color is not the red that marks destructive
actions and waiting sessions.

enforced_by: review

### R-XBDN6: What the tint touches

Beyond R-2W26P (the color never tints a status or name), the hover text keeps describing locality even when a remote
host chooses a red laptop.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/row_marks_tests.rs::the_host_mark_names_its_locality_and_explains_it_on_hover,
review

### R-D7K2G: The sign-in answer form's lifetime

The form is shared by the attention popover, Add host and the address field in Host settings
(`crates/gui/farhelm-gui/src/sign_in_form.rs`). On expiry the editable form goes away with its ID. The expired question
(R-K0SBY) has its own local lifetime, so removing the pending question leaves the notice in place (R-SH3DN). The helm
identifies expired questions with their removal. The window cannot infer expiry from the display time or from a pending
reply, since a reply follows the changes it caused (R-6XCCZ).

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::an_expired_question_keeps_typing_out_of_the_terminal_until_dismissed,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::the_helm_decides_whether_an_answer_arrived_in_time,
test:add/tests.rs::expired_add_question_keeps_the_draft,
test:settings/tests/new_address.rs::expired_address_question_waits_for_dismissal, review

### R-9XYC5: Reconnecting settings saves are one-sided

This is the one-sided case of the launch and host-registry exclusion (R-XTSRJ).

enforced_by: test:settings/tests.rs::the_destination_waits_for_a_launch_and_the_alias_does_not,
test:settings/tests.rs::saving_tunnels_holds_close_and_waits_for_a_launch, review

### R-PJQMQ: The app's sentence is the local host's only remedy

Beyond R-8E43S (the local row says to quit Farhelm and open it again, and any detail the helm gives is evidence, never
the instruction), both surfaces take the remedy from the app's own sentence alone and show it before the evidence, "No
supervisor is running on this machine." Hosts shows the helm's raw dial failure only once, under **Last connection
error**, below the remedy, when **Details** is on or the row was opened from the attention list. **Copy** there copies
it. The helm's side, a dial failure that names no remedy, is R-QG53M.

enforced_by: test:identity/phase/tests.rs::the_local_remedy_stays_out_of_the_plain_evidence_line,
test:tests.rs::the_local_reopen_instruction_precedes_the_copyable_connection_failure,
test:tests.rs::the_local_host_without_a_supervisor_opens_its_row_to_say_what_to_do,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_cards_words_name_the_cause_the_remedy_and_the_evidence
