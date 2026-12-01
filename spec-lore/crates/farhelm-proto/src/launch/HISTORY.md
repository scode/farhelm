# History: crates/farhelm-proto/src/launch

Read before changing or removing a cited rule; nothing here is a current rule.

## Protocol changelog

- undated (R-CDEEH): version 16 introduced the durable optional structured launch snapshot carried with a create and
  `SessionInfo`; source: I0344.5
- undated (R-05AM3, R-4W7XQ, R-50PZM, R-B94ZK, R-BFYED, R-EQTSB, R-MH24P, R-MWNX1, R-Q190K, R-S9TBB): protocol 48 added
  the closed `Guarded` permission variant; source: I0498.5
- undated (R-2NW45, R-63DTB, R-98DHP, R-9C8NF, R-EC7RJ, R-JY8JV, R-KXF2K, R-XT5P6, R-XTVNJ): protocol 49 added the
  closed `Custom` permission and `LaunchSelection::permission_flags`; source: I0502.1

## Retired designs

- undated (R-5XAQR, R-J31KR, R-SKATX, R-TWC9W): the earlier rootless Podman model, with the supervisor outside the
  container, is retired; stored `ContainerConfig` keeps decoding so what it left behind stays readable; source: I0827.1

## Port provenance

- undated (R-MWNX1): the old browser app kept a local mirror of the remembered permission that applied the same discard;
  the desktop app keeps no mirror; source: I0498.8
- undated (R-53JY9): `reconcile_harness_selection` moved into the protocol crate from the UI, together with the
  model-catalog row type; source: I0866.2
