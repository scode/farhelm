# A container template's summary names its machine by an internal number

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with several hosts saves a launch in a new container. The save panel says "web container on buildbox". In the
Templates window, the quick switcher, the template list and New, the same template reads "New web container on host 3".
The user has no host by that name and may take it for the third host in the sidebar.

## Details

`crates/gui/farhelm-gui/src/templates/summary.rs:138-146` calls `target_label(target, None)`, and `target_label`
(`crates/gui/farhelm-gui/src/environment_ui.rs:1631`) falls back to `host {id}` when it gets no name. The comment there
says that a summary never changes with the host list. `summary_tests.rs` pins "New web container on host 1". The save
panel passes the hosts and shows the name (`crates/gui/farhelm-gui/src/launcher/view/save.rs:62-65`).

Since pull request 6156, accepting a new machine for a container host points its templates at host 0, so by reading
their summary now says "on host 0", which looks like a real host. Fix: look the name up in the current host list when
drawing the summary, and say that the host is unavailable when it is missing. Verify by reading, or with a summary test
that has a named host.

Confidence: confirmed from source, not run. Suggested bucket: other; confusing words for people who use containers on
more than one host. Possible cover: none accepts it. R-G5AX6 has a container session read "<recipe> container on
<host>", which is the wording users meet elsewhere.

Source: the whole-product user-experience review of the commit above; source analysis only.
