# With an agent chosen, a permission or effort word typed in the launcher offers only to name the session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user building a launch by typing in the launcher's command box types "smart approve" and is told to choose an agent
first. They choose Goose and type "smart approve" again. The only offer, already highlighted, is now "Set session name:
smart approve", so Enter names the session and leaves the permission as it was. The same happens with "approve", "chat"
and "custom", and with an effort word such as "max" when the chosen agent or model has no such effort.

## Details

crates/gui/farhelm-gui/src/launcher/search.rs:111-128, `needs_harness`, recognizes the words of every permission and
every effort plus "default", but only while no agent is chosen on the Agent tab. Once one is chosen, unlabelled text
offers only YOLO and Guarded as permissions (crates/gui/farhelm-gui/src/launcher/search.rs:787-805), the default effort
only under `effort:` (crates/gui/farhelm-gui/src/launcher/search.rs:777), and only the efforts the agent and model
accept (crates/gui/farhelm-gui/src/launcher/search.rs:780). A setting word outside those sets matches nothing, unless a
folder, recent setup or model happens to contain it, and reaches the name fallback at
crates/gui/farhelm-gui/src/launcher/search.rs:868-869, whose row is preselected.

The labelled form works (`perms:smart approve`), but nothing in the launcher mentions `perms:`, and the box's hover help
says to type "an agent, host, folder, model, effort, permission, or session name"
(crates/gui/farhelm-gui/src/launcher/view/search.rs:785). In Restart with, taking the name row answers "You can't change
the session name during a restart.", which has nothing to do with the typed word.

To verify, call `search` with Goose chosen and the query `smart approve`: the result is one name row. The test
`bare_yolo_and_guarded_work_before_a_harness_on_the_agent_tab_only` pins that `custom` is not offered unlabelled, and
`choice_words_before_a_harness_say_to_choose_one` pins the first message.

A fix would offer the chosen agent's own permission for an exact unlabelled word, and for a setting word the agent lacks
say so instead of offering a name.

Confidence: confirmed from source. Bucket: `other`, because the row says what it will do and the name can be changed.
Rules that bear on it: R-EYQVX lists the matched words and R-CZ78B gives unmatched text a name row; neither accepts
this. The queued `effort-word-names-session-while-models-load.md` covers effort words only while the model list is
unread. This finding came from the whole-product user-experience review and was read from source, not run.
