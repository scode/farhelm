# "The cleanup carries on" stays in Settings after Refresh shows the container or sandbox is gone

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Deleting a leftover container or sandbox takes more than 20 seconds, so Settings says that the cleanup carries on and
the list will show how it ends. When you press Refresh and it is gone from the list, the red message still says the
cleanup carries on. It stays until you ask for another Delete or close Settings.

## Details

Bucket: `other`. A stale status; the container or sandbox really is gone and nothing is misapplied.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-settings-env-3/f5`, `gui-settings-env-4/f1`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-DNXMR (CONTRACT/podman-hosts.md) says a failed Delete's reason in the container list
'lasts only for the current Settings opening'. That bounds how long it may last; it does not say it must outlive a read
that settles it. No rule covers the sandbox list; its field doc is a code comment.

Location: `crates/gui/farhelm-gui/src/settings/containers.rs:299`.

Containers:

The section keeps one `failure` text (crates/gui/farhelm-gui/src/settings/containers.rs:122), set by a failed Delete
(containers.rs:346, 373) and drawn as containers-delete-error (567-568). The only place that clears it is ask() (299).
start_round() (187) and read_leftovers() (265) leave it. The message is the helm's reply at its bound
(crates/farhelm-helm/src/environment/podman.rs, deleting()), whose own words make the next read the answer, and R-TV9YX
says 'the list shows whether the container is gone when it is read again'. The section does not name the container, so
with other leftovers listed the user cannot tell which one the text is about. An ordinary refusal stays the same way
after a Refresh.

R-DNXMR says a failed Delete's reason 'lasts only for the current Settings opening'. That bounds how long it may last;
it does not say it must outlive a read that settles it.
crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_leftover_delete_asks_sends_its_place_and_id_and_shows_a_refusal
checks that asking again clears it and does not press Refresh after a refusal.

Fix: clear the failure when a later successful read no longer lists the container it was about, or on Refresh, and name
the container in it.

Tensorlake sandboxes (`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:252`):

delete() stores the helm's words in delete_failure (crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs, the Err
arm of the send callback). Only ask() and retire_key() clear it. refresh() (line 285) and answered() (line 252) do not,
although a fresh list is the evidence the message points to ('Sandboxes not on this helm shows how it ends'). Render
draws delete_failure whenever it is set, so a list with no rows shows both 'None found, checked HH:MM' and the red
alert. The same happens to any other refusal after a successful refresh, such as one saying a host now owns the sandbox.

Route: Delete, confirm, 504 reply, automatic re-read shows Cleaning up, Refresh after it ends.

How to verify: extend delete_asks_sends_the_sandbox_and_reads_the_list_again
(crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs:518) with a Refresh answered empty after the 504 and
assert tensorlake-sandboxes-delete-error is gone. The current test only checks that the line goes when a second Delete
is asked.

Fix: remember which sandbox the refusal was about and drop the line when a later successful answer no longer lists that
ID as discovered or in cleanup. The automatic re-read right after the refusal needs care, so that a refusal is not wiped
before it is read.

Confidence: confirmed from source for both panels; not executed.

Possible cover: R-DNXMR's sentence quoted above, if read as fixing the lifetime. For sandboxes, the module docs say the
words stay 'until the next Delete is asked' (field doc on delete_failure), which is a code comment and not a rule; none
of R-JGA4K, R-7XK88 or R-M4MM3 covers it.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this about the container list:
before the message can outlive the container, the row does too. Nothing reads the list again when the slow deletion
ends.

On the 20-second reply `Containers::delete` takes the error arm
(`crates/gui/farhelm-gui/src/settings/containers.rs:373`), which only sets `failure`. `read_leftovers` is called only
after a successful reply (371). The helm announces a change on its host feed when the removal completes, but `follow`
(200-211) answers such changes by checking hosts, never by reading the leftovers. So the deleted container stays listed
with a working Delete until the user presses Refresh. That button stands beside the other heading, 'Container hosts',
and only its hover help mentions this list, while the message says the list shows whether the container is gone 'when it
is read again'.

A fix that ties the message to its container could also read the list again when the helm's feed changes while such a
message is shown. R-TV9YX describes the reading that is needed and does not say that the user must start it;
`docs/gpui/parity/settings-and-hosts.md`, 'Containers', records the missing automatic read as a known difference from
the old app. Confidence: confirmed from source, not observed running.

Since the plan `sandbox-setup-recovers`, the sandbox message reads "…so cleanup is still running. Press Refresh in
Sandboxes not on this helm to check if it finished." It still stays after that Refresh shows the sandbox is gone. The
container message is unchanged.
