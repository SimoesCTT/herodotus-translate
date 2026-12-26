//! Herodotus — offline document and book translation.
//!
//! Rust CLI, std only, zero dependencies. Herodotus drives a local
//! translation model (GGUF) through a local llama.cpp-compatible runtime
//! (`llama-completion` or `llama-cli`) installed on the user's machine.
//! Documents never leave the computer: no account, no cloud upload.
//!
//! Free demo: one document at a time, up to 10,000 characters, 3 a day.
//! Pro (US$9/month): batch folders, whole books, glossary (terminology)
//! control, style control, no size or daily limit. Unlock with the monthly
//! code emailed after payment: `herodotus unlock CODE`. Only SHA-256
//! hashes of codes ship in this binary.

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const VERSION: &str = "1.0.0";
const FREE_DOCS_PER_DAY: u32 = 3;
const FREE_MAX_CHARS: usize = 10_000;
const CHUNK_CHARS: usize = 1_500;
const MODEL_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/SimoesCTT/herodotus-model/main/model.json";
const DOC_EXTS: &[&str] = &["txt", "md", "markdown", "text"];

// month -> sha256(unlock code)
const CODE_HASHES: &[(&str, &str)] = &[
    ("2026-12", "39e9d5d0d893b6f26d069da22d329efd9f5c2d7e364c84e3ae5b387da0815bef"),
    ("2027-01", "74f1abeb121f28992910b2c4328a686069546d0a03fbf6217df3fd8c1f8af5b1"),
    ("2027-02", "ba903664a0156d8832fc1c4f225f0472b2af1857f434f1db9aee9fc6001279a8"),
    ("2027-03", "2f320e389156064f2c5b3c4d7915135824f5610345ece453b486ce779b0006b9"),
    ("2027-04", "7132496b94fbbfe3f8c4e8bf0bc93f8415df80ee678558cd9d21afe55b559e12"),
    ("2027-05", "1f1347eeb70494596a46d9658312a4679816d0a8b9cdc1ada2d14b67b21563c8"),
    ("2027-06", "0ec9b1813874201557d36447f36b5ce60b325815677ffd61aa6a7ec4e3f0b5d9"),
    ("2027-07", "344b50f612964482b323ef4973da52d5c7942175c1735f7d5d6d1dba9d288292"),
    ("2027-08", "ecbd21d7cb3928d69ffa22b8e57796cb414413fa5b2e9f074f5be11f6c7fbfb9"),
    ("2027-09", "f62a590aafc450178b22da80cdb1ba1c3ff9b1d7346674f44a28ded10602cade"),
    ("2027-10", "4c928d91ec6b7934bfd3da3ab52534eba37e14f608fccb882e36d2e60cf75fae"),
    ("2027-11", "9843413ba6b4551bbd5532f25ed63986287f305427c219dad724c2d4bec0fc91"),
    ("2027-12", "e06313560fef324084a08e536c02bb5f0a27481ee2ab690d6115391bb8b47d98"),
    ("2028-01", "42795ff2bddb4382c46f200755260bc30aef66589692e94d1c0e17555cc75480"),
    ("2028-02", "d27256b291e7354c91023cf6c5fb6c1bc8ed4294935cf9394871067163d5e88a"),
    ("2028-03", "338a774d6ecb2b8017ab8c069e7c1e909dbbbb73207fb56d8db742035fcc6405"),
    ("2028-04", "038ca03938238c03cb25695bc68828338974cf43d352134d071b1c5d0a520151"),
    ("2028-05", "27358aff1636450cf1995d07d1263b0041547dbc0a940506841cd8e9ef296f9f"),
    ("2028-06", "c41ba63176ffa8a8506e626acca661ecf374604090294abc3fc7143c79e4970f"),
    ("2028-07", "cfd08597d04e9174907d59f3c30023b9f786f4bf3f33e0b0a784e1f9139301ab"),
    ("2028-08", "d3209a6fd3a0fab38d10004893d2bbc849a4d4b552b58b2891f5c016f7fd6db2"),
    ("2028-09", "e4e945bebb34af911869fcd06aa0dfe89f7d9e9d69cab45ac33fcec630344532"),
    ("2028-10", "d2468e0d9753a1df51f27efbbbc0caf8c20a370b3fe3208de683a9ca463d4c52"),
    ("2028-11", "1a2feae9edd7e633239d084e1d7039ca8d6d68003982c18b67b9159b9bd9eec2"),
    ("2028-12", "3489359d7705d7537c86a6ff938e1fd5a1ac9e6b4f91819b70f2f0b8921ca9f2"),
];

// Filled in once the Singapore Stripe link and Payhip listing are live
// (see STORE-COPY.md). Until then subscription is by email.
const STRIPE_PRO_URL: &str = "https://buy.stripe.com/cNi28keH50dz1BnfibbbG0C";
const PAYHIP_URL: &str = "https://payhip.com/b/q9cBE";

/// Languages carried since the model's earlier generation (verified from
/// the model card), plus newly added languages named on the card. The
/// model supports 102 languages in total; any other language may be given
/// by its full English name, e.g. `--to "Welsh"`.
const LANGUAGES: &[(&str, &str)] = &[
    ("zh", "Chinese"), ("en", "English"), ("fr", "French"),
    ("pt", "Portuguese"), ("es", "Spanish"), ("ja", "Japanese"),
    ("tr", "Turkish"), ("ru", "Russian"), ("ar", "Arabic"),
    ("ko", "Korean"), ("th", "Thai"), ("it", "Italian"),
    ("de", "German"), ("vi", "Vietnamese"), ("ms", "Malay"),
    ("id", "Indonesian"), ("tl", "Filipino"), ("hi", "Hindi"),
    ("zh-Hant", "Traditional Chinese"), ("zh-TR", "Traditional Chinese"),
    ("pl", "Polish"), ("cs", "Czech"), ("nl", "Dutch"),
    ("km", "Khmer"), ("my", "Burmese"), ("fa", "Persian"),
    ("gu", "Gujarati"), ("ur", "Urdu"), ("te", "Telugu"),
    ("mr", "Marathi"), ("he", "Hebrew"), ("bn", "Bengali"),
    ("ta", "Tamil"), ("uk", "Ukrainian"), ("bo", "Tibetan"),
    ("mn", "Traditional Mongolian"), ("yue", "Cantonese"),
    ("kk", "Arabic Kazakh"), ("ug", "Uyghur"),
    ("el", "Greek"), ("cy", "Welsh"), ("si", "Sinhala"),
    ("ro", "Romanian"), ("ca", "Catalan"), ("pa", "Punjabi"),
    ("hu", "Hungarian"), ("gl", "Galician"), ("sd", "Sindhi"),
    ("bg", "Bulgarian"), ("eu", "Basque"), ("as", "Assamese"),
    ("sr", "Serbian"), ("af", "Afrikaans"), ("or", "Odia"),
    ("hr", "Croatian"), ("lb", "Luxembourgish"), ("kn", "Kannada"),
    ("sk", "Slovak"), ("mt", "Maltese"), ("ml", "Malayalam"),
];

fn language_name(input: &str) -> String {
    let key = input.trim();
    for (code, name) in LANGUAGES {
        if code.eq_ignore_ascii_case(key) || name.eq_ignore_ascii_case(key) {
            return name.to_string();
        }
    }
    // Unknown code: pass the user's words through as a language name, so
    // all 102 supported languages remain reachable by name.
    key.to_string()
}

// ---- SHA-256 (std-only, incremental so a 1.3 GB model can be verified) --
struct Sha256 {
    h: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total: u64,
}
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
    0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
    0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
    0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
    0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
    0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];
impl Sha256 {
    fn new() -> Self {
        Sha256 {
            h: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19],
            buf: [0u8; 64], buf_len: 0, total: 0,
        }
    }
    fn block(&mut self, chunk: &[u8]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4*i], chunk[4*i+1], chunk[4*i+2], chunk[4*i+3]]);
        }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (self.h[0], self.h[1], self.h[2], self.h[3], self.h[4], self.h[5], self.h[6], self.h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1);
            d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            self.h[i] = self.h[i].wrapping_add(*v);
        }
    }
    fn update(&mut self, mut data: &[u8]) {
        self.total = self.total.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.block(&block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            self.block(&data[..64]);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }
    fn hex(mut self) -> String {
        let bitlen = self.total.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buf_len != 56 {
            self.update(&[0]);
        }
        // Append length without counting it in `total` again: feed raw.
        let len_bytes = bitlen.to_be_bytes();
        self.buf[56..64].copy_from_slice(&len_bytes);
        let block = self.buf;
        self.block(&block);
        self.h.iter().map(|v| format!("{v:08x}")).collect()
    }
}
fn sha256_hex(data: &[u8]) -> String {
    let mut s = Sha256::new();
    s.update(data);
    s.hex()
}
fn sha256_file(path: &Path) -> io::Result<String> {
    let mut f = fs::File::open(path)?;
    let mut s = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 { break; }
        s.update(&buf[..n]);
    }
    Ok(s.hex())
}

// ---- dates / state -------------------------------------------------------
fn today() -> (i64, u32, u32) {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64).unwrap_or(0);
    let z = secs.div_euclid(86400) + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
fn this_month() -> String { let (y, m, _) = today(); format!("{y:04}-{m:02}") }
fn today_str() -> String { let (y, m, d) = today(); format!("{y:04}-{m:02}-{d:02}") }

fn state_dir() -> PathBuf {
    let base = env::var_os("HERODOTUS_HOME").map(PathBuf::from).unwrap_or_else(|| {
        env::var_os("HOME").map(|h| PathBuf::from(h).join(".herodotus"))
            .unwrap_or_else(|| PathBuf::from(".herodotus"))
    });
    let _ = fs::create_dir_all(&base);
    base
}
fn json_string_field(text: &str, field: &str) -> Option<String> {
    let pat = format!("\"{field}\"");
    let start = text.find(&pat)? + pat.len();
    let rest = text[start..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}
fn json_number_field(text: &str, field: &str) -> Option<u64> {
    let pat = format!("\"{field}\"");
    let start = text.find(&pat)? + pat.len();
    let rest = text[start..].trim_start().strip_prefix(':')?.trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

fn code_month(code: &str) -> Option<&'static str> {
    let digest = sha256_hex(code.trim().to_uppercase().as_bytes());
    CODE_HASHES.iter().find(|(_, hash)| *hash == digest).map(|(month, _)| *month)
}
fn pro_month() -> Option<String> {
    if let Ok(code) = env::var("HERODOTUS_PRO_CODE") {
        if let Some(month) = code_month(&code) {
            if month >= this_month().as_str() { return Some(month.to_string()); }
        }
    }
    let text = fs::read_to_string(state_dir().join("pro.json")).ok()?;
    let month = json_string_field(&text, "month")?;
    if month >= this_month() { Some(month) } else { None }
}
fn is_pro() -> bool { pro_month().is_some() }

fn upsell(feature: &str) -> String {
    let mut lines = vec![
        format!("{feature} is a Herodotus Pro feature (US$9/month)."),
        "Pro unlocks: batch folders, whole books, glossary control and style control, with no size or daily limit.".to_string(),
    ];
    if !STRIPE_PRO_URL.is_empty() { lines.push(format!("Subscribe: {STRIPE_PRO_URL}")); }
    if !PAYHIP_URL.is_empty() { lines.push(format!("Or buy on Payhip: {PAYHIP_URL}")); }
    if STRIPE_PRO_URL.is_empty() && PAYHIP_URL.is_empty() {
        lines.push("To subscribe, email amexsimoes@gmail.com and you will be sent the checkout link and your unlock code.".to_string());
    }
    lines.push("Then run: herodotus unlock YOUR-CODE".to_string());
    lines.join("\n")
}

fn free_usage_today() -> u32 {
    let text = match fs::read_to_string(state_dir().join("usage.json")) {
        Ok(t) => t, Err(_) => return 0,
    };
    if json_string_field(&text, "date").as_deref() != Some(&today_str()) { return 0; }
    json_number_field(&text, "count").unwrap_or(0) as u32
}
fn record_free_use() {
    let count = free_usage_today() + 1;
    let _ = fs::write(state_dir().join("usage.json"),
        format!("{{\"date\":\"{}\",\"count\":{count}}}\n", today_str()));
}

// ---- glossary / prompt / chunking ---------------------------------------
fn parse_glossary(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let parts: Vec<&str> = if line.contains('\t') {
            line.splitn(2, '\t').collect()
        } else if line.contains("=>") {
            line.splitn(2, "=>").collect()
        } else if line.contains('=') {
            line.splitn(2, '=').collect()
        } else { continue; };
        if parts.len() == 2 {
            let (a, b) = (parts[0].trim(), parts[1].trim());
            if !a.is_empty() && !b.is_empty() {
                out.push((a.to_string(), b.to_string()));
            }
        }
    }
    out
}

fn build_prompt(source: &str, target_name: &str, glossary: &[(String, String)], style: Option<&str>) -> String {
    let mut p = String::new();
    if !glossary.is_empty() {
        p.push_str("Reference the following translations:\n");
        for (a, b) in glossary {
            p.push_str(&format!("{a} translates to {b}\n"));
        }
    }
    if let Some(style) = style {
        p.push_str(&format!(
            "Please translate the following text into {target_name}. Note that the translation style must strictly conform to [{style}]. Note that you must ONLY output the translated result without any additional explanation:\n{source}"
        ));
    } else {
        p.push_str(&format!(
            "Translate the following text into {target_name}. Note that you should only output the translated result without any additional explanation:\n{source}"
        ));
    }
    p
}

/// Split a document into translation chunks, preserving paragraph breaks.
/// Fenced code blocks and blank lines pass through untranslated, marked
/// with a leading NUL so the caller can emit them verbatim.
fn chunk_document(text: &str) -> Vec<String> {
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_fence = false;
    let mut fence = String::new();
    let flush = |current: &mut String, chunks: &mut Vec<String>| {
        let trimmed = current.trim_end_matches('\n').to_string();
        if !trimmed.trim().is_empty() { chunks.push(trimmed); }
        current.clear();
    };
    for para in text.split("\n\n") {
        let para_trim = para.trim();
        // A self-contained fenced block in one paragraph passes verbatim.
        if !in_fence && para_trim.starts_with("```") && para_trim[3..].contains("\n```") {
            flush(&mut current, &mut chunks);
            chunks.push(format!("\u{0}{para_trim}"));
            continue;
        }
        if para_trim.starts_with("```") { in_fence = !in_fence; }
        if in_fence || para_trim.starts_with("```") {
            flush(&mut current, &mut chunks);
            fence.push_str(para);
            fence.push_str("\n\n");
            if !in_fence {
                chunks.push(format!("\u{0}{}", fence.trim_end_matches('\n')));
                fence.clear();
            }
            continue;
        }
        if para_trim.is_empty() { continue; }
        if current.chars().count() + para.chars().count() + 2 > CHUNK_CHARS && !current.is_empty() {
            flush(&mut current, &mut chunks);
        }
        // A single oversized paragraph is split on sentence boundaries.
        if para.chars().count() > CHUNK_CHARS {
            flush(&mut current, &mut chunks);
            let mut piece = String::new();
            for sentence in split_sentences(para) {
                if piece.chars().count() + sentence.chars().count() > CHUNK_CHARS && !piece.is_empty() {
                    chunks.push(piece.trim().to_string());
                    piece.clear();
                }
                piece.push_str(&sentence);
            }
            if !piece.trim().is_empty() { chunks.push(piece.trim().to_string()); }
            continue;
        }
        if !current.is_empty() { current.push_str("\n\n"); }
        current.push_str(para.trim_end());
    }
    if !fence.is_empty() {
        chunks.push(format!("\u{0}{}", fence.trim_end_matches('\n')));
    }
    flush(&mut current, &mut chunks);
    chunks
}
fn split_sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = text.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        cur.push(*c);
        if matches!(c, '.' | '!' | '?' | '。' | '！' | '？')
            && chars.get(i + 1).map(|n| n.is_whitespace()).unwrap_or(true) {
            out.push(cur.clone());
            cur.clear();
        }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

// ---- runtime -------------------------------------------------------------
fn find_runtime() -> Option<PathBuf> {
    if let Ok(p) = env::var("HERODOTUS_RUNTIME") {
        let path = PathBuf::from(p);
        if path.exists() { return Some(path); }
    }
    for name in ["llama-completion", "llama-cli"] {
        let local = state_dir().join("bin").join(name);
        if local.exists() { return Some(local); }
        if let Some(paths) = env::var_os("PATH") {
            for dir in env::split_paths(&paths) {
                let candidate = dir.join(name);
                if candidate.exists() { return Some(candidate); }
            }
        }
    }
    None
}
fn model_path(explicit: Option<&str>) -> PathBuf {
    if let Some(p) = explicit { return PathBuf::from(p); }
    if let Ok(p) = env::var("HERODOTUS_MODEL") { return PathBuf::from(p); }
    state_dir().join("herodotus-model.gguf")
}

fn run_model(runtime: &Path, model: &Path, prompt: &str) -> Result<String, String> {
    let output = Command::new(runtime)
        .arg("--model").arg(model)
        .arg("-p").arg(prompt)
        .arg("--jinja")
        .arg("-ngl").arg("0")
        .arg("-n").arg("4096")
        .arg("-st")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("could not run the local translation runtime {}: {e}", runtime.display()))?;
    if !output.status.success() {
        return Err(format!(
            "the local translation runtime failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

struct Options {
    to: String,
    glossary: Vec<(String, String)>,
    style: Option<String>,
    model: Option<String>,
    dry_run: bool,
}

fn translate_text(text: &str, opts: &Options) -> Result<String, String> {
    let target = language_name(&opts.to);
    let chunks = chunk_document(text);
    if chunks.is_empty() { return Ok(String::new()); }
    let runtime = if opts.dry_run { None } else {
        let model = model_path(opts.model.as_deref());
        if !model.exists() {
            return Err(format!(
                "translation model not found at {}.\nRun `herodotus setup` once to download it (about 1.3 GB), or point HERODOTUS_MODEL at a model file you already have.",
                model.display()
            ));
        }
        Some((find_runtime().ok_or_else(|| {
            "local translation runtime not found.\nHerodotus needs a llama.cpp-compatible runtime (`llama-completion` or `llama-cli`) on your PATH, in ~/.herodotus/bin, or named by HERODOTUS_RUNTIME. See the README for install notes.".to_string()
        })?, model))
    };
    let mut out_parts: Vec<String> = Vec::new();
    for chunk in &chunks {
        if let Some(verbatim) = chunk.strip_prefix('\u{0}') {
            out_parts.push(verbatim.to_string());
            continue;
        }
        let prompt = build_prompt(chunk, &target, &opts.glossary, opts.style.as_deref());
        if opts.dry_run {
            out_parts.push(format!("[dry-run prompt]\n{prompt}"));
        } else {
            let (runtime, model) = runtime.as_ref().unwrap();
            out_parts.push(run_model(runtime, model, &prompt)?);
        }
    }
    Ok(out_parts.join("\n\n"))
}

// ---- commands ------------------------------------------------------------
fn print_help() {
    println!("Herodotus {VERSION} — offline document and book translation");
    println!();
    println!("USAGE:");
    println!("  herodotus translate <file.txt|file.md|-> --to <lang> [-o out.txt]");
    println!("  herodotus translate <folder/> --to <lang> --output-dir <folder/>   (Pro)");
    println!("  herodotus text \"Hello world\" --to ms");
    println!("  herodotus languages");
    println!("  herodotus setup                 download the translation model once");
    println!("  herodotus unlock YOUR-CODE      unlock Pro for the code's month");
    println!("  herodotus status");
    println!();
    println!("OPTIONS:");
    println!("  --to <lang>        target language code or name: ms Malay, pt Portuguese,");
    println!("                     en English, zh Chinese, ... 102 languages in total");
    println!("  --from <lang>      source language (optional; detected by the model)");
    println!("  -o, --output FILE  write translation to FILE instead of stdout");
    println!("  --output-dir DIR   batch output folder (Pro)");
    println!("  --glossary FILE    terminology file, one `source = target` per line (Pro)");
    println!("  --style STYLE      e.g. formal, literary, plain (Pro)");
    println!("  --model FILE       model file (default ~/.herodotus/herodotus-model.gguf)");
    println!("  --dry-run          print the prompts instead of translating");
    println!();
    println!("Free demo: one document at a time, up to {FREE_MAX_CHARS} characters, {FREE_DOCS_PER_DAY} a day.");
    println!("Herodotus Pro US$9/month: batch, whole books, glossary, style, no limits.");
    println!("Support: amexsimoes@gmail.com. No refunds.");
}

fn die(msg: &str) -> ! {
    eprintln!("{msg}");
    exit(1);
}

fn check_free_limits(chars: usize) {
    if is_pro() { return; }
    if chars > FREE_MAX_CHARS {
        die(&format!(
            "This document is {chars} characters; the free demo translates up to {FREE_MAX_CHARS} characters at a time.\n{}",
            upsell("Whole-book translation")
        ));
    }
    if free_usage_today() >= FREE_DOCS_PER_DAY {
        die(&format!(
            "Free demo limit reached: {FREE_DOCS_PER_DAY} documents today.\n{}",
            upsell("Unlimited translation")
        ));
    }
}

fn cmd_translate(args: &[String]) {
    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut output_dir: Option<String> = None;
    let mut opts = Options { to: String::new(), glossary: Vec::new(), style: None, model: None, dry_run: false };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--to" => { i += 1; opts.to = args.get(i).cloned().unwrap_or_else(|| die("--to needs a language, e.g. --to ms")); }
            "--from" => { i += 1; let _ = args.get(i); }
            "-o" | "--output" => { i += 1; output = args.get(i).cloned(); }
            "--output-dir" => { i += 1; output_dir = args.get(i).cloned(); }
            "--glossary" => {
                i += 1;
                if !is_pro() { die(&upsell("Glossary control")); }
                let path = args.get(i).cloned().unwrap_or_else(|| die("--glossary needs a file"));
                let text = fs::read_to_string(&path)
                    .unwrap_or_else(|e| die(&format!("cannot read glossary {path}: {e}")));
                opts.glossary = parse_glossary(&text);
                if opts.glossary.is_empty() { die("glossary file has no `source = target` lines"); }
            }
            "--style" => {
                i += 1;
                if !is_pro() { die(&upsell("Style control")); }
                opts.style = args.get(i).cloned();
            }
            "--model" => { i += 1; opts.model = args.get(i).cloned(); }
            "--dry-run" => opts.dry_run = true,
            other if !other.starts_with('-') || other == "-" => {
                if input.is_none() { input = Some(other.to_string()); }
                else { die(&format!("unexpected argument: {other}")); }
            }
            other => die(&format!("unknown option: {other} (see herodotus --help)")),
        }
        i += 1;
    }
    if opts.to.is_empty() { die("missing --to <lang>, e.g. herodotus translate book.txt --to ms"); }
    let input = input.unwrap_or_else(|| die("missing input file (see herodotus --help)"));

    let path = Path::new(&input);
    if path.is_dir() {
        if !is_pro() { die(&upsell("Batch translation")); }
        let out_dir = output_dir.map(PathBuf::from)
            .unwrap_or_else(|| die("batch translation needs --output-dir <folder>"));
        let _ = fs::create_dir_all(&out_dir);
        let mut entries: Vec<PathBuf> = Vec::new();
        collect_docs(path, &mut entries);
        entries.sort();
        if entries.is_empty() { die("no .txt or .md documents found in that folder"); }
        let mut done = 0;
        for entry in &entries {
            let text = match fs::read_to_string(entry) {
                Ok(t) => t,
                Err(e) => { eprintln!("skip {}: {e}", entry.display()); continue; }
            };
            match translate_text(&text, &opts) {
                Ok(translated) => {
                    let name = entry.file_name().unwrap_or_default();
                    let dest = out_dir.join(name);
                    if let Err(e) = fs::write(&dest, format!("{translated}\n")) {
                        eprintln!("cannot write {}: {e}", dest.display());
                    } else {
                        println!("{} -> {}", entry.display(), dest.display());
                        done += 1;
                    }
                }
                Err(e) => die(&e),
            }
        }
        println!("Translated {done} document(s) into {}.", language_name(&opts.to));
        return;
    }

    let text = if input == "-" {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf).unwrap_or_else(|e| die(&format!("cannot read stdin: {e}")));
        buf
    } else {
        fs::read_to_string(&input).unwrap_or_else(|e| die(&format!("cannot read {input}: {e}")))
    };
    if !opts.dry_run { check_free_limits(text.chars().count()); }
    match translate_text(&text, &opts) {
        Ok(translated) => {
            if !opts.dry_run && !is_pro() { record_free_use(); }
            match output {
                Some(dest) => {
                    fs::write(&dest, format!("{translated}\n"))
                        .unwrap_or_else(|e| die(&format!("cannot write {dest}: {e}")));
                    println!("Wrote {dest} ({}).", language_name(&opts.to));
                }
                None => println!("{translated}"),
            }
        }
        Err(e) => die(&e),
    }
}

fn collect_docs(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_docs(&path, out);
            } else if path.extension().and_then(|e| e.to_str())
                .map(|e| DOC_EXTS.contains(&e.to_lowercase().as_str())).unwrap_or(false) {
                out.push(path);
            }
        }
    }
}

fn cmd_text(args: &[String]) {
    // herodotus text "words" --to ms  ==  translate stdin
    let mut words: Vec<String> = Vec::new();
    let mut rest: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i].starts_with('-') {
            rest.push(args[i].clone());
            if matches!(args[i].as_str(), "--to" | "--from" | "--glossary" | "--style" | "--model" | "-o" | "--output")
                && i + 1 < args.len() {
                rest.push(args[i + 1].clone());
                i += 1;
            }
        } else {
            words.push(args[i].clone());
        }
        i += 1;
    }
    if words.is_empty() { die("usage: herodotus text \"Hello world\" --to ms"); }
    // Reuse translate via a temp-free path: write words to a pipe is overkill;
    // call the same core directly.
    let mut opts = Options { to: String::new(), glossary: Vec::new(), style: None, model: None, dry_run: false };
    let mut j = 0;
    while j < rest.len() {
        match rest[j].as_str() {
            "--to" => { j += 1; opts.to = rest.get(j).cloned().unwrap_or_default(); }
            "--model" => { j += 1; opts.model = rest.get(j).cloned(); }
            "--dry-run" => opts.dry_run = true,
            "--glossary" => {
                j += 1;
                if !is_pro() { die(&upsell("Glossary control")); }
                let path = rest.get(j).cloned().unwrap_or_default();
                let text = fs::read_to_string(&path).unwrap_or_else(|e| die(&format!("cannot read glossary: {e}")));
                opts.glossary = parse_glossary(&text);
            }
            "--style" => { j += 1; if !is_pro() { die(&upsell("Style control")); } opts.style = rest.get(j).cloned(); }
            _ => {}
        }
        j += 1;
    }
    if opts.to.is_empty() { die("missing --to <lang>, e.g. herodotus text \"Hello\" --to pt"); }
    let text = words.join(" ");
    if !opts.dry_run { check_free_limits(text.chars().count()); }
    match translate_text(&text, &opts) {
        Ok(t) => { if !opts.dry_run && !is_pro() { record_free_use(); } println!("{t}"); }
        Err(e) => die(&e),
    }
}

fn cmd_setup() {
    let dest = model_path(None);
    if dest.exists() {
        println!("Model already present: {}", dest.display());
    } else {
        println!("Fetching model manifest...");
        let manifest = Command::new("curl").args(["-fsSL", MODEL_MANIFEST_URL]).output()
            .unwrap_or_else(|e| die(&format!("curl is needed for setup: {e}")));
        if !manifest.status.success() {
            die("could not fetch the model manifest; check your connection and try again");
        }
        let text = String::from_utf8_lossy(&manifest.stdout).to_string();
        let url = json_string_field(&text, "download_url")
            .unwrap_or_else(|| die("model manifest has no download_url"));
        let expected = json_string_field(&text, "sha256").unwrap_or_default();
        let size = json_number_field(&text, "size_bytes").unwrap_or(0);
        println!("Downloading the Herodotus translation model ({:.2} GB) — one time only...", size as f64 / 1e9);
        let tmp = dest.with_extension("gguf.part");
        let status = Command::new("curl")
            .args(["-fL", "--progress-bar", "-o"]).arg(&tmp).arg(&url)
            .status().unwrap_or_else(|e| die(&format!("curl failed: {e}")));
        if !status.success() { die("model download failed; run herodotus setup again to retry"); }
        if !expected.is_empty() {
            println!("Verifying checksum...");
            let actual = sha256_file(&tmp).unwrap_or_else(|e| die(&format!("cannot read download: {e}")));
            if actual != expected.to_lowercase() {
                let _ = fs::remove_file(&tmp);
                die("checksum mismatch — download discarded. Run herodotus setup again.");
            }
            println!("Checksum verified.");
        }
        fs::rename(&tmp, &dest).unwrap_or_else(|e| die(&format!("cannot install model: {e}")));
        println!("Model installed: {}", dest.display());
    }
    match find_runtime() {
        Some(r) => println!("Local runtime found: {}", r.display()),
        None => {
            println!("One more piece: Herodotus runs the model through a local llama.cpp-compatible");
            println!("runtime (`llama-completion` or `llama-cli`). Install llama.cpp for your system,");
            println!("or place the binary in ~/.herodotus/bin, then run: herodotus status");
        }
    }
    println!("Try: herodotus text \"The histories of Herodotus\" --to ms");
}

fn cmd_unlock(args: &[String]) {
    let code = args.first().cloned().unwrap_or_else(|| die("usage: herodotus unlock YOUR-CODE"));
    match code_month(&code) {
        Some(month) => {
            if month < this_month().as_str() {
                die(&format!("That code was for {month} and has expired. A fresh code is emailed on each renewal; support: amexsimoes@gmail.com"));
            }
            let _ = fs::write(state_dir().join("pro.json"),
                format!("{{\"month\":\"{month}\"}}\n"));
            println!("Herodotus Pro unlocked until the end of {month}. Thank you.");
        }
        None => die("That code was not recognised. Check it against the email you received; support: amexsimoes@gmail.com"),
    }
}

fn cmd_status() {
    println!("Herodotus {VERSION}");
    match pro_month() {
        Some(month) => println!("Plan: Pro (unlocked until end of {month})"),
        None => println!("Plan: Free demo ({}/{} documents used today, up to {} characters each)",
            free_usage_today(), FREE_DOCS_PER_DAY, FREE_MAX_CHARS),
    }
    let model = model_path(None);
    println!("Model: {}", if model.exists() { model.display().to_string() } else { "not downloaded — run herodotus setup".to_string() });
    match find_runtime() {
        Some(r) => println!("Runtime: {}", r.display()),
        None => println!("Runtime: not found (needs llama-completion or llama-cli)"),
    }
    println!("Support: amexsimoes@gmail.com");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match cmd {
        "translate" => cmd_translate(&args[1..]),
        "text" => cmd_text(&args[1..]),
        "setup" => cmd_setup(),
        "unlock" => cmd_unlock(&args[1..]),
        "status" => cmd_status(),
        "languages" => {
            println!("Herodotus translates between 102 languages, including:");
            for (code, name) in LANGUAGES {
                if *code != "zh-TR" { println!("  {code:<8} {name}"); }
            }
            println!("Any other supported language can be named in full, e.g. --to \"Greek\".");
        }
        "--version" | "-V" | "version" => println!("herodotus {VERSION}"),
        "--help" | "-h" | "help" => print_help(),
        other => {
            eprintln!("unknown command: {other}\n");
            print_help();
            exit(2);
        }
    }
    let _ = io::stdout().flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        // Incremental feeding in odd pieces must agree.
        let mut s = Sha256::new();
        for piece in [b"a".as_slice(), b"b".as_slice(), b"c".as_slice()] { s.update(piece); }
        assert_eq!(s.hex(), sha256_hex(b"abc"));
        let long = vec![b'x'; 100_000];
        let mut s = Sha256::new();
        for piece in long.chunks(777) { s.update(piece); }
        assert_eq!(s.hex(), sha256_hex(&long));
    }

    #[test]
    fn malay_and_portuguese_are_mapped() {
        assert_eq!(language_name("ms"), "Malay");
        assert_eq!(language_name("pt"), "Portuguese");
        assert_eq!(language_name("Malay"), "Malay");
        assert_eq!(language_name("Portuguese"), "Portuguese");
        assert_eq!(language_name("Welsh"), "Welsh");
    }

    #[test]
    fn glossary_formats() {
        let g = parse_glossary("# comment\nHerodotus = Herodotos\nking\traja\nsea => laut\nbad line\n");
        assert_eq!(g.len(), 3);
        assert_eq!(g[1], ("king".to_string(), "raja".to_string()));
    }

    #[test]
    fn prompt_carries_glossary_and_target() {
        let g = vec![("king".to_string(), "raja".to_string())];
        let p = build_prompt("The king sailed.", "Malay", &g, None);
        assert!(p.contains("king translates to raja"));
        assert!(p.contains("into Malay"));
        assert!(p.contains("The king sailed."));
    }

    #[test]
    fn chunking_preserves_paragraphs_and_code() {
        let doc = "Para one.\n\n```rust\nlet x = 1;\n```\n\nPara two.";
        let chunks = chunk_document(doc);
        assert!(chunks.iter().any(|c| c.starts_with('\u{0}') && c.contains("let x = 1;")));
        assert!(chunks.iter().any(|c| c == "Para one."));
        assert!(chunks.iter().any(|c| c == "Para two."));
    }

    #[test]
    fn long_paragraph_is_split() {
        let doc = "Sentence one is here. ".repeat(200);
        let chunks = chunk_document(&doc);
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|c| c.chars().count() <= CHUNK_CHARS + 30));
    }

    #[test]
    fn code_hashes_are_well_formed() {
        assert_eq!(CODE_HASHES.len(), 25);
        for (month, hash) in CODE_HASHES {
            assert_eq!(month.len(), 7);
            assert_eq!(hash.len(), 64);
            assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
        }
    }
}
