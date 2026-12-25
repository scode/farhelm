# On a Mac, a repository with branches that differ only in case likely cannot be checked out

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user on a Mac launches an agent on a new checkout of a team repository in which somebody once pushed two branches such
as `Fix-login` and `fix-login`. Git prints an error about branches the user has never heard of, Farhelm downloads
everything a second time, and the launch fails. Every further try fails the same way, while a plain `git clone` of the
same repository in a terminal works.

## Details

`init_and_fetch` (`crates/farhelm-supervisor/src/launch.rs:3273-3297`) creates a bare repository and fetches all
branches and tags into it. Any error exit fails the clone step, after one rebuild (`repo_cache.rs:81-115`), and there is
no clone without the cache (`R-HQ05T`). Nothing in the code or the rules handles names that differ only in case.

On a disk that ignores case, Git's default storage puts both names in the same file. Public write-ups describe
`git fetch` failing for such branches on default Mac disks, with a message about references that "only differ in casing"
in newer Git, while a first `git clone` works because it writes all names into one packed file.

To settle it, run `git init --bare` and Farhelm's fetch against such a repository on a default Mac disk and look at the
exit status. A fix uses reftable storage for the cache where Git supports it, goes on when only some names could not be
stored, or falls back to a clone without the cache.

Confidence: likely. Farhelm's part is confirmed from source. The unverified premise is that the first fetch into an
empty bare repository exits with an error there; the write-ups are secondhand.

Suggested bucket: `high` if the premise holds, because the repository cannot be used with managed checkouts on that Mac.
Otherwise drop it.

Possible cover: `R-V7A8S` and `R-HQ05T` specify the cache and that there is no way past its failure, without mentioning
this case. If the premise fails, the filter "Harm whose route is not established in shipped code" applies.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
