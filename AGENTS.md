# weirdnet-audio-plugin agents

The collective `AGENTS.md` in `WeirdBrains/agent-rules` is mandatory and wins on conflict.
- Plugins are pure: a plugin turns a `Waveform` and typed parameter values into a new `Waveform`, with no I/O, no clock and no global state, so the same input always gives the same output and the chain's cache key means what it says.
- Anything that changes a plugin's output for the same parameters changes its `version`, which is part of the cache key.
- No app-specific types or names. Apps register their own plugins.
- Every plugin ships with a test against a closed-form or designed result.
- Build outside the source checkout, with `CARGO_TARGET_DIR` on a scratch disk; clean targets afterwards.
