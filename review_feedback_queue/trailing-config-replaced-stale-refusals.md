# SettingsDialog::configuration_replaced leaves stale switch/radio refusals and lacks a generation guard for in-flight spare/trust/hook reads

Reviewed commit: 4f0df7b5a531df4295bfd7bdafb8029bcad16cee

## TLDR

After a configuration import replaces Settings, old save-failure alerts on preference switches, Appearance, Terminal web
links, and Hosts' idle auto-suspend picker remain visible, and an in-flight pre-import read of the Checkouts spare
switch or an agent trust/hook switch can overwrite the reset state with the pre-import value.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### SettingsDialog::configuration_replaced leaves stale switch/radio refusals and lacks a generation guard for in-flight spare/trust/hook reads

Reviewer record `config-bundle-gui/l2` (finding, log line 6); location: `crates/gui/farhelm-gui/src/settings.rs:1913`.

Reviewed commit: 4f0df7b5a531df4295bfd7bdafb8029bcad16cee Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: After a configuration import replaces Settings, old save-failure alerts on preference
switches, Appearance, and Terminal web links remain visible, and an in-flight pre-import read of the Checkouts spare
switch or an agent trust/hook switch can overwrite the reset state with the pre-import value. Details: At
eb65f30ac97ace103892d916d4adaabb1ef9858b, `SettingsDialog::configuration_replaced`
(crates/gui/farhelm-gui/src/settings.rs:1913-1937) clears lazily loaded sections, `self.tunnels.failure`,
`self.refused`, `self.key_conflict`, and `self.focus_on`, and resets `self.spare`, `self.trust`, and `self.hooks` so
each section re-reads imported state. Two gaps remain:

1. Stale refusals on preference switches, Appearance, and Terminal web links: `self.switches[i].draft`,
   `self.appearance`, and `self.link_click` are never reset (`Draft::load(...)`). Their `Draft::refusal()` fields
   (crates/gui/farhelm-gui/src/drafts.rs:72,103) are rendered as danger alerts by `choices::group`
   (crates/gui/farhelm-gui/src/settings/choices.rs:741-751), `appearance::section`
   (crates/gui/farhelm-gui/src/settings/appearance.rs:149-153), and `terminal::links`
   (crates/gui/farhelm-gui/src/settings/terminal.rs:171-175). Because `import_refusal` checks `forms_busy` (which checks
   `OpKey::preferences()`), none of these drafts is saving when `configuration_replaced` runs, so resetting their
   `Draft`s is safe and clears stale pre-import failure alerts.
2. Un-fenced pre-import reads on `SettingsDialog`: Unlike lazily loaded child entities (`ntfy`, `file_types`,
   `credentials`, etc.) which are dropped on import so stale read callbacks fail weak-entity upgrade, `self.spare`,
   `self.trust`, and `self.hooks` live directly on `SettingsDialog`. Their reads
   (`crates/gui/farhelm-gui/src/settings.rs:1114-1145`) go over the UI channel's ordered lane (`operations::read`,
   keyless per R-B756T so `forms_busy` does not block import while they are in flight), while `import_config` runs over
   plain HTTP. If a pre-import read (e.g., queued behind a slow ordered command) completes after
   `configuration_replaced` resets `spare`/`trust`/`hooks`, its callback unconditionally calls `read_answered(answer)`
   with no generation check, setting `Known::Read(pre_import_value)` while `read_started` is still `false` (or
   `checkout_fields` is `None`). On revisiting the section, `show()` starts a fresh read without resetting `state` to
   `Known::Reading`, so the switch immediately renders as available and interactive with the stale pre-import value
   until the fresh read answers. (Note: `recipes` and `custom_agents` inline footer Delete prompts are held on the
   dropped child entities and close cleanly per R-2805S.) How to verify: (1) trigger a refused
   switch/appearance/link-click save in Settings, then complete a config import and revisit that section to observe the
   stale refusal alert; (2) queue an unanswered `GET` for spare/trust/hook, run a config import, deliver the pre-import
   `GET` reply, and revisit the section. Fix: in `configuration_replaced`, reset each
   `switch.draft = Draft::load(false)`, `self.appearance = Draft::load(Preference::System)`, and
   `self.link_click = Draft::load(LinkClick::Intercept)`, and increment a `config_generation: u64` on `SettingsDialog`
   that the `read_spare`, `agent.read`, and `read_hook_setup` callbacks check before applying `read_answered`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-gui/l2` (finding), group `config-bundle-gui`, findings log line 6

### Extension from review through a0bcc9b1 (`#5840`): `self.idle_auto_suspend` refusal also survives `configuration_replaced`

Reviewer record `auto-suspend-gui/f2` (finding, log line 9); location: `crates/gui/farhelm-gui/src/settings.rs:1919`.

- Reviewed commit: `38236e9883e094f3b71fa5fce629ac85758738e7`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none` (extends item 1 of this finding to the new `idle_auto_suspend` preference picker added in
  `#5840`)

Commit `38236e9883e094f3b71fa5fce629ac85758738e7` (`#5840`) added `self.idle_auto_suspend: Draft<u32>` for Settings ->
Hosts' auto-suspend picker and updated the doc comment on `SettingsDialog::configuration_replaced`
(`crates/gui/farhelm-gui/src/settings.rs:1916-1944`) to list "Hosts' idle timeout" alongside switches, Appearance, and
Terminal's link choice as needing no reset on import. Because `Draft::refusal`
(`crates/gui/farhelm-gui/src/drafts.rs:83,167,190`) is not cleared by pushed preference snapshots (only by the next
`drafts::save`), a failed idle-timeout save before a configuration import leaves `settings-idle-error` ("Could not save
the auto-suspend setting. Try again.") visible under the newly imported duration on return to Settings -> Hosts.
Resetting `self.idle_auto_suspend = Draft::load(farhelm_proto::DEFAULT_IDLE_AUTO_SUSPEND_MINUTES)` (or clearing its
refusal alongside `self.switches`, `self.appearance`, and `self.link_click`) in `configuration_replaced` is safe because
`R-818J3` refuses import while any `OpKey::preferences()` save is in flight.

Provenance (extension): Trailing code review of
`2f628b9662b79546d68a7dcb68b49fe98d8840f3..a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00` (run
`c892217e-7277-435f-8406-07b33623bd35`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `auto-suspend-gui/f2` (finding), group `auto-suspend-gui`, findings log line 9
