# A managed checkout leaves Git submodules empty without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches an agent on a managed checkout of a repository that uses Git submodules. The clone succeeds and the
checkout looks complete, but the submodule folders are empty, so the first build fails or the agent starts repairing
"missing" code. This happens again in every new checkout, and nothing says that a one-line post-clone command would fix
it.

## Details

The clone command (`crates/farhelm-supervisor/src/launch.rs:3254-3262`) has no `--recurse-submodules`, and taking a
ready checkout only fetches and fast-forwards (`spare_take.rs:89-190`). No text in the app, the website or the specs
mentions submodules.

The smallest fix documents `git submodule update --init --recursive` as a post-clone example. A better one prints a line
when the new checkout has a `.gitmodules` file, or initializes submodules as a visible step.

Confidence: confirmed from source.

Suggested bucket: `other`. A plain `git clone` behaves the same way and one command fixes it.

Possible cover: `R-20EX4` lists the steps without mentioning submodules. No rule accepts leaving them out.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
