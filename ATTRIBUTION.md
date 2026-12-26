# Attribution and licence

Herodotus (the Rust CLI, branding and packaging) is by Americo Simoes
(OLYSSIPO), under the Source-Available Licence 1.0 in `LICENSE`.

The translation model Herodotus downloads and runs locally is
**Hy-MT3-1.8B** by Tencent, in its GGUF (Q4_K_M) build, used unmodified
under the Apache License 2.0. Full licence text: `LICENSE-MODEL.md`.
The upstream licence file states: "Tencent Hy-MT3 is licensed under
Apache-2.0. Tencent Hy-MT3 does not impose any additional restrictions
beyond those specified in the license."

- Upstream model: https://huggingface.co/tencent/Hy-MT3-1.8B
- GGUF weights Herodotus fetches: https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF
  (`Hy-MT3-1.8B-Q4_K_M.gguf`, 1,348,432,160 bytes,
  SHA-256 `bae6e591103654ff43ef0de7d1492f6e6df1f955505f6bb2cc52e86fc399a942`)
- Upstream source: https://github.com/Tencent-Hunyuan/Hy-MT3
- Licence: Apache License 2.0

Language support, verified from the upstream model card (accessed
2026-12-26): Hy-MT3 supports 102 languages, expanding from 38 in Hy-MT2.
Portuguese (`pt`) and Malay (`ms`) are both listed among the 33 languages
supported since Hy-MT2 and carried into Hy-MT3. The model family also
includes 7B and 30B-A3B sizes; Herodotus ships the 1.8B size so a whole
book can be translated on an ordinary laptop CPU.

The local runtime Herodotus drives (`llama-completion` / `llama-cli` from
llama.cpp) is a separate program the user installs; it is not bundled or
redistributed here. llama.cpp is MIT-licensed by its authors:
https://github.com/ggml-org/llama.cpp

Anyone may use the model weights commercially under Apache 2.0, keeping
the licence and attribution notices.
