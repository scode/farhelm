# The uninstall summaries omit the instruction to explain how to delete retained hooks

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The short remote uninstall rule lets Farhelm list the hooks it keeps without explaining how to remove them. The local
rule has since been clarified.

## Details

### Source from `uninstall/l9`

Change under review: 94cefe745f8470ce946f536d68330fd5f44e3285

Location: `CONTRACT/install-local.md:100-102`

CONTRACT/install-local.md:100-102 says “names the retained data folders it knows and the hook files it finds on
completion” but :500-502 requires “the preview and completion name them and say how to delete them.” R-P7V02 only
requires showing kept data. CONTRACT/hosts-provisioning.md:112-113 says “the data directory and the hook files Farhelm
set up for agents stay (plan contents in detail)” but :482-483 says “the plan names them and says how to delete them.”
Merely naming files in both places satisfies the summaries while omitting a required action in ordinary operation.
Include deletion instructions and presentation points in both summaries, preserving the custom-location qualifications.
Code currently provides the instructions.

Suggested bucket: other, contract drift risk. Confidence: confirmed from text.

Possible cover: R-S2GM6, R-D9RM5

Proposed drop: none

Coverage check against bcdbb36d CONTRACT/install-local.md:102-105 R-S2GM6 and
CONTRACT/hosts-provisioning.md:114-116,503-514 R-D9RM5. The local summary now requires deletion instructions in preview
and completion. The remote summary still says hooks stay without requiring the plan to explain how to remove hooks found
in their standard locations. That requirement remains in the detail.
