# After a project folder is moved or renamed, Restart refuses its sessions and names no way to continue

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user runs out of space, moves a project to a bigger disk and leaves a link at the old path. Every other program
follows the link. New sessions and new terminal tabs in that folder work. Restart refuses each session that was started
there, now and on every later try: "working directory … now resolves to …, not to … where this session was created;
refusing to relaunch its agent somewhere else". Moving a home directory does this to every session under it. If the
folder was renamed, Restart says only that it does not exist. Neither message says what the user can do, and the one
route that could keep the conversation asks for a conversation ID that Farhelm knows and never shows.

## Details

`ensure_cwd_identity` (`crates/farhelm-supervisor/src/service/core.rs:3872-3901`) compares the resolved path with the
one recorded when the session was created and refuses any difference. Restart calls it at 13760, and the chat view's
agents at `service/core/direct_agents.rs:3424`. There is no override. The text for a missing folder is at
`core.rs:4442`.

What the other actions do, read from source:

- Restart with keeps the folder fixed (R-2S4A6) and is refused in the same way.
- Replace of a moved and linked folder works but starts a new conversation. For a missing folder it fails with the same
  words, and the old session is kept.
- Clone lets the user choose the folder and, under More options, name a conversation to continue. That is the only way
  to keep the conversation, and nothing mentions it.
- The conversation ID is not shown. A search for `captured_conversation` finds nothing in
  `crates/farhelm-proto/src/lib.rs`, the desktop app or the helm's replies. The app only has fields that ask for one.

The guard is reasonable for a link that now leads to another project. Terminal tabs do follow the link (R-J2AWW), so the
user sees a working shell in the folder that Restart refuses.

A fix adds the remedy to both messages: put the folder or link back, or use Clone with the new folder and this
conversation's ID, and shows that ID with a way to copy it. A larger fix lets the user confirm the new location on
Restart. Tests at `core.rs:33505-33664` and 33947-33987 pin that the refusal names both paths.

Confidence: confirmed from source, not run. The unverified premise is that an agent can reopen its conversation from the
new folder, which depends on the agent and matters only for the Clone advice. Suggested bucket: other, because it needs
a folder move, moving it back repairs it and nothing is deleted. One reviewer suggested high, because every session in
the folder is affected at once.

R-VFWW4 says "Resolving a symlink to its target is acceptable" and that a launch never starts elsewhere. R-2S528
requires the error to name the directory. Neither accepts a refusal without a way on, and R-0GZCQ asks for an actionable
error. Folders that Farhelm made for a checkout fail earlier and in other words: `recloned-checkout-refuses-restart.md`
and `missing-checkout-restart-error-unnamed.md`. This came from the whole-product user-experience review.
