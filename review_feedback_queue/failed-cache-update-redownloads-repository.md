# One failed update of the saved repository copy makes a launch download everything again, unexplained

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has launched on a large repository before, so a new checkout normally needs only a small update. This time the
network drops for a moment, or they mistype the password at Git's prompt. Farhelm then starts over with an empty copy:
it downloads the whole repository again, or Git asks for the user name and password a second time. Nothing in the
terminal says why.

## Details

`refresh` (`crates/farhelm-supervisor/src/repo_cache.rs:81-115`) treats every failure of the update as a damaged cache,
creates a new one and runs the fetch again. `init_and_fetch` (`launch.rs:3273-3297`) reports only the exit status, so a
network or sign-in failure cannot be told from damage. Neither prints a line. For a ready checkout, a failed fetch
deliberately causes no second clone or prompt (`R-9ZF76`).

A fix prints a line before starting over, such as "Updating the saved copy of acme/app failed; downloading it again." A
better one rebuilds only when a local check shows the cache to be damaged.

Confidence: likely. The unverified premise is that Git exits with an error for ordinary network and sign-in failures,
which is its normal behavior.

Suggested bucket: `other`. The launch usually still works, at a cost in time and data.

Possible cover: `R-P6FAG` specifies one retry in a fresh cache after any failure, without accepting the cost or the
silence.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
