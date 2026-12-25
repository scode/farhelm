# Repeating a create with its old retry key says "created" although nothing new was started

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A retry key keeps answering with the session it first made. If that session failed at once, because its program was
missing, or ended yesterday, the same command with the same key still asks the user, prints the old session's ID and
says "created". No agent is running. Both the agent and the user believe that work has started.

## Details

`replay_created_session` (`crates/farhelm-supervisor/src/service/core.rs:11348-11445`) returns the stored session, with
nothing that marks it as a replay. The test at `core.rs:32299-32415` pins that an ended session is replayed instead of
started again. The helm answers with the same `Created` reply as for a new session
(`crates/farhelm-helm/src/agent_requests.rs:5083-5093`), whose own documentation says that the tag "makes no novelty
claim". The command nevertheless prints "created" with ID, title, host and folder
(`crates/farhelm/src/main.rs:2866-2905`). The approval card is shown before the host is asked, so it cannot say that the
key was used before.

The manual tells agents to retry with the same key and not to make a new one. It does not say that a key belongs to one
session until that session is deleted.

Returning the existing session is right after a lost reply. Fix the words: say that this key already created the
session, give its status, and say to use a new key or restart it. Add the key's lifetime to the manual.

Suggested bucket: `other`, because only agents and scripts with keys meet it, and the session list shows the truth. It
is close to `high`, since success is reported for work that did not start.

Confidence: confirmed from source for the reply and its text. That an agent reuses a key in these situations is likely,
not observed.

Possible cover: R-ZEPEX, R-J2SY6 and R-MPB3Y specify returning the existing session. None accepts presenting it as new.
`keyed-refusal-repeats-after-cause-fixed.md` is about stored refusals of the same keys.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
