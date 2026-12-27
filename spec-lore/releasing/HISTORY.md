# History: releasing

Read before changing or removing a cited rule; nothing here is a current rule.

## Build targets

- undated (R-VR36A, R-37ZW7, R-SZXJV, R-YQ3RV, R-JJPMT): the retired hand-written release workflow cross-compiled the
  Linux artifacts with cargo-zigbuild; that stopped being necessary once GitHub's arm64 Linux runners were generally
  available; source: I0805.2
- undated (R-SZXJV, R-37ZW7, R-VR36A, R-YQ3RV, R-JJPMT): the audit that rejected cross-building the Mac artifacts was
  made for the old webview app, whose frameworks were WebKit and AppKit. A second reason dx added (it patched asset
  names into the binary where that binary was linked) went away with dx; source: I0805.6

## Corrections at the spec split

- undated (R-N1QHZ): the old text said that the old product spec's phrase "predicated on whatever cross-compiled
  binaries are available" becomes exactly the release's target list; that phrase was no longer in the product spec at
  the frozen revision, so the rule now names the remote provisioning rule R-1GV0H instead; source: I0807.2

## Parallel candidate workflow

The old GitHub inventory included dist-manifest.json, four unsigned checksum sidecars and optionally sha256.sum
(R-46SJX, R-BG01Y). Those files had no installed reader. Removing them leaves the separately signed site inventory
unchanged. The publication gate (R-WEVMD) replaces the generated workflow's embedded test steps.
