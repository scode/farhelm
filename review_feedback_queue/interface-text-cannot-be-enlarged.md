# Text outside the terminal cannot be made larger

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with weaker eyesight finds the session list, buttons, hover help and confirmation questions too small. The text
size buttons and their shortcut enlarge only the terminal. Settings has nothing for the rest of the interface. The only
way left is to change the scale of the whole display, which changes every other app too.

## Details

Interface text sizes are fixed pixel values (`crates/gui/farhelm-gui/src/theme.rs:604-662`: 12, 13 and 14, with a few
smaller ones). The text size control (`crates/gui/farhelm-gui/src/terminal/text_size.rs`) reaches only terminals and the
transcript and editor of an agent Farhelm draws itself. No setting scales the rest. The user documentation says so:
"Farhelm does not zoom the rest of its interface".

Fix: an interface size setting that scales these values. Making Cmd or Ctrl with = and - do it while no terminal has
focus would follow what browsers do.

Suggested bucket: `other`. It hurts some users all the time, but display scaling is a way round it. Confidence:
confirmed from source and documentation. Not checked: whether the interface toolkit applies the operating system's own
text-scaling setting.

Possible cover: R-174A5 ("There is no interface zoom") and R-7V91N ("the rest of the UI keeps its size"), both in
`CONTRACT/terminal-core.md`. Neither gives a reason or says the effect on users is accepted. If it is intended, the rule
should say why.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
