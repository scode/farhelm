# Closing a tab Farhelm has briefly lost contact with advises deleting the whole session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On an overloaded machine Farhelm can lose contact with the process behind one shell tab for a while. It keeps trying and
usually gets it back within a minute. A user who closes the tab meanwhile is refused, and the message says that the tab
"can't be read", that Farhelm "left it alone" and that deleting the session may end it. It does not say that waiting and
closing again would do. Taken at its word, the only way to be rid of a side shell is to delete the session together with
its working agent.

## Details

Bucket: `other`. The state is uncommon, and Delete asks its own question before it ends anything. One reviewer suggested
`high`, because the advice leads to ending a working agent for nothing.

Location: `close_host_tab_under_claim`, `crates/farhelm-supervisor/src/service/core/host_tabs.rs:1009-1022`. For a tab
it lost contact with while running, `unreadable_tab_way_out` adds only "Deleting the session may end it", also when the
reason can pass.

`Unavailability::may_pass` (`crates/farhelm-supervisor/src/hosts/terminal.rs:633`) already separates reasons that can
pass (a timeout, a busy or closed connection, a failed request) from lasting ones. Farhelm retries the first kind after
a second and then up to a minute apart, tabs included (`READOPT_FIRST` and `READOPT_MAX`,
`service/core/host_handover.rs:1301`). A viewer opening the same tab gets the right words from `host_attach_refusal`
(`service/handlers.rs:1732`): "the supervisor keeps trying". So one screen can say that Farhelm keeps trying and, a line
above, that only deleting the session helps. Farhelm retries the connection and not the refused close, so the user has
to close the tab again.

Stop reports the same sentence for such a tab through `close_tabs_for_stop` (`service/core.rs:15233`).

How to verify: read the functions above. `a_tab_runtime_that_becomes_unreadable_is_untold_and_deleted` in
`crates/farhelm/tests/e2e/host_tabs.rs` reaches the refusal.

Fix: when the reason can pass, say that Farhelm has lost contact with this tab, keeps trying, and that the user should
close it again in a minute. For a lasting reason, mention Delete and say that it also ends the agent.

Possible cover: R-KW9AD specifies the refusal and not its words. Two approved plans reword the same sentence and neither
adds this. `tab-closes-ask-and-report` gives a damaged record its own message. `deletes-finish-or-say-why` lets Delete
end a hung tab once the agent has ended, and says for a tab not reached since a supervisor restart that deleting the
session while its agent runs ends it (`trailing-hung-shell-tab-blocks-close-and-delete.md`). Whoever fixes this should
build on whichever text has landed.

Confidence: confirmed from source, not executed; how often users reach the state is not known. From the whole-product
user-experience review; three reviewers reported it.
