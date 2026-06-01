# Procedural Sandbox Dungeon Game

Top-down 2D Rust + Bevy game compiled to WASM. Procedurally generated Zelda-style dungeons with a reaction-based sandbox system. Target: 100+ hours of replayability through systemic depth, not authored content volume.

## Status

- **Design phase:** complete. ~600-line design doc with architecture, vocabularies, formal mission grammar, puzzle taxonomy, gap-analysis framework, and one full white-box trace.
- **Code phase:** starting. Minimal Bevy + WASM proof-of-concept exists demonstrating the toolchain (player movement, pushable ice, Fire + Ice reaction). The POC was specified but never compile-verified — that's the first task.

## Key files

- `dungeon-game-design.md` — source of truth for all architectural decisions. Read before making any design-level change.
- `dungeon-test/` — the POC project. See `dungeon-test/README.md` for build and run instructions.

## Design doc structure (quick map)

- §1–3: Vision, principles, three-layer architecture (reactions / mission grammar / spatial realization)
- §4: Affordance vocabulary + Material flags (adopted)
- §5: Ability catalog with persistence classes + chargeable objects
- §6: Reaction rules table + combat model
- §7: Mission grammar — formal generative grammar; §7.10 is the worked Sunken Temple trace
- §8: Puzzle taxonomy (40+ types tagged 🟢/🟡/🔴 by procgen compatibility)
- §9: Ability × Affordance coverage matrix
- §10–12: Items, themes, sigil system
- §13: Open Questions (✅-marked items resolved with pointers; others still open)
- §14: Decisions Log (audit trail of every locked decision)

## Locked architectural decisions

Don't relitigate these without strong reason. They're load-bearing.

- **"Handcrafted rules, procedural everything else"** — three layers: reaction system (handcrafted), mission grammar (handcrafted patterns + procedural composition), spatial realization (procedural).
- **Affordance-based puzzles, never solution-based.** Puzzles define required state changes; any ability that produces them is a valid solve.
- **Mostly-procedural strategy:** build on 🟢 Generatable puzzles, garnish with 🟡 Hybrid set-pieces, mostly avoid 🔴 Authored.
- **Ability tiers:** 8 Tier 1 elemental (Fire/Water/Ice/Wind/Nature/Stone/Light/Electricity) + 3 Tier 2 mystical (Void/Space/Attuned), with cost/limit on Tier 2.
- **Persistence is four-state:** Transient / Sustained / Persistent + Chargeable (Sustained transferred into receptacles with decay).
- **Puzzle-combat hybrid:** combat = real-time reaction puzzle. Enemy = moving lock; weakness = key. Universal baseline attack prevents softlocks. Reaction-mediated damage, no flat damage stats.
- **Material adopted as binary flags** (Conductive, Flammable, Heavy, Fragile, Buoyant, Reflective). Property adoption order locked: Material → Orientation → Shape → Color.
- **Pacing as a generator concern:** 5 intensity levels (Idle/Low/Medium/High/Peak). No adjacent Highs. Peaks at climaxes. ~30–40% downtime.
- **No runtime LLM** in dungeon generation. PCG (constraint solvers, wave function collapse, grammars) for structure; LLM only as a design-time content authoring tool.

## Working conventions

Patterns established during design; follow these when extending.

- **Resolve one open question at a time.** Don't fan out into parallel decisions.
- **Update the doc as you go.** When a decision is made, add it to §14 Decisions Log AND update the relevant section. When an open question is resolved, mark it ✅ with a pointer to where it's addressed.
- **Gap analysis on every new mechanic.** Define demand (locks/affordances it creates) vs. supply (keys/abilities that satisfy them). Mismatches go to §13 as new open questions.
- **White-box traces validate.** When a system feels designed enough, trace it end-to-end with a concrete dungeon (see §7.10 as the model). Surfaces issues a top-down design won't.
- **Honest assessments.** Flag where systems are thin or where simpler approaches were rejected. Don't over-recommend complexity.

## Current open work

See §13 of the design doc for the canonical list. Highlights:

- **Verify the test project builds and runs** (toolchain check). Instructions in `dungeon-test/README.md`.
- Generator constraints surfaced by the Sunken Temple trace: chargeable-key gate distance limit, multi-room state signaling, boss-affinity solvability verification.
- Next property in line: **Orientation** (Material is done).
- Loadout structure (how many abilities per run, found vs. chosen, meta-progression).
- Idle/Low room content catalog (vistas, lore, sanctuaries, shortcuts).

## Code conventions (Rust / Bevy)

The POC pins **Bevy 0.12** as a pragmatic baseline that's known-stable; the design session sandbox couldn't compile-verify newer versions. Upgrading is the user's first decision once the POC runs. Migration notes (0.12 → 0.14+) in `dungeon-test/README.md`: `Input<KeyCode>` → `ButtonInput<KeyCode>`, `KeyCode::W` → `KeyCode::KeyW`, `Color::rgb` → `Color::srgb`.

ECS conventions in the POC: components for entity tags (`Player`, `Ice`, `Fire`); resources for game state (`Reactions`); systems chained explicitly when ordering matters.

When implementing design-doc systems in code, prefer one-to-one mappings between doc concepts and code structures: an Affordance maps to a component/trait, a Material flag maps to a struct field or bitflag, a Reaction Rule maps to a system function. The doc's vocabulary should be readable in the codebase.

## Suggested next moves

1. Run `./build.sh` in `dungeon-test/` and verify the POC compiles and runs in a browser.
2. Pick a single design-doc system and implement it as the next vertical slice. Good candidates: a proper tile grid with Sokoban-style ice push; a Water entity spawned by Fire + Ice with persistence/decay (currently TODO in `src/main.rs`); a pressure plate that detects the Heavy material flag.
3. Continue resolving §13 open questions as they come up during implementation. Update the doc with each decision.
4. Run additional white-box traces with adversarial loadouts (e.g., no Tier 1 elementals, only Wind + Stone) to harden generator rules.
