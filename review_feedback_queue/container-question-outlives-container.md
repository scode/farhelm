# A leftover container's Delete question stays open after a refresh shows the container is gone

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Press Delete on a leftover container, then Refresh while the question waits. If the container has meanwhile been removed
elsewhere, the list drops it but the question stays. It goes on holding a closing save and refusing a configuration
import until you answer a question about something that no longer exists.

## Details

Bucket: `other`. Rare, and Cancel clears it. Confirming is harmless.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-1/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-2805S (CONTRACT/keyboard-focus.md) requires the question to go; nothing accepts this.

Location: `crates/gui/farhelm-gui/src/settings/containers.rs:265`.

Containers::ask (crates/gui/farhelm-gui/src/settings/containers.rs, prompt::ask_inline) opens the question with no
subject to follow, and the Ok branch of read_leftovers (containers.rs:265-287) replaces the rows without looking at
self.question; render draws the question for as long as it is open. Refresh is disabled only while a Delete is out, so
it can be pressed with the question open. R-2805S (CONTRACT/keyboard-focus.md): a confirmation 'goes away when ... the
thing it is about is gone'. The open question holds a close and blocks an import, as
crates/gui/farhelm-gui/src/settings/containers_tests.rs shows for a container still there
(a_closing_save_keeps_settings_open_under_a_question_left_on_another_page,
an_import_is_refused_while_a_leftover_delete_question_is_open). No test covers a reread without the asked container.
Confirming is harmless: the helm answers done for a container it no longer finds
(crates/farhelm-helm/src/environment/podman.rs:1007-1009).

Fix: when a successful listing lacks the question's place and id, close the question; the listing must also show which
hosts the helm skipped, or a skipped host would close a valid question.

Confidence: confirmed from source, not observed running.
