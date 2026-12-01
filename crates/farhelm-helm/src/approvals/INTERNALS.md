# Agent approvals: internals

Rules for changing the classification of link requests. What callers may rely on, including the wrapper provenance the
approval table trusts and the link cards and grants, is this module's CONTRACT; the link categories and their product
behavior are in the open-url-and-tunnels part.

## Summary

**Link requests**

- R-SGWYW: URL checks apply the terminal link predicate's raw-string exclusions before WHATWG parsing, cap at 4096
  bytes, keep the original string, and classify the parsed host without DNS.
- R-F85EP: IPv6 literals embedding IPv4 (`::/96`, `64:ff9b::/96`, `2002::/16`) are classified by that IPv4;
  `64:ff9b:1::/48` and `fec0::/10` are always local.

## Rules

### R-SGWYW: Checking a URL

Beyond R-5Q2Z8 (open-url refuses raw whitespace and control characters before parsing): `browser::permission_for_url`
does this, and the parsed host is used only for classification.

enforced_by: test:crates/farhelm-helm/src/browser.rs::browser_url_rule_preserves_the_terminal_link_boundary,
test:crates/farhelm-helm/src/approvals.rs::browser_native_failure_is_reported_and_invalid_urls_never_reach_the_opener

### R-F85EP: IPv6 literals that embed IPv4

Beyond R-X8BGV (the public and local-network link permissions): a public NAT64 or 6to4 address stays public.
`64:ff9b:1::/48` is local-use NAT64, whose embedding position varies, and `fec0::/10` is site-local; both are local
whatever follows the prefix.

enforced_by: test:crates/farhelm-helm/src/browser.rs::ipv6_literals_embedding_a_local_ipv4_address_are_local
