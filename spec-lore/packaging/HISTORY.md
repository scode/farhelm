# History: packaging

Read before changing or removing a cited rule; nothing here is a current rule.

## The Dioxus app's build

- undated (R-X3N6Y): the Dioxus app that the GPUI app replaced could not be an ordinary cargo build: dx had to write its
  assets' names into the binary after the link, and the binary embedded the web bundle and served it to a webview. None
  of that is left; source: I0720.2
- undated (R-DT3KE): before the GPUI migration the release mark was the presence of `FARHELM_UI_DIST`, the path to the
  web bundle a release embedded, because a release build was exactly a build that embedded a UI; with no web bundle
  left, the fact got a name of its own; source: I0722.2
