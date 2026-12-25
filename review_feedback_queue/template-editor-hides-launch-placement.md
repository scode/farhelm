# The template editor never says that a template without a host or folder starts wherever the user is

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While working in project A, a user makes a template with an agent and a first message such as "update the dependencies"
and marks it for quick launch. The editor says that the shortcut starts a session from this template and that "Fields
not shown are left as is." The next day a session of project B is open when they press the shortcut. The agent starts in
project B and receives the message at once. The editor, which is where the user left out the host and folder, never said
that the open session decides them.

## Details

The general hint is at `crates/gui/farhelm-gui/src/templates/editor.rs:1161-1166` and the quick-launch line in
`quick_state` (`:1203-1230`); the help of the mark and key buttons is in
`crates/gui/farhelm-gui/src/templates/shortcuts.rs`. None mentions a host or folder. A quick launch starts from
`new_prefill` and `new_draft` (`crates/gui/farhelm-gui/src/launcher/entry.rs:179`, `:590-613`), which take the open
session's host and folder, or this machine and a default folder. A template needs only an agent or a command to launch
directly.

Fix: when a template that can launch on its own sets no host or folder, extend the quick-launch line to say that it
starts on the host and in the folder of the open session, and that adding Host and Destination fixes them. The same line
could say what happens to permissions, which `quick-launch-inherits-last-approvals.md` describes.

Confidence: confirmed from source, not run. Suggested bucket: other. The default itself is deliberate, the session shows
where it runs, and only the explanation is missing where the choice is made. Possible cover: R-JAC03 specifies the
placement, not the editor's words. The website explains it under "What a direct launch fills in".

Source: the whole-product user-experience review of the commit above; source analysis only.
