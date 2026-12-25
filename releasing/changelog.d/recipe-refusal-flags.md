---
kind: fixed
---

When `farhelm agent create` can't start a session in a new sandbox or container because the recipe's name is wrong or the folder isn't `~`, the refusal now names the option to change (`--recipe` or `--cwd`). It used to say only "a flag".

A template that sets both a recipe and another folder is refused with the clearer wording too, in the app as well.
