# Opening a session that waits for the user can show a shell tab instead of the agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session's row is red because its agent needs the user. The user clicks it and gets the shell tab they used there last,
with the keyboard in it. Nothing on the Agent tab says that the question is there, so the user has to work out why the
session is red, and a quick answer such as "y" goes to the shell. If the agent had reported itself blocked, the click
also clears the red mark, so the call looks answered.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `other`. For a detected question the row stays red and the Agent tab is one click away. The reviewer
suggested `high`, because the call of a blocked agent can be lost this way.

`crates/gui/farhelm-gui/src/terminal/set.rs:1631-1645` restores the remembered tab from `ShownTerminals` and does not
look at the session's status. `switch_to` (`crates/gui/farhelm-gui/src/session_list/selection.rs:364`) sends the switch
signal whenever the row reads waiting, whatever tab will show, and the helm clears the blocked mark on it
(`crates/farhelm-helm/src/attention.rs:71-76`). The test there gives the reason "Switching to a blocked session is the
user seeing it", which is not true when a shell tab is restored.

The test `reopening_a_session_focuses_the_remembered_tab_until_agent_is_chosen` (`terminal/set/tests.rs:1246`) sets the
session waiting on purpose and requires the next key to reach the shell. The present behavior was therefore chosen, and
changing it needs a decision.

Fix, either of two: show the Agent tab when the user's own switch goes to a session that waits, without forgetting the
remembered tab; or keep the tab, put a waiting mark on the Agent tab, and send the switch signal only once the agent is
shown.

Confidence: confirmed from source and the test. Possible cover: R-5H8MK (`CONTRACT/session-view.md`) says each session's
tab choice is remembered, and does not mention a waiting agent. Related: any switch clears the blocked mark, and typing
in a shell tab clears it too.
