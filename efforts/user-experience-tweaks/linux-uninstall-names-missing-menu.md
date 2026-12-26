# Linux uninstall sends sandbox users to a menu item that does not exist

Reviewed commit: ca52fce61a389d03d6dd0e6e7a7bf5eb61419f71

## TLDR

Inside a sandbox or container the refusal says to choose Uninstall in Hosts. That menu only offers deletion, which also
removes the environment and its files.

## Details

In `crates/farhelm/src/uninstall/ownership.rs`, `linux_way_on` can give both choices without detecting the kind of
machine. Name Uninstall for an ordinary remote host and Delete sandbox or Delete container for the others. Warn that
deletion removes the whole environment and its files. Keep the separate manual instructions for standalone Linux.
