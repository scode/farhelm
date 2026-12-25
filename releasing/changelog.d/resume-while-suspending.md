---
kind: fixed
---
Resuming a Tensorlake sandbox that is still suspending, or starting a session in it, is now refused at once with the
reason. It could show Resuming for up to two minutes and then fail, and you couldn't manage the sandbox meanwhile.

For the curator: the two-minute wait was found by reading the code, not seen. It depends on Tensorlake not resuming the
sandbox by itself once it has suspended, which nobody has checked.
