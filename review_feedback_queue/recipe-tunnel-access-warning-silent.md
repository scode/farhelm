# The recipe editor's sentence that agents inside can use its tunnels isn't exposed to screen readers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a user adds tunnels to a sandbox or container recipe, the editor says on screen that anything running inside,
agents included, can use them. A screen reader user is not told. Host settings has the same kind of warning for a host's
tunnels and does expose it.

## Details

Bucket: `other`. One sentence is missing for screen reader users, and saving a tunnel by itself runs nothing. The
sentence says who gains access to services on the user's side, so it could be read as a security warning.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-5/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-R42A3's named gap for R-R6TZG covers approval text only.

Location: `crates/gui/farhelm-gui/src/settings/recipes/editor.rs:1300`

The recipe editor draws the sentence 'Forward localhost ports inside the sandbox or container to hosts reachable from
the helm's machine. Anything running inside it, including agents, can use these tunnels.' with choices::help
(settings/recipes/editor.rs:1300-1304). choices::help is a plain div holding a string, with no id, role or name
(settings/choices.rs:706-713), and GPUI makes no accessibility node for such text (vendor/gpui/src/elements/text.rs, and
`write_a11y_info` in vendor/gpui/src/elements/div.rs). The surrounding tunnel card has only its caption, and the
controls do not repeat the point: Add tunnel's help says only that it forwards a port inside the sandbox or container to
a host and port reachable from the helm, and the shared row's tooltips (components/tunnel.rs) name the port and host. By
contrast Host settings gives its warning Role::Note and the text as its name (hosts/settings/tunnels.rs:399-413). Why it
is wrong: R-R6TZG (CONTRACT/keyboard-focus.md): 'All consent, warning and status text shown in the desktop app is
exposed to assistive technology'. The sentence states who gains access to services on the user's side, so I read it as
warning text; it is styled as ordinary help, which is the argument against. Also bare in the host editor: the EFFECT
line that saving reconnects a connected host (hosts/settings/tunnels.rs, help(EFFECT)). Its main point is repeated in
Save's help ('Save these tunnels and reconnect the host if connected'), which reaches assistive technology as the
button's description, so I do not count it. How to verify: record driver nodes for the recipe editor; no node carries
the sentence. Fix: draw it as Host settings does, a Role::Note named by its words.

Reviewer's bucket suggestion: other: one missing sentence for screen reader users; saving a recipe tunnel by itself runs
nothing. Confidence: confirmed from source, not run; that the sentence counts as warning text is my reading. Possible
cover: none known. The confirmation questions and window notices have the same root cause (app wording drawn as bare
text), on different surfaces.
