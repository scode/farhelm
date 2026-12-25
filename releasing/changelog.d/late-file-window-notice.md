---
kind: fixed
---

If **Settings → Export & import** closes while its save or file window is still open, choosing a destination or a file
there now shows a notice that nothing was exported or imported. The same happens when the app loses its connection
meanwhile. Before, the choice was dropped without a word, so an export could look finished when no file had been
written. Cancelling the window still shows nothing.

A save window that is still open can also start an export while Settings asks about unsaved changes. **Discard** then
waits for a running export instead of closing Settings over it. If the export then fails, Settings shows why; if it
succeeds, Settings asks about your changes again.
