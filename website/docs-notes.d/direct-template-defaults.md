# Direct launches and New use different defaults

Check “What a direct launch fills in” in `using/launch-templates.mdx` against R-JAC03 in
`CONTRACT/templates-quick-launch.md` (#6884). Direct shortcuts start on the helm's machine when placement is omitted.
Without a folder they use the destination's home, even with a session open on that host or a previous folder in history.
Opening New to finish that launch keeps the same draft. Picking a `tl:` result in the quick switcher opens ordinary New.

See `crates/gui/farhelm-gui/src/templates/dispatch_tests.rs`, especially
`every_direct_shortcut_ignores_previous_launch_choices` and `a_quick_launch_without_a_folder_starts_at_home`.
