# Waiting agent requests are listed by kind and host only, so several read the same

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Several agents run on the user's one machine, and three of them ask for something while the user is away. The user
returns to one open card and two rows below it that read the same: "Stop a session's agent and close its terminal tabs
From host build-box". They want to answer the agent they are working with first, but the rows do not say which session
asks or what it wants to act on. They open the rows one by one, and after each switch the answers are paused for a
moment. A screen reader reads the same words for each row.

## Details

Bucket: `other`. The full card is one press away.

`waiting_header` (`crates/gui/farhelm-gui/src/approvals/region.rs:545-590`) draws `model::summary`, which by design
never quotes a value, and the host's name. The accessible name holds the same two parts, and the hover help is always
"Switch to this approval dialog". The request already carries the asking session's title and the target. One session
cannot have two changes waiting (`R-3C414`), so its title usually tells the rows apart.

A fix adds the asking session's title, and where there is room the target's title, folder or site, to the row and its
accessible name.

Confidence: confirmed from source.

Coverage: `R-8H1WV` and `R-ZGZWJ` specify a list of headers without saying what each names. `R-FAE6X` requires the
session's name on a card and does not mention headers.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
