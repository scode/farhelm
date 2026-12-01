# History: crates/gui/farhelm-gui/src/desktop

Read before changing or removing a cited rule; nothing here is a current rule.

## The browser app's build check

- undated (R-43VDK): the old browser app compared the helm's build stamp against the build compiled into its bundle, and
  on a mismatch prompted a reload and stopped its unattended terminal heartbeat and automatic reconnect; the desktop app
  has no counterpart, since it talks only to the helm it embeds; source: I0822.3

## The window frame's zoom check

- 2026-11-14 (R-DQP79): on a Mac, the zoom GPUI used to make after showing a restored maximized window came out a point
  short (1024 by 681 points on a 1024 by 682 visible area), so GPUI's exact check read the window as unzoomed and the
  next save forgot it was maximized; that is why a window within two points of its display's visible area counts as
  maximized; whether the zoom GPUI now makes before showing the window does the same has not been checked on a Mac;
  source: I0725.12.
