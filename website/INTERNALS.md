# Website: changing the site and the feedback endpoint

Rules for changing the feedback endpoint's code and deployment. The editorial rule for the README introduction and the
docs Overview is R-VY0JW. How pages are written and which pages agents may edit are in `website/AGENTS.md` and
`website/EDITORIAL_RULES.md`; the endpoint's setup and operations procedure is `docs/feedback-endpoint.md`.

## Summary

**The feedback endpoint**

- R-SKSXW: The feedback endpoint is a Vercel function, `website/api/feedback.js`, deployed from the website project's
  `api/` directory beside the static site.
- R-HTKKK: The endpoint is plain JavaScript with no runtime dependencies, split into a pure handler and a thin
  `process.env` entry, so `node --test` tests the shipped handler.
- R-MEWRC: The GitHub repository and an Issues-write-only token come from Vercel environment configuration, never
  source; missing either refuses, and no reply or log carries either value, the message or the contact.
- R-5F04Z: Per-IP rate limiting is a Vercel firewall rule, not code; the kill switch is revoking the token or a firewall
  deny rule.
- R-TY4C3: The endpoint relies on the Vercel project's root being `website/` and the site building as plain static Astro
  without an adapter; the setup document repeats both.

## Rules

### R-SKSXW: Where the endpoint lives

The endpoint is a Vercel function in the docs website's project, which Vercel deploys from the project's `api/`
directory alongside the static site.

enforced_by: review

### R-HTKKK: A pure handler and a thin entry

The pure handler, `website/feedback/handler.js`, takes the request, the configuration and a GitHub client, and returns
the response; it sits outside `api/`, so Vercel does not deploy it as a function of its own. `website/api/feedback.js`
is the thin entry that reads `process.env` and passes the real client. So `node --test` tests the shipped handler with
injected configuration.

enforced_by: review

### R-MEWRC: Secrets live in Vercel's configuration

The repository is `FEEDBACK_GITHUB_REPO` (as `owner/name`), and the token, with Issues write on that repository only, is
`FEEDBACK_GITHUB_TOKEN`. When either is missing the function refuses. No response or log line carries either value, nor
the message or the contact.

enforced_by: test:website/feedback-tests/handler.test.js::a missing or malformed configuration refuses with 503 and
names nothing, test:website/feedback-tests/handler.test.js::a GitHub refusal or failure is a 502 that leaks nothing,
review

### R-5F04Z: Rate limiting and the kill switch

The per-IP rate limit is a Vercel firewall rule on `/api/feedback` rather than code in the function. Both kill switches
(revoking the token, adding a firewall deny rule) take effect immediately.

Why: refused traffic never runs the function.

enforced_by: review

### R-TY4C3: Deployment facts the repository cannot show

The Vercel project's root directory is `website/` (where `website/vercel.json` lives), and the site keeps building as
plain static Astro output with no Vercel adapter, as it does today.

enforced_by: review
