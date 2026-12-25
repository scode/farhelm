# Farhelm keeps a second hidden copy of every repository that no setting mentions or frees

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user whose small server is running out of disk turns off "Keep a checkout ready for faster launches", as the docs
suggest for saving space. Nothing is freed at that moment. A second hidden copy of every repository they ever checked
out there, with all branches and tags, stays as well and goes on being updated. Settings and the docs speak of one extra
copy, and nothing in the app shows, names or removes the other. The promised removal after 30 days without use happens
only when Farhelm's background service on that host starts, which on a server can be months away.

## Details

Every ordinary checkout first fills `<state folder>/repo-cache/<owner>/<repo>.git`
(`crates/farhelm-supervisor/src/repo_cache.rs:24-29`, `launch.rs:3231-3297`), whatever the switch says. The switch's
help (`crates/gui/farhelm-gui/src/settings/checkouts.rs:50-55`) and the docs
(`website/src/content/docs/docs/using/start-a-session.mdx:162-166`) count one copy per repository and host. Line 150 of
that page mentions a "local repository cache" without its size or lifetime.

Removal by age, for both copies, is in `repo_cache::sweep` (`repo_cache.rs:152` on; 30 days at `:232`). Its one
production call is at supervisor startup (`service/core.rs:9063`). Turning the switch off only changes what the next
checkout of each repository does (`service/spare_builder.rs:334-344`).

A fix names both copies and their folders in the help and docs, runs the cleanup periodically, discards every ready
checkout soon after the switch goes off, and offers a way to clear a host's cached repositories.

Confidence: confirmed from source. The sizes were not measured.

Suggested bucket: `other`. It costs disk space and misleads, but nothing is lost.

Possible cover: `R-V7A8S` specifies the cache and its removal at startup after 30 days, without accepting that it is
undisclosed. The wrong claim that the next checkout on a host discards every cached clone was a separate item,
`spare-help-overstates-discard.md`, which the plan `checkout-spares-never-block` settled by correcting the help. That
plan does not cover what is recorded here.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
