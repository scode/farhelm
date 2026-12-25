# Settings pages about this app say they apply to "Every host on this helm"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Open Settings, Appearance, and the heading shows a hosts icon with "Every host on this helm". The theme changes
Farhelm's own window and nothing on any host. Notifications, Terminal and Sessions say the same. Voice and Export &
import say "This helm", so the difference looks meaningful. A user can reasonably wonder whether picking Light recolors
something on their servers.

## Details

`Scope::of` (`crates/gui/farhelm-gui/src/settings/frame.rs:83-103`) puts Sessions, Appearance, Terminal and
Notifications in the same group as Hosts, Checkouts, Containers and the agent pages, whose label is "Every host on this
helm" (`crates/gui/farhelm-gui/src/settings/frame.rs:105-112`). The dialog's subtitle repeats it for the whole dialog
(`crates/gui/farhelm-gui/src/settings.rs:214` and `:220`). The theme's own help says that System follows "each device's
own appearance" (`crates/gui/farhelm-gui/src/settings/appearance.rs:37-38`).

These choices live in the helm's shared preference row, so they do reach every window of this helm. "This helm", which
Voice already uses, or plainer words such as "Every window of this Farhelm", would be true. Reword the subtitle in the
same change.

Confidence: confirmed from source.

Suggested bucket: `other`. It confuses and does no harm.

Possible cover: `R-N04HD` says that a page heading shows its scope and does not say which words. The queued
`checkouts-page-claims-live-updates.md` concerns the hover help of the same label on another page.

This came from the whole-product user-experience review. It was read in source, not run.
