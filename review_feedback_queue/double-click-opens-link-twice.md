# Double-clicking a link in the Farhelm interface opens or saves it twice

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Double-clicking a web address in a directly integrated agent's conversation opens two browser tabs. Double-clicking a
file path there can save the file twice.

## Details

Bucket: `other`, as recorded together with the same fault in terminals. That one is settled: a double- or triple-click
on a terminal link acts once (R-MMYJW, R-M5XPE). This file keeps the transcript's half, which was added to the finding
after its fix was decided and so has no outcome of its own.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9.

Location: `crates/gui/farhelm-gui/src/direct_agent/links.rs`, `pressed` and `released`.

Both take only the position and the modifiers, so nothing there knows that a press is the second of a pair. A web
address that opens in the browser needs no display first, and the second release calls `open_url` again. For a file, the
first press closes its preview and a new one opens after the release; once that is on screen, the next click saves
again, the second copy under a free name beside the first. This happens whatever program runs, and no word is selected
on the second click that could stop it.

The fix is the terminal's: pass the click count on, and drop a link press whose count is above 1 unless the link is held
back after a refusal, whose explanation the press has just cleared. R-M5XPE's detail says that the transcript judges
each click on its own, as an exception to R-Z6HX9, so that sentence goes with it, and R-MMYJW speaks of terminal links
only.

Confidence: confirmed from source for web addresses. For files it is likely, on the unverified premise that the new
preview is on screen before the second press. Nothing was run.
