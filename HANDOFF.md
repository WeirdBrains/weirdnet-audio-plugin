# Handoff

Running log for [weirdnet-audio-plugin](https://github.com/WeirdBrains/weirdnet-audio-plugin), newest first. Shared rules: the collective `AGENTS.md` and this repo's [AGENTS.md](AGENTS.md).

## 2026-12-02: seeded 0.1.0

What changed: the first version of the crate. `Plugin` (with a `version` that is part of the cache key), `ParamSpec` and `ParamValues` (float with range and unit, bool, choice; resolved against the spec so a plugin only sees complete, valid values), `Registry`, `apply_chain` (steps in order, bypass, the error names the failing step), `chain_cache_key` and `waveform_hash` (BLAKE3, length-prefixed fields, pinned by a golden test), and the built-ins `weirdnet.gain`, `weirdnet.levels` and `weirdnet.frequencies`. It works on [weirdnet-media](https://github.com/WeirdBrains/weirdnet-media)'s `waveform::Waveform` and uses [weirdnet-dsp](https://github.com/WeirdBrains/weirdnet-dsp) for the filters. The example `apply_chain` runs a chain over a WAV. CI on Linux, macOS and Windows, with the vendored `weirdnet-release` (helpers 0.5.1).

Checks run: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` (36 unit tests, a WAV-in, chain, WAV-out integration test that reads the result back with `weirdnet-media`, and a doc example), `cargo doc --no-deps` with `-D warnings`.

Not tested: no listening tests; no plugin beyond the three built-ins exercises the trait from outside the crate except in the tests.

What's left and next: release 0.1.0 with `scripts/weirdnet-release/run --first` once CI is green.
