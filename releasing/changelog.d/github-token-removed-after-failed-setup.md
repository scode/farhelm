---
kind: fixed
---

Choosing no GitHub token for a sandbox or container now removes the token at its next connection even if setting up the
GitHub CLI there had failed. Before, the token stayed and new sessions kept getting it.

Context: when a token delivery is interrupted, Farhelm may set up the GitHub CLI as Git's credential helper there once
more, which replaces a github.com helper the user set in that sandbox or container since.
