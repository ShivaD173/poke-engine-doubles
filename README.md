# Poke Engine Doubles

This is a fork of github.com/pmariglia/poke-engine for playing doubles.

This project is early states and probably has many broken things on main


## Champions Regulation M-D

Build and test the Champions simulator directly from this repository.

```sh
cargo test --locked --no-default-features --features mega
```

The Mega build includes the [Champions M-D move data](https://github.com/smogon/pokemon-showdown/tree/71f3f3178ae50583272f9686a29c6c3a877f3e6f/data/mods/champions)
and supports Tatsugirinite for Curly, Droopy and Stretchy Tatsugiri.
Special Order raises Special Attack by one stage on Mega Evolution and
each subsequent switch-in. The engine also handles Commander targeting,
Order Up and Mirror Herb copying multi-stat boosts.

Some items have IDs but lack effects, including Eject Button, Quick Claw
and Red Card. Costar copies stat stages but omits critical-hit volatiles.

## Champions spread-move corrections

The review and regression checks for `[Gen 9 Champions] VGC 2026 Reg M-C`
(`champions`) are documented in [the spread-move audit](docs/champions-spread-audit.md).
Build with `--no-default-features --features mega` for Champions. The audit also
lists remaining mechanics differences and how to install this engine in the client.

See [remaining Champions issues](docs/remaining-issues.md) for the unfixed
mechanics, search approximations, and client integration work.

See [MCTS performance](docs/performance.md) for the sampler optimizations,
optional tree diagnostics, and reproducible benchmarks.

The current single-threaded search uses corrected action credit, 20 initial
visits per action at the root and four at deeper nodes, and a six-turn cap.
See [search policy](docs/search-policy.md).
