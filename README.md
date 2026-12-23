# SigmaOS-timer

> Timer/cron-like scheduler for SigmaOS

Schedules and runs commands at intervals or times — the SigmaOS
equivalent of a lightweight cron/at hybrid for user-level jobs.

## Details

- **Kind:** binary (`sigmaos-timer`)
- **Language:** Rust
- **Maturity:** Implemented — `cargo test`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-timer <add|list|remove|run> [name|schedule] [command]
sigmaos-timer path     # show state directory
```

State persists under `$XDG_STATE_HOME/sigmaos/`.

> Note: `SigmaOS-timer2` is the parallel v2 rewrite of this component —
> check `COMPONENT.toml`/`STATUS.md` in both repos to see which is
> canonical before extending either.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-cron](https://github.com/AaryanSinghChauhan09/SigmaOS-cron) —
  system cron daemon
- [SigmaOS-timer2](https://github.com/AaryanSinghChauhan09/SigmaOS-timer2)
