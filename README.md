# Herodotus — translation

![Herodotus — golden bust, ribbons of script between scrolls, corn emblem](docs/cover.png)

**Offline document and book translation on your own machine. Your text
never leaves your computer.**

Herodotus of Halicarnassus travelled the known world asking every people
for its own account of itself, and wrote the *Histories* so those accounts
could be read side by side. This Herodotus does the travelling for your
documents: whole books, textbooks, letters and manuscripts carried from
one language to another locally — no account, no cloud upload, no
per-word billing.

Herodotus is a Rust command-line tool — std only, zero dependencies, one
small binary — running a 1.8-billion-parameter translation model locally
through a llama.cpp-compatible runtime.

Landing page: https://simoesctt.github.io/herodotus-translate/
Model: https://github.com/SimoesCTT/herodotus-model

## Languages — 102, including Malay and Portuguese

Herodotus translates between **102 languages**. Malay (`ms`) and
Portuguese (`pt`) are both first-class: translate a Malay textbook into
English, an English book into Portuguese, or Portuguese straight into
Malay. Also English, Chinese, French, Spanish, Indonesian, Arabic,
Japanese, Korean, German, Italian, Russian, Hindi, Thai, Vietnamese,
Filipino, Greek, Welsh and many more — run `herodotus languages`, or name
any supported language in full: `--to "Portuguese"`.

## Pricing — pay to use

| | Free demo | Herodotus Pro — US$9/month |
|---|---|---|
| Documents | 1 at a time, 3 a day | Batch: many files or a whole folder |
| Size | Up to 10,000 characters | Whole books, no size limit |
| Glossary | — | Terminology control (`king = raja`) |
| Style | — | Formal, literary, plain… |
| Daily limit | 3 documents | None |

**Subscribe to Herodotus Pro (US$9/month):** [Stripe checkout](https://buy.stripe.com/cNi28keH50dz1BnfibbbG0C) or [Payhip](https://payhip.com/b/q9cBE). Your monthly unlock code is emailed after payment.

```bash
herodotus unlock YOUR-CODE
herodotus status
```

A code unlocks Pro until the end of its month; a fresh code is emailed on
each renewal. Support: amexsimoes@gmail.com. No refunds.

## Install

```bash
git clone https://github.com/SimoesCTT/herodotus-translate
cd herodotus-translate
cargo install --path .            # builds the Rust binary: herodotus
herodotus setup                   # downloads the model once (about 1.3 GB, checksum-verified)
```

You also need a local llama.cpp-compatible runtime (`llama-completion` or
`llama-cli`) on your PATH or in `~/.herodotus/bin`; `herodotus status`
tells you plainly if it is missing. After setup, translation is fully
offline.

## Use

```bash
# Free demo: one document into Malay
herodotus translate chapter1.txt --to ms -o bab1.txt

# A sentence into Portuguese
herodotus text "The histories of Herodotus" --to pt

# Pro: a whole book, with a glossary so names and terms stay consistent
herodotus translate book.md --to ms --glossary terms.tsv -o buku.md

# Pro: a whole folder at once
herodotus translate manuscripts/ --to pt --output-dir manuscritos/

# Pro: style control
herodotus translate letter.txt --to en --style formal
```

Glossary file: one `source = target` pair per line (tab or `=>` also
work). Paragraph structure and fenced code blocks are preserved;
oversized paragraphs are split on sentence boundaries, so a whole book
translates chunk by chunk without losing its shape.

## Honest limits

- The 1.8B model is chosen so translation runs on an ordinary laptop CPU;
  it is fast and private, not a substitute for a human translator on legal
  or literary work. Check important output.
- Input is plain text and Markdown (`.txt`, `.md`). Convert EPUB/PDF/DOCX
  to text first.
- The model and runtime are separate downloads; Herodotus says plainly if
  either is missing instead of failing silently.

## Licence

- **Herodotus wrapper code** (this repo): Source-Available Licence 1.0 —
  individual use open; Linux distributions may not package or redistribute
  without prior written permission. See `LICENSE`.
- **Translation model weights**: Apache License 2.0, full text in
  `LICENSE-MODEL.md`, attribution in `ATTRIBUTION.md`. Anyone may use the
  weights commercially under that licence, keeping the notices.

## Support

amexsimoes@gmail.com — Americo Simoes (OLYSSIPO).
