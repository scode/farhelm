# Screen readers can read status and error lines twice

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

Someone using a screen reader now meets many status and error messages twice in a row: once as the status or alert
itself, and again as a piece of text inside it with the same words. Before this change the inner copy was silent.

## Details

Bucket: `other`. Possible cover: the landed plan `screen-reader-labels.md`, step 5, left text inside status and alert
regions alone because nobody had confirmed that a screen reader reads the region's own name, "so hearing it twice is
better than losing it". No spec rule records that choice, so triage should confirm it or test with a screen reader.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `labels-and-tooling/f1` (findings log line 11); location:
`crates/gui/farhelm-gui/src/launcher/view/placement.rs:289`. Source and contract analysis only.

Commit: 7e4f52660e7e2ed14409f1b137ef4a5664b544bc (#6000).

Details: vendor/gpui-pre/src/elements/div.rs:3720-3729 now copies every Role::Label's name into its value, which makes
every drawn HostSentence audible (crates/gui/farhelm-gui/src/host_text.rs:1471 and 1510: Label role plus name unless
named_by_parent). The commit marks sentences drawn inside buttons, options and rows with named_by_parent, and
host_text.rs:480-483 says why: a screen reader 'would read a second time'. It did not do so for status, alert and note
containers that take their name from the same sentence and then draw it. Alerts: feedback.rs:715,
settings/choices.rs:690 and 787 (failure_sentence, the shared failure line), settings/custom_agents.rs:129,
settings/recipes.rs:822, settings/tensorlake_sandboxes.rs:465, settings/checkout_field.rs:674,
settings/transfer.rs:1322-1328 (Status or Alert), hosts/settings/credentials.rs:914, hosts/settings/tunnels.rs:364,
session_list/quick_switcher.rs:1266, launcher/view.rs:3375 and 3397, launcher/view/browse.rs:198. Statuses:
launcher/view/placement.rs:288, launcher/pill.rs:305 and 362, launcher/view/search.rs:866 and 877,
settings/credentials.rs:662, settings/recipes/places.rs:388, hosts/settings/credentials.rs:963, and
session_list/outcome.rs:391 when announce is true. Note: settings/transfer.rs:1052. Heading:
settings/search.rs:1020-1031, when a group title is a Line::Sentence. All paths are under crates/gui/farhelm-gui/src/.
By contrast settings/recipes/build.rs:304-308 and templates/checkout_name.rs:89-93 do use named_by_parent.
accesskit_consumer 0.38.0 src/filters.rs:17-37 excludes only hidden, graft, GenericContainer and TextRun nodes, so both
the container and its child label stay in the tree. Verify: record a frame with one of these lines and look for two
nodes with the same spoken text. Fix: add .named_by_parent() to the drawn sentence at each site; a test that no Label's
spoken text equals its nearest named ancestor's name would keep it fixed.

Suggested bucket: other. Repeated speech, nothing lost or misdirected. Confidence: likely; the duplicate nodes follow
from source, but nobody has listened to how VoiceOver or Orca reads a status with a static-text child of the same words.

possible_cover: none known. The gaps in CONTRACT/keyboard-focus.md R-R42A3 are about missing text, not repeated text.

proposed_drop: none
