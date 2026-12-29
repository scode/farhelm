---
kind: fixed
---
In rare cases after a backup restore, a script that repeated its request to create a chat session could start a
second agent in the same conversation. Farhelm now returns the existing session or refuses the request while it
can't tell whether the session started.
