---
kind: fixed
---

When an agent asks for your approval, more of the characters that don't show on screen now appear as codes such as
`<U+FE0F>` in its folder, command or message, and wherever else Farhelm shows a name, path or command. When an agent
asks a question and suggests an answer that holds such a character, the answer is also shown above its text box with the
character spelled out. Emoji like ❤️ look as they did before.

Context: the app and the command line already spelled out most invisible characters. This adds the ones left out until
now, mainly variation selectors, which are ordinary only inside an emoji. The command line writes them as `\u{fe0f}`.
Two things a user could notice: Japanese or Mongolian text that uses such selectors for letter shapes now shows the
codes, and a launch template field that holds one is read-only until it is removed and added again. Saved templates,
custom agents and settings that hold one still work.
