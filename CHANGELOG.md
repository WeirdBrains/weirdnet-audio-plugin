# Changelog

## [Unreleased]

## [0.1.0] - 2026-12-02

### Added

- `Plugin`, `ParamSpec` and `ParamValues`: typed, validated parameters (float with range and unit, bool, choice) resolved against a spec with defaults filled in.
- `Registry` and `apply_chain`: plugins by id, run in order with bypass, and an error that names the failing step.
- `chain_cache_key` and `waveform_hash`: a BLAKE3 cache key over the source, plugin ids and versions and resolved parameters.
- Built-ins `weirdnet.gain`, `weirdnet.levels` and `weirdnet.frequencies`, each an identity at its defaults.
- The `apply_chain` example, which runs a chain over a WAV file.
