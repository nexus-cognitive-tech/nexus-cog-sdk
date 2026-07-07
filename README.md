# nexus-cog-sdk

Single-import facade for the entire [Nexus Cog](https://github.com/nexus-cognitive-tech) cognitive stack.

```rust,ignore
use nexus_cog_sdk::prelude::*;

let palace = PersistentPalace::new_default(backend);
let room = palace.add_room("Patterns", RoomType::Pattern)?;
```

## Engines included

- [nexus-cog-core](https://github.com/nexus-cognitive-tech/nexus-cog-core) — types, storage, config
- [nexus-cog-palace](https://github.com/nexus-cognitive-tech/nexus-cog-palace) — memory palace
- [nexus-cog-brain](https://github.com/nexus-cognitive-tech/nexus-cog-brain) — verification, risk, search
- [nexus-cog-cognitive](https://github.com/nexus-cognitive-tech/nexus-cog-cognitive) — cognitive scaffolds
- [nexus-cog-patterns](https://github.com/nexus-cognitive-tech/nexus-cog-patterns) — pattern library
- [nexus-cog-provenance](https://github.com/nexus-cognitive-tech/nexus-cog-provenance) — provenance
- [nexus-cog-causal](https://github.com/nexus-cognitive-tech/nexus-cog-causal) — causal reasoning
- [nexus-cog-intel](https://github.com/nexus-cognitive-tech/nexus-cog-intel) — adaptive learning
- [nexus-cog-intent](https://github.com/nexus-cognitive-tech/nexus-cog-intent) — intent preservation
- [nexus-cog-antifragile](https://github.com/nexus-cognitive-tech/nexus-cog-antifragile) — antifragile verification

## License

Apache-2.0.
