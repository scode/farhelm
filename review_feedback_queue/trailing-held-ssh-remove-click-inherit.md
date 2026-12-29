# A held SSH Remove click can inherit a newly saved skip choice

Reviewed commit: 7c2cfe02db9d7dbc7a3053279e388b56c95f3266

## TLDR

A press begun while removal still asks could forget an SSH host without a question if an earlier permanent choice takes
effect before release.

## Details

Review hosts-2/l13 at 7c2cfe02db9d7dbc7a3053279e388b56c95f3266 (menu, pre-existing),
000335dc83edc809488fe1ee77288b2a4c452b3f (refusal, pre-existing)

Static comparison requested in synthesis. Under crates/gui/farhelm-gui/src/, hosts/remove.rs:308-330 starts a separate
preference save once removal is sent. Its question closes on host disappearance (lines 19-24). hosts/menu.rs:842-874 and
hosts/refusal.rs:279-303 call shown(), which accepts a newly presented choice after mouse down, unlike
prompt.rs:1491-1502. components/mod.rs:559-569 forwards mouse clicks. hosts/remove.rs:168-192 then submits when asks is
false. Revision establishes delivery across redraw. operations.rs:330-341 orders removal before the preference write
(hosts.rs:1627-1667). crates/farhelm-helm/src/ui_channel.rs:1155-1159,1206-1238 flushes the first command's effects
before starting the next. There is no modal wait for that second write.
vendor/gpui/src/elements/div.rs:2349-2364,3126-3134,3276-3309 preserves mouse down by element ID and invokes the latest
listener on release over the same item. hosts/remove/tests.rs:73-101 checks an unpresented change, not a mouse down
spanning its presentation. Use shown_before_press for choices that can change until release. This does not bypass an
already open question or delete an environment.

Suggested bucket: other. Confidence: likely, requires the previous save to take long enough to open a second menu and
press Remove, not timed. SSH registration is forgotten but supervisor work survives, and the earlier permanent choice
was explicit.

Possible coverage: R-DT3YT names skip preference. R-2TZ5M permits refreshing phase and build only. R-NJ35R covers
session survival.
