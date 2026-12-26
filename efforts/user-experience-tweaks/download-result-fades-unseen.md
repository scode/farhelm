# "Saved to …" offers no way to reach the file

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a second copy of a file lands in Downloads, the result tells you which numbered name it got. You still have to find
that file yourself. You can't open it, show it in its folder or copy its path from the result.

## Details

The downloads list keeps results you may have missed (R-9XT34). That settles the original concern about the message
fading while you're in another app. What remains is whether to offer actions on the saved file. Clicking the status line
already puts it away (R-GJ3JZ), so an action there would need its own control.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
