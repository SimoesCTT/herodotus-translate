# Herodotus — store copy and checkout spec

## Live checkout links (wired 2026-12-26)
- Stripe: https://buy.stripe.com/cNi28keH50dz1BnfibbbG0C
- Payhip: https://payhip.com/b/q9cBE

Browser work for the parent agent (Stripe/Payhip cannot be done from the
build task). No upstream model branding anywhere in store copy; the model
attribution lives only in ATTRIBUTION.md / LICENSE-MODEL.md in the repos.

## Stripe (Singapore account) — browser task for parent agent
- Product: Herodotus Pro
- Price: US$9.00 / month, recurring subscription, billed monthly
- Description: Herodotus Pro — offline document and book translation
  between 102 languages including Malay and Portuguese. Batch folders,
  whole books, glossary and style control, no daily limit. Monthly unlock
  code emailed after payment. Support amexsimoes@gmail.com. No refunds.
- After creation: put the buy.stripe.com URL into `src/main.rs`
  (STRIPE_PRO_URL), README.md and docs/index.html, rebuild, push, verify
  the checkout page shows US$9/month. Do not make a test payment.

## Payhip (payhip.com/SimoesCTT) — browser task for parent agent
- Title: Herodotus — Translation (Pro)
- Price: US$9/month subscription if Payhip memberships allow; otherwise a
  US$9 digital product for one month of Pro, stated plainly. Do not invent
  a different price without Americo.
- Cover: docs/payhip-cover.png (1600×1600). Gallery: docs/cover.png,
  docs/logo.png.
- File delivered: herodotus-translate zip (repo archive) — or link-only
  product pointing to GitHub if Payhip allows. Unlock code emailed after
  payment (codes are private, never in the delivered file).
- No refund policy wording. Support amexsimoes@gmail.com.
- After creation: put payhip.com/b/... into src/main.rs (PAYHIP_URL),
  README.md, docs/index.html, push, verify the live page.

## Unlock codes
Monthly codes Dec 2026 – Dec 2028 are in the private code list held by
Americo (`Herodotus-Pro-codes-PRIVATE.txt`, never committed). Only SHA-256
hashes ship in the binary. Email the current month's code after payment,
and a fresh code on each renewal.

## Listing copy (Payhip / stores)
Herodotus — offline document and book translation on your own machine.
Your text never leaves your computer.

Translate whole books, textbooks, letters and manuscripts between 102
languages — including Malay and Portuguese — with no account, no cloud
upload and no per-word billing. Free demo: one document at a time, up to
10,000 characters, 3 a day. Herodotus Pro (US$9/month): batch translation
of many files or a whole folder, whole books with no size limit, glossary
control so names and terms stay consistent, style control, no daily
limit. Monthly unlock code emailed after payment.

Paragraph structure and code blocks are preserved. A Rust command-line
tool — std only, zero dependencies — running a 1.8-billion-parameter
translation model locally.

Install: Rust binary from GitHub (`cargo install --path .`), then
`herodotus setup`. Support amexsimoes@gmail.com. No refunds.

## Not to do
- Not AI Lounge. No Fedora/Copr. No refund policy. No upstream branding
  in listing, page or README (attribution file only).
