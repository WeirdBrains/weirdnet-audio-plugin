# Handoff

Running log for [weirdnet-audio-plugin](https://github.com/WeirdBrains/weirdnet-audio-plugin), newest first. Shared rules: the collective `AGENTS.md` and this repo's [AGENTS.md](AGENTS.md).

## 2026-12-02: released 0.3.0

Released 0.3.0 (release commit 42b2608, tag v0.3.0): the pitch plugin. On [crates.io](https://crates.io/crates/weirdnet-audio-plugin/0.3.0) and [docs.rs](https://docs.rs/weirdnet-audio-plugin/0.3.0). CI was green on the commit before it (Linux, macOS, Windows).

## 2026-12-02: the pitch plugin

What changed: `weirdnet.pitch` (semitones, cents, preserve_length, quality). Length-preserving mode uses `weirdnet-dsp`'s `pitch_shift` (needs the `stretch` feature); the other mode resamples with Catmull-Rom interpolation and works without it.

Checks run: fmt, clippy `-D warnings`, tests with default and no default features (resampling changes length and pitch by the ratio at five shifts, stereo channels stay apart, length-preserving shifts keep length and move pitch at four shifts, a short sound survives, limits and empty input, the error without the feature, registry list).

Not tested: quality by ear (large downward shifts of a kick will smear, as the P0 spike measured), long sounds.


## 2026-12-02: released 0.2.0

Released 0.2.0 (release commit 431160f, tag v0.2.0): the duration plugin and the `stretch` feature. On [crates.io](https://crates.io/crates/weirdnet-audio-plugin/0.2.0) and [docs.rs](https://docs.rs/weirdnet-audio-plugin/0.2.0). CI was green on the commit before it (Linux, macOS, Windows).

## 2026-12-02: the duration plugin

What changed: `weirdnet.duration` (mode stretch or trim; ratio, target_ms, fade_ms, quality) and the `stretch` cargo feature (default on). It needs `weirdnet-dsp` 0.2.1 (0.2.0 returned silence for sounds under 60 ms; found while testing this plugin and fixed there).

Checks run: fmt, clippy `-D warnings`, tests with default and with no default features (stretch scales the length and keeps the pitch at four ratios, target_ms beats ratio and stereo is kept, short sounds survive a stretch, trim fades and never lengthens, empty input and bad values, the error without the feature, the registry list).

Not tested: quality by ear, sounds longer than a few seconds, many threads running stretches at once.

## 2026-12-02: released 0.1.0

What changed: the first release with `scripts/weirdnet-release/run cut --first`. Release commit [`31b907b`](https://github.com/WeirdBrains/weirdnet-audio-plugin/commit/31b907baafdb4d208401d762b1f2dbe754b286f4), tag [`v0.1.0`](https://github.com/WeirdBrains/weirdnet-audio-plugin/releases/tag/v0.1.0), on [crates.io](https://crates.io/crates/weirdnet-audio-plugin/0.1.0) and [docs.rs](https://docs.rs/weirdnet-audio-plugin/0.1.0).

Checks run: CI on the commit before the release (green on Linux, macOS and Windows), the release tool's checks (fmt, clippy `-D warnings`, tests, docs), `cargo publish` verification.

Not tested: as in the seed entry.

What's left and next: nothing for this release.

## 2026-12-02: seeded 0.1.0

What changed: the first version of the crate. `Plugin` (with a `version` that is part of the cache key), `ParamSpec` and `ParamValues` (float with range and unit, bool, choice; resolved against the spec so a plugin only sees complete, valid values), `Registry`, `apply_chain` (steps in order, bypass, the error names the failing step), `chain_cache_key` and `waveform_hash` (BLAKE3, length-prefixed fields, pinned by a golden test), and the built-ins `weirdnet.gain`, `weirdnet.levels` and `weirdnet.frequencies`. It works on [weirdnet-media](https://github.com/WeirdBrains/weirdnet-media)'s `waveform::Waveform` and uses [weirdnet-dsp](https://github.com/WeirdBrains/weirdnet-dsp) for the filters. The example `apply_chain` runs a chain over a WAV. CI on Linux, macOS and Windows, with the vendored `weirdnet-release` (helpers 0.5.1).

Checks run: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` (36 unit tests, a WAV-in, chain, WAV-out integration test that reads the result back with `weirdnet-media`, and a doc example), `cargo doc --no-deps` with `-D warnings`.

Not tested: no listening tests; no plugin beyond the three built-ins exercises the trait from outside the crate except in the tests.

What's left and next: release 0.1.0 with `scripts/weirdnet-release/run --first` once CI is green.
