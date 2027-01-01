# The session bar microphone menu lacks the keyboard search available for the same choice in Settings

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Typing a device name finds it in Voice settings but does nothing in the session bar or recording picker.

## Details

Review report menus-1/l5 on a13308fc7a0988d0df44904a6786e03eeee5252b

Under crates/gui/farhelm-gui/src/, voice/overlay.rs:895–961 opens a button-backed picker, 1034–1068 snapshots devices,
1082–1106 exposes MenuListPopup and MenuListOption like components/select.rs:799–837, but without the key listener
at 829. layers.rs:3982–4006 supplies navigation only. settings/voice.rs:294–316 uses Select. R-PNDBS says open or closed
choice dropdowns, except Host. R-DB88V calls these Select and voice/CONTRACT.md:2–6 calls this a menu and pins only
R-D7J94 for navigation. Synthesis narrows the claim to the open session bar list. session_pane/details.rs:444 uses
Picker::Details. voice/overlay.rs:914–919,1091–1096,1122–1142 saves the UID with no continuation, the same operation and
target as settings/voice.rs:316–329 per R-PPJJJ. R-KJ5VF requires identical behavior absent a GUI necessity. Even if the
closed Role::Button differs from Role::ComboBox, the open focused option lists have the same roles and no text field or
distinct keyboard owner to prevent matching. Exclude the kept recording action at overlay.rs:838–844 since it may also
resume recording. Share the matcher and pin R-PNDBS, retaining the recording ID and UID until explicit activation.

Suggested bucket: other, inconsistent convenience. Confidence: likely under R-KJ5VF even if the closed button is outside
R-PNDBS.

Possible cover: R-DB88V, R-PPJJJ, R-KJ5VF

Proposed drop: none
