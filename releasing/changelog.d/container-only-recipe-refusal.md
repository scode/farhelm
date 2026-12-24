---
kind: fixed
---

When an agent runs `farhelm agent create --recipe` for a recipe that only runs in a container and leaves out
`--container-host`, Farhelm now tells it to name a host with that flag. Before, it could first ask you to set up
Tensorlake, which can't run that recipe.

Context: the refusal comes before any approval card, and Farhelm never picks a container host the agent didn't name.
Setting up an unfinished sandbox as an ordinary SSH host is still refused, now in the words Update already used; that
part needs no entry.
