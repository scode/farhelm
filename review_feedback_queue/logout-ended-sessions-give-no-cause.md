# Agents ended by a host's logout come back as plain Exited, with nothing naming the cause

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some Linux servers end all of a user's programs when their last login closes. A user leaves agents running on such a
host, closes the laptop, and comes back in the morning. Every session there says "Exited", and opening one gives a guess
that its terminal "may have exited outside Farhelm, never started, or been lost on the host". Nothing says that the
logout ended them or that a setting on the host prevents it. The user restarts the agents and loses them again the next
night.

## Details

Bucket: `high`. Running work is lost repeatedly and the app doesn't say why. The loss itself comes from the host's
logout, and this item is only the missing explanation, which is why it is not `highest`. If the recorded status or the
card is found to lead the user into losing work that could still be saved, move it there. If the setup warning named
below proves to reach every affected user, `other` is enough.

The supervisor marks live sessions Interrupted only when the machine's boot id changed (`record_boot`,
`crates/farhelm-supervisor/src/store.rs:6989-7045`). When the user's service manager is stopped at logout and starts
again at the next login, the boot id is the same, so the sessions become Exited with an unknown code. The row's words
come from `ended_words` (`crates/gui/farhelm-gui/src/session_list/status.rs:416-450`) and the card's from
`crates/gui/farhelm-gui/src/session_pane/card.rs:280-283`.

Main has since changed the setup side: #6138 and #6155 make host setup and its container check warn that sessions may
end at logout, with the administrator's command. A host that was set up earlier, or a user who has forgotten the
warning, still gets no word when it happens. R-CZ0W6 specifies the unknown exit and does not address the missing cause.

A fix: when several live sessions vanished together without a reboot and lingering is off, say on the card and on the
host that the host ends programs at logout, and give the command from the setup warning.

Confidence: likely. The classification and the words are confirmed from source. Two premises are not verified: that
systemd stops the user's programs after the last login on such a host, and that no terminal records an exit or a signal
while being stopped, which would add a code but still no cause. A disposable Linux machine with lingering off settles
both.

This came from the whole-product user-experience review. It was read from source and not reproduced.
