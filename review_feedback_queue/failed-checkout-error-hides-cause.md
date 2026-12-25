# A failed checkout is reported as a cache path and an exit number

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user mistypes a repository, has no access to it or is offline, and launches a managed checkout. The session shows
"Error", then a stage name, the path of a cache folder they have never heard of, a second longer path, and "cache fetch
exited with status 128". It reads as if Farhelm's storage were damaged. It does not name the repository, a likely cause
or a next step, and it does not say that Git's own message is in the session's terminal.

## Details

`run_preparation_child_process` (`crates/farhelm-supervisor/src/launch.rs:3344-3356`) reports only the stage and exit
status. `clone_from_repo_cache` (`:3231-3270`) prefixes the cache generation's path and then "repository cache {path}".
`abort_preparation` (`:3367-3407`) adds "preparation failed at stage clone". The app shows the whole text after "Error"
(`crates/gui/farhelm-gui/src/session_list/status.rs:444-448`). The cache fetch is the first contact with GitHub, so
nearly every name, sign-in and network failure takes this form.

If the repository was checked out on that host before, the fetch is tried twice and the text doubles with "; rebuilding
the cache also failed:" (`crates/farhelm-supervisor/src/repo_cache.rs:100-115`).

The same code words three other failures as badly. A ready checkout that cannot be updated says "spare fetch exited with
status 128" (`spare_take.rs:104`), although the app never calls it a spare, and does not say that no files were placed.
A failed post-clone command says "preparation failed at stage post-clone: post-clone exited with status 1"
(`launch.rs:3028-3034`), without saying that the clone worked or that the agent was not started. A host without Git says
"could not start the cache init command: No such file or directory" and never mentions Git.

To verify, read those functions. A fix leads with the outcome and the repository, for example "Could not clone acme/app
from GitHub. Git's message is in the terminal. Check the name, your access and the network, then use Clone to try
again.", keeps the cache path as trailing detail, and uses the words of Settings ("post-clone command").

Confidence: confirmed from source. The exit number 128 is Git's usual fatal status and was not observed.

Suggested bucket: `high`. This is the headline of an ordinary first-use failure and it points at the wrong thing.
Someone who gives more weight to the visible terminal output could choose `other`.

Possible cover: `R-HQ05T` requires the cache path in the error for a cache failure, not that a GitHub refusal reads as
one. `R-0GZCQ` asks for concrete, actionable errors.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
