# Changelog

## [Unreleased]

## [0.3.0] - 2026-12-02

### Added

- `weirdnet.pitch`: moves the pitch by `semitones` (-24 to +24) and `cents` (-100 to +100). With `preserve_length` (the default) the length stays and Signalsmith Stretch moves the pitch (the crate feature `stretch`); with it off the sound is resampled with cubic interpolation, so the length changes by `1 / ratio`. An identity at its defaults.

## [0.2.0] - 2026-12-02

### Added

- `weirdnet.duration`: changes the length of a sound and nothing else. `stretch` makes it `ratio` times as long (or `target_ms` long) with the pitch kept, using Signalsmith Stretch through `weirdnet-dsp` 0.2.1; `trim` cuts to the length with a fade-out and never lengthens. An identity at its defaults.
- The cargo feature `stretch` (on by default) for the stretch mode. Without it the plugin still trims and stretch mode is an error.

### Changed

- Needs `weirdnet-dsp` 0.2.1.

## [0.1.0] - 2026-12-02

### Added

- `Plugin`, `ParamSpec` and `ParamValues`: typed, validated parameters (float with range and unit, bool, choice) resolved against a spec with defaults filled in.
- `Registry` and `apply_chain`: plugins by id, run in order with bypass, and an error that names the failing step.
- `chain_cache_key` and `waveform_hash`: a BLAKE3 cache key over the source, plugin ids and versions and resolved parameters.
- Built-ins `weirdnet.gain`, `weirdnet.levels` and `weirdnet.frequencies`, each an identity at its defaults.
- The `apply_chain` example, which runs a chain over a WAV file.
