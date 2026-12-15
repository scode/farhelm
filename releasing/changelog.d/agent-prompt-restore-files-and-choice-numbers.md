---
kind: fixed
---

In an Antigravity (ACP) session, a prompt of attached files alone that a reconnect cut off before the host confirmed it
now comes back to the prompt box with its files, instead of vanishing when an earlier prompt was also files alone. A
prompt a reconnect puts back, or one the host did not take, keeps each file under the name it showed when you sent it.
An agent question with more than nine choices no longer shows a number beside the tenth and later choices, which no key
answers.

All three shipped in v0.47.0. Before this change those files came back under the name the host saved them as (spaces
and other characters made safe, and a number added when the name was taken), which could read as a different file. A
prompt taken back from the host's queue with Escape still comes back under the host's file names, since the queue lists
paths alone. Two related items from the same review needed no change on this base: the prompt box's "too long", "not
connected" and "still starting" refusals already show beside the note about a prompt that may not have gone (v0.47.0
shipped with that fix).
