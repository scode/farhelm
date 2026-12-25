# The question before creating a sandbox gives the default idle delay, not the user's own

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Months ago a user turned automatic suspension of idle sandboxes off, or set it to several hours. Creating a sandbox now,
they read that Farhelm "suspends idle sandboxes after 30 minutes by default". They take that as what will happen, leave
the sandbox idle with Farhelm open, and it keeps running and costing money.

## Details

`CreationSummary::new` uses the constant `DEFAULT_IDLE_AUTO_SUSPEND_MINUTES`
(`crates/gui/farhelm-gui/src/environment_ui.rs:382` and `:404-410`). The help on Host has the same sentence as fixed
text (line 867), and so does the plan the user can copy (`crates/farhelm-helm/src/environment/mod.rs:641-651`). The
stored value is in the preferences the window already holds (`crates/gui/farhelm-gui/src/settings/choices.rs:80-90`).

Fix: state the current value, for example "Automatic suspension is off, so this sandbox runs until you suspend it", and
mention the default only when nothing is stored.

Confidence: confirmed from source. Suggested bucket: `other`: the sentence is literally true and the user made the
change.

Possible cover: R-1FQYB and R-HW2HV ask the question to explain both timeouts and give the default. They do not say that
the user's own setting may be left out.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.
