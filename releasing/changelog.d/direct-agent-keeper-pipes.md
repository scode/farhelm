---
kind: fixed
---

On macOS, the helper that keeps a session's version of Farhelm installed while a directly integrated agent starts no
longer holds the agent's connection to Farhelm open. Before, an agent that closed that connection without exiting
could go unnoticed for as long as the helper ran.
