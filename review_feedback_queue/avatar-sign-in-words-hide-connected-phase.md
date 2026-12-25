# A connected host's avatar says only 'Waiting for sign-in' while an SSH question is open

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm wants to update a connected host and needs a sign-in for that, the host's rail tooltip and spoken name stop
saying that it is connected. They read as though the host itself were waiting to connect. The same happens to a host
with an ownership problem.

## Details

Bucket: `other`. Misleading wording while a sign-in question is open; an automatic question can stay open as long as the
user leaves it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-4/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-9ZQ3Y gives sign-in precedence over the host's other status, but its text is about
attention rows, not the avatar. (CONTRACT/hosts-ui.md R-9ZQ3Y)

Location: `crates/gui/farhelm-gui/src/session_list/host_rail/status.rs:69`

`state_words()` lets any sign-in status replace the phase's words (`host_rail/status.rs:69-72`). `sign_in::status`
returns Waiting whenever any question targets the host, whatever its purpose or phase
(`crates/gui/farhelm-gui/src/sign_in.rs:51-63`).

Route: the automatic update scan admits a `HostState::Connected` host whose build is older than the helm's
(`connection_needs_update`, `crates/farhelm-helm/src/provisioning/automatic.rs`), plans with
`SignInIntent::AutomaticUpdate`, and on a pending sign-in calls `begin_sign_in`. That check asks over the provisioning
connection (`SharedConnection::Provisioning`, `crates/farhelm-helm/src/provisioning/setup_sign_in.rs:316`, 391 and 595),
which has its own control socket apart from the session connection (`crates/farhelm-helm/src/ssh_sign_in.rs:730-733`).
The fixture in `crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs` waits for `state.is_connected()` for
its non-skewed host and then for a question with that host as target and the Setup purpose. I read that fixture, did not
run it.

R-CF9KE and R-8E8QE say the avatar always shows the connection state, with its name and phase on hover and to screen
readers. The dot keeps the real phase's color (`phase::host_tone`), so a green dot can sit beside "Waiting for sign-in",
and for a screen reader the phase is gone. R-GN80N asks only for the amber key.

Verify: call `state_words` with a Connected host and `sign_in` Some(Waiting).

Fix: keep the phase's words and add the sign-in words when the phase is not itself a sign-in one, or have the spec state
the replacement for the rail.

Reviewer's suggested bucket: other; misleading wording while a question is open. An automatic question waits in the
attention row (R-1664T), so it can stay up as long as the user leaves it.

Confidence: confirmed from source; not observed running.

Possible cover: R-9ZQ3Y gives sign-in precedence over the host's other status, but its text is about attention rows, not
the avatar.

The whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9` adds two more places and the
missing reason.

The same precedence decides the attention list (`crates/gui/farhelm-gui/src/session_list/attention.rs:216-225`) and the
host's row in Hosts (`crates/gui/farhelm-gui/src/hosts.rs`, about 609 and 1436 to 1452). A user working in a session on
a password host hears a chime and reads 'Waiting for sign-in' in the session list and in Hosts, where the row said 'Old
version' before. The words suggest that the connection was lost, although the sessions there go on working.

Nothing outside the question names the update. The question itself says only 'For setup and updates'
(`crates/gui/farhelm-gui/src/sign_in.rs:574-577`). R-9ZQ3Y specifies the words and their order for the attention list
and gives no reason for leaving the update out.

A fix for all three places: for a setup question on a connected host, keep the host's own state words and say 'Sign in
to update'. Confidence: confirmed from source.
