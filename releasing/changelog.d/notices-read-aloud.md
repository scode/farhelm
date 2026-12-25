---
kind: fixed
---

A screen reader now reads out the notices across the top of the window when they appear, such as a lost connection to
the helm, a session that didn't start or a voice recording that was stopped. Before, you found some of them only by
going there, and others not at all. A notice that is reported again is read out again.

The screens shown while Farhelm has no connection to its helm are read out too: reconnecting, taken over by another
window and refused. A screen reader couldn't find their words at all. The connecting screen at startup can be read now
as well, but may not be read out by itself.

While you dictate, "Opening microphone…", "Listening — speak now", a microphone error and the hint on how to cancel are
read out as they come.

Several other messages were visible but never read out, and now are: the warning that switching agents changed the
permissions, the reason Launch was refused, each step of a slow launch, a file that couldn't be attached, and why an
answer to one of Farhelm's questions failed.

Not tried with a real screen reader. Checked in the information that Farhelm gives to the system for one.
