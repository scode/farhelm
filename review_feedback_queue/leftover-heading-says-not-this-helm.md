# "Containers not on this helm" lists only this Farhelm's own containers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Settings, Containers has a section headed "Containers not on this helm". It lists only containers that this installation
of Farhelm made and that have no session. Someone who moved to a new laptop or reinstalled Farhelm would expect it to
show the old installation's containers, which still use memory and disk on their hosts. It says "None found" for those.
In the other direction, a user who does see a leftover there takes the heading to mean that it belongs to somebody
else's Farhelm and leaves it.

## Details

Bucket: `other`. The words mislead in an occasional situation, and nothing is lost.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Source and contract analysis
only; nothing was run.

The label is `LEFTOVERS_LABEL` (`crates/gui/farhelm-gui/src/settings/containers.rs:73`). `list_owned`
(`crates/farhelm-helm/src/environment/podman.rs:1764-1788`) filters `podman ps` by the label
`farhelm.helm=<this helm's tag>`, so another installation's containers never appear. The page's module doc calls the
list 'the containers this helm owns that no completed session on it holds'. A leftover that has its own entry in Hosts
on this helm is listed too (`ContainerLeftoverView.host`). The help below (`LEFTOVERS_HELP`) is nearer the truth
('aren't tied to any session here') but does not say that other installations' containers are left out.

The same heading pattern in Settings, Tensorlake does include other helms' sandboxes and marks them 'from another helm'
(R-PQ18N), so one pattern means two different things.

Fix: rename the section to what it holds, for example 'Leftover containers', and say in the help that containers made by
another Farhelm installation are not shown. Listing those containers, marked as such, would be more work and is a
separate choice.

Confidence: confirmed from source for the filter, the heading and the help. That an import gives the new installation
another tag was inferred from the export tests, which require that no installation identity is exported.

Possible cover: R-DNXMR states the heading's words without accepting the confusion, so a new heading changes that rule.
R-DBW0W describes the ownership label.
