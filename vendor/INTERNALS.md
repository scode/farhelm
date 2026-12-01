# Vendored crates: changing them

Rules for changing the vendored GPUI crates. Their version pins and when they are upgraded are in the crates' own
internals (R-N5DRS, R-47XMQ). `vendor/README.md` holds the procedure for every vendored tree (a change goes into the
tree and its patch file together) and the inventory of patch layers.

## Summary

**Patch layers**

- R-GMSQZ: Patched GPUI crates are vendored under `vendor/` with their patch files, per `vendor/README.md`.
- R-SKCWW: The `frame-source` GPUI layer keeps the `CVDisplayLink` frame source on macOS 14 and later, for typing
  latency; its costs are accepted (accepted gaps in detail).
- R-6XD7D: The `no-kde-blur` GPUI layer removes `wayland-protocols-plasma` (declared MIT, bundles LGPL protocol files)
  and GPUI's KDE-blur fallback, its only use.

## Rules

### R-GMSQZ: Vendored with patch files

Besides the layers ported from the GPUI prototype, Farhelm carries layers written for the shipping app; the inventory is
in `vendor/README.md`, "GPUI", and each layer is a directory under `vendor/patches/gpui/`.

enforced_by: review

### R-SKCWW: The frame-source layer

`frame-source` keeps GPUI's older `CVDisplayLink` frame source on macOS 14 and later.

Accepted gaps: slightly higher idle CPU, and no power-policy frame rates. The maintainer accepted both, and a `TODO.md`
entry revisits the layer.

Why: typing latency.

enforced_by: review

### R-6XD7D: The no-kde-blur layer

`wayland-protocols-plasma` is a crate declared MIT that bundles LGPL-licensed protocol files compiled into the Linux
build. GPUI's KDE-blur fallback was its only use, and Farhelm never asks for a blurred window.

Why: the LGPL files would break R-WT484 (no GPL-family code).

enforced_by: review
