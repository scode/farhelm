# The launcher blames the user for a setup change that may have arrived from elsewhere

Use “Launch canceled because the setup changed. Launch again when you're ready.” Keep the same neutral explanation when
a pending template was also dropped. No change-origin tracking is needed.

See `crates/gui/farhelm-gui/src/launcher/view.rs`. From plan `launcher-finds-agents-and-models`.
