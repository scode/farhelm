# Welcome says remote machines must be Linux, although remote Macs work

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A new user with a laptop and a Mac mini opens Farhelm to run agents on the mini. The first screen says "One window for
every coding agent you run, on your Mac and on any Linux box you can SSH to." They conclude that the mini cannot be used
and may never try to add it. Farhelm does support remote Macs, and nothing else on the screen corrects the impression.

## Details

`INTRODUCTION` (`crates/gui/farhelm-gui/src/welcome.rs:35`) is drawn both in the empty main pane and in the Welcome
dialog opened from Help (`crates/gui/farhelm-gui/src/welcome/content.rs:167`). Setup of remote Macs is specified by
R-24ZQJ and R-8P7CR (`CONTRACT/hosts-supported-setup.md`). The README and the documentation Overview word the same
sentence correctly: "whether locally on your Mac or on remote Linux machines and Macs over SSH".

Fix: use that wording in the app.

Suggested bucket: `other`. The statement is wrong for one group of users, and the guide corrects it. Confidence:
confirmed from source and documentation.

Possible cover: R-VY0JW (`CONTRACT/global.md`) lets the README introduction, the documentation Overview and their
artwork describe the main path alone. It does not name the Welcome screen, and both of those texts already mention
remote Macs.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
