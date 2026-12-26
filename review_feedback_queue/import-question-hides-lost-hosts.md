# The import question doesn't say which hosts it removes or that their agents keep running

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with agents running on two remote hosts imports a file from another computer, perhaps to get its templates. The
question counts the hosts in the file, says that remote hosts will be overwritten, and promises only that running local
sessions stay as they are. It does not say which of the current hosts will go or what happens to the agents on them.
After the import the hosts and sessions are gone from the list, and the result says 'Removed 2 previous remote SSH
hosts.' It looks as if the work was killed. The agents are in fact still running, and adding the host again brings them
back, but nothing says so.

## Details

In `crates/gui/farhelm-gui/src/settings/transfer.rs`, `REPLACES_ALL` (line 826) and `KEEPS` (lines 830-831) are the only
words about this machine's own state, and `ImportSummary::render` (line 932) counts only what the file holds.
`ConfigBundleInspection` (`crates/farhelm-proto/src/gui_api/config_bundle.rs`) has no field for the hosts that will
leave; a count exists only in the result (`imported_line`, lines 782-788).

The import tears the hosts down as Remove host does (`tear_down_removed_hosts`,
`crates/farhelm-helm/src/config_routes.rs:487`). That stops the connection, not the sessions, and `R-NJ35R` says the
supervisor and its sessions reappear when the host is registered again. The ordinary Remove host question explains this
well: 'Its supervisor and sessions keep running, and you can add the host again anytime to reconnect.'
(`crates/gui/farhelm-gui/src/hosts/remove.rs:114`).

If the session behind Settings was on a removed host, the window also selects another session or none without saying why
(`settle` and `automatic`, `crates/gui/farhelm-gui/src/session_list/selection.rs:164-229`).

A fix has the inspection report the current remote hosts that have no counterpart in the file, names them in the
question with Remove host's sentence, and names them in the result line. `import-result-says-hosts-removed.md` is about
the result counting hosts that came straight back.

The import question now says that remote sessions and files stay on their hosts and explains which session settings
disappear. It still doesn't name the hosts that will leave or explain that their agents keep running.

Confidence: confirmed from source. Suggested bucket: `other`, because the agents keep running and the hosts can be added
again, although the question cannot be undone. Possible cover: `R-D49ES` lists what the question must say and does not
include this; `R-CC2S1` specifies the replacement. Neither accepts the omission. A later change added a sentence about
folder trust, permissions and checkout commands to the warning, and it does not touch this.

This comes from the whole-product user-experience review. It was read from source, not run. The code was unchanged on
main when this was recorded.
