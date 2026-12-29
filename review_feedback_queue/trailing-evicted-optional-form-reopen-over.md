# An evicted optional form can reopen over chat after a blocking question settles

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

An older optional form can take over the editor without another press on Answer when a blocking question goes away.

## Details

Review codex-7/l3 at 4202cc9c28b46500c00eb1f7758f80980186f53e

Extended with eviction and producer evidence. Under crates/gui/farhelm-gui/src/,
direct_agent/view/question_dock.rs:736-764 stores open on engagement and :466-471 preserves that decision on switching.
An unsent draft alone does not protect the view per direct_agent/view.rs:3272-3299 and session_pane.rs:915-960. On
return after eviction, a snapshot can include both forms (supervisor direct_agent/codex/requests/forms.rs:70 and
requests.rs:329-333). drafts.rs:752-758,785-800 retains the open flag. question_dock.rs:421-450 shrinks only a mounted
dock, absent here. Lines 510-520 mount the blocking form. On settlement :199-208 restore the optional form as engaged,
contrary to direct_agent/INTERNALS.md:1326-28 R-F8PMQ. tests/questions.rs:2116-2155 minimizes first, so misses this
case. Check open across eviction and that snapshot. Minimize displaced stored optional forms too while retaining
answers.

Suggested bucket: other, unexpected editor displacement Confidence: confirmed by source

Possible coverage: none
