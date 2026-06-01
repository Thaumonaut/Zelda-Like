# Sandbox Procedural Dungeon Game — Design Doc

*Living document. Add to it, edit it, throw stuff out as we go.*

---

## 1. Vision

A top-down 2D sandbox puzzle game built around procedurally generated Zelda-style dungeons. Each run draws from a different set of abilities, and every puzzle has multiple valid solutions depending on what you have. Target: 100+ hours of replayable, never-stale content.

The feeling we're chasing: the "wait, I bet this works…" moment from Breath of the Wild, but inside a roguelite structure.

---

## 2. Core Design Principles

These are the rules everything else has to obey.

1. **Handcrafted rules, procedural everything else.** The deterministic reaction system and the mission grammar are authored. The dungeons, rooms, lock-key graphs, and spatial layouts they produce are generated. Authoring effort goes into the *systems*, not the content.
2. **Affordance-based puzzles, never solution-based.** A puzzle defines a *required state change* (weight on plate, gap crossed, fire lit). It does not care how. Any ability that can produce the change is a valid solve.
3. **Determinism over randomness in reactions.** Fire + Ice always produces Water. Electricity + Water always conducts. Players can *learn* and *reason about* the system, which is what enables emergent solutions.
4. **Combinatorial depth over content volume.** A small ability vocabulary that interacts richly beats a large one that doesn't. Variety comes from the math of combinations, not from authored assets.
5. **Theme constraint per dungeon.** Each dungeon picks a flavor (frozen, overgrown, flooded, ruined) that shapes which abilities feel essential vs. clever. Prevents "random soup."
6. **Solvability is guaranteed by the generator.** The mission grammar produces graphs that are provably solvable given the player's abilities. PCG owns this; no AI guessing.
7. **Sigils, not riddles.** Boss-door key is assembled from scattered sigils. Extras unlock optional rewards rather than being decoys.

---

## 3. Architecture Overview

The game is built in three layers, stacked from foundation to surface.

### Layer 1 — Reaction System (handcrafted, deterministic)

A small, formal rules table defining how elements transform when they meet. Authored once, used everywhere. Fully deterministic — given the same inputs, always the same output.

### Layer 2 — Mission Grammar (handcrafted patterns, procedural composition)

A set of graph patterns (linear chain, hub-and-spoke, branching, gated, inverse, timing-pressure, etc.) that the generator combines and recurses on to produce a dungeon's *dependency graph*. Nodes are rooms or regions; edges are *locks* (affordance requirements). Each generated graph is provably solvable for the player's current ability loadout.

### Layer 3 — Spatial Realization (procedural)

The dependency graph gets instantiated as physical space — rooms, corridors, room contents populated with reactive elements. This is where Wave Function Collapse, constraint solvers, and biome themes do their work.

**Authoring effort distribution:** Layer 1 is a single rules table (small, finite). Layer 2 is ~10–15 graph patterns plus a combination algorithm (small but expressive). Layer 3 is biome assets and a generator (volume comes from procedural combination, not authored content). The point: a small team can build all three.

---

## 4. Affordance Vocabulary

The list of *state changes* a puzzle can require. This is the language puzzles speak. Every room is built from these.

### Movement & Spatial
- **Cross gap** — get the player from A to B across empty space
- **Reach high** — access an elevated area
- **Drop safely** — descend without damage
- **Move heavy object** — relocate something the player can't lift
- **Push at distance** — affect an object without touching it
- **Pull toward self** — bring an object or self to a point
- **Block path** — prevent enemy or hazard movement

### Apply State (to a surface or object)
- **Apply weight** — depress a plate, tip a scale
- **Apply heat** — light, melt, ignite, burn
- **Apply cold** — freeze, slow, solidify
- **Apply wet** — soak, fill, conduct
- **Apply electricity** — power circuit, stun, conduct
- **Apply light** — illuminate dark area, burn shadow, trigger solar
- **Apply darkness** — block light, hide from sight

### Destroy / Modify
- **Break fragile** — shatter cracked walls, pots
- **Cut** — sever rope, vine
- **Extinguish** — kill flame or light
- **Reveal hidden** — find concealed passage or object

### Vision & Timing
- **Block line of sight** — hide from enemy or sensor
- **Simultaneous activation** — multiple triggers at once
- **Sustained activation** — hold a state for a duration

*This list is the working set. Expect to add, merge, or split as we go.*

### Object Properties (the adjective layer)

Affordances are *verbs* ("apply light"). Properties are *adjectives* that modify them ("apply **red** light at **45°**"). Properties multiply the affordance space combinatorially — powerful for variety, but each one also widens the gap-analysis surface (a colored-light lock needs a key that produces *colored* light).

- **Color** — enables mixing (red + blue light → purple), filters, color-coded lock/key, beam tinting. Plugs into the reaction system (color combination is just another deterministic rule).
- **Orientation / Direction** — facing, rotation, mirror angle, flow direction. Enables beam-routing, directional currents, rotation puzzles, "aim the thing" puzzles.
- **Shape / Size** — fitting (Tetris/tangram), silhouette matching, "shrink to fit / grow to block." Space ability already touches size.
- **Material** — conductive/insulating, flammable/inert, heavy/light, fragile/solid, magnetic/not. Partly defined already via reactions (metal conducts, wood burns). **Adopted first — see Material Properties below.**

Design caution: introduce properties one at a time and only where they create genuinely new puzzle space. Stacking all four on every object is combinatorial soup, not depth.

**Adoption order (locked):** Material → Orientation → Shape → Color.

### Material Properties (Adopted)

Material is a bundle of **binary flags** carried by objects. Objects are *combinations* of flags, not enumerated types — composability is the point, because two objects with overlapping flags become substitutable, which produces emergent puzzle solutions.

| Flag | Effect | Examples |
|---|---|---|
| Conductive | Electricity propagates through it | Metal, water, crystal |
| Flammable | Catches and sustains fire | Wood, oil, cloth, vines, dry grass |
| Heavy | Counts as significant weight; resists wind push | Stone, metal, frozen mass |
| Fragile | Breaks under impact, heat shock, or overload | Glass, crystal, cracked walls, weakened wood |
| Buoyant | Floats on water | Wood, cork, light bodies |
| Reflective | Redirects light/lasers | Mirrors, polished metal, ice surface, still water |

*Magnetic flag parked* for future, gated on whether a Magnetism ability is added.

**Canonical objects (composite flags):**

| Object | Flags |
|---|---|
| Wooden crate | Flammable + Buoyant |
| Metal crate | Conductive + Heavy + Reflective |
| Stone block | Heavy |
| Crystal | Fragile + Reflective + Chargeable |
| Ice block | Heavy + Fragile + (melts in heat) |
| Cracked wall | Fragile |
| Oil slick | Flammable (spreads) |
| Mirror panel | Reflective + Fragile |
| Vines | Flammable + (climbable) |

**Reaction rules clarified.** Reactions now reference flags rather than named materials: "Fire + Flammable → persistent burning"; "Electricity + Conductive → propagates"; "Impact + Fragile → breaks." This makes the generator's reasoning rigorous and lets new objects slot in by flag combination alone.

**Gap-check (all clear).** Every flag has ≥2 ability paths. Conductive ↔ Electricity/Water; Flammable ↔ Fire/Electricity; Heavy ↔ Ice/Nature/Stone/Space; Fragile ↔ Fire/Stone/Electricity/Void/Space; Buoyant ↔ Water/Ice; Reflective ↔ Light/Ice/Stone.

**Puzzle space opened.** Multi-flag constraints ("need a heavy *and* conductive block"), substitutability (any Heavy object solves a weight puzzle, but Conductive is required for the next step), destructive shortcuts (burn a Flammable bridge — saves time, removes the route), and the bridge into Orientation via Reflective objects routing beams.

---

## 5. Ability Catalog

Abilities are split into two tiers:

- **Tier 1 — Elemental.** Change the *world*. They heat, freeze, push, grow. These are the foundation of every dungeon and the base vocabulary every player has access to from early game.
- **Tier 2 — Mystical.** Change the *rules* of the world. They negate effects, bend space, sense hidden things. Rarer, more powerful, unlocked through meta-progression, and constrained by costs/limits (charges per dungeon, cooldowns, specific targets) so they don't trivialize Tier 1 puzzles.

Each ability lists affordances it can produce. Interactions with other abilities are noted under **Combos**.

---

### Tier 1 — Elemental

### 🔥 Fire
- Apply heat, apply light, extinguish (paradoxically — backdraft), break fragile (charred wood)
- **Combos:** melts ice → produces water; ignites oil/gas; burns nature growth

### 💧 Water
- Apply wet, douse heat, fill containers
- **Combos:** freezes in cold → ice platform; conducts electricity; feeds nature growth

### ❄️ Ice
- Apply cold, cross gap (frozen platform on water), block path, apply weight (frozen mass)
- **Combos:** melts under heat → water; slippery surface affects movement puzzles

### 💨 Wind
- Push at distance, cross gap (glide), extinguish, redirect (projectiles, gas, light objects)
- **Combos:** spreads fire; clears smoke/fog; carries seeds for nature

### 🌿 Nature
- Cross gap (vine/whip swing, grown platform), reach high (vine climb), pull toward self (whip), apply weight (grown mass), block path (thicket)
- **Combos:** grows when watered; burns when heated; whip can carry charged objects

### 🪨 Stone / Earth
- Block path, apply weight, reach high (raised pillar), break fragile (thrown stone)
- **Combos:** conducts heat slowly; immune to fire; can be shattered by ice→heat cycle

### ✨ Light
- Apply light, reveal hidden, block path (light barrier vs. shadow creatures)
- **Combos:** triggers solar plates; refracts through ice/water; consumed by darkness

### ⚡ Electricity
- Apply electricity, stun, break fragile (overload)
- **Combos:** travels through water and metal (range extension); ignites flammable; charges runes/sigils

---

### Tier 2 — Mystical

*All Tier 2 abilities are gated by some form of cost: limited charges per dungeon, cooldowns, or single-target restrictions. Specific limits TBD.*

### 🕳️ Void
- Apply darkness, dispel active effects (permanent extinguish, end electrification, undo nature growth), consume/erase objects, block path (void barrier)
- **Combos:** nullifies other abilities within its zone; consumes light entirely; can be sealed by Attuned resonance

### 🌀 Space
- Cross gap (short teleport), reach high (teleport up), push at distance + pull toward self (position swap with object), apply weight (compress to denser form), break fragile (shrink to fit, expand to shatter)
- **Combos:** teleporting through fire/electricity carries the effect briefly; can swap objects mid-combo; sealed by Void

### 👁️ Attuned
- Reveal hidden, apply light (briefly, via resonance glow), sympathetic activation (one trigger fires all matching), temporarily *boost* another ability's range or power
- **Combos:** amplifies any Tier 1 ability for one use; lets you sense sigil locations; pierces Void zones

### 🧭 Other Mystical (Parking Lot)

To develop later if the design needs them:
- **Time** — slow, freeze, or rewind individual objects (great for sustained-activation puzzles)
- **Gravity** — reverse fall direction, levitate objects (push/pull at distance, reach high)
- **Sound** — vibrate fragile things, trigger sound-activated switches, mask player from sensors
- **Mind** — briefly control a creature, read trap timing, see clues

### Persistence Classes

Every ability output is tagged by how long its relevant state lasts. This determines which puzzle families the ability can solve.

- **Transient** — fires once, gone instantly. Powers deadline and relay puzzles. Excellent as a weapon.
- **Sustained** — lasts only while actively channeled; ends when the player stops or walks away. The player is tethered to it.
- **Persistent** — stays independently after creation; the player can leave and it remains. Holds states.

| Ability | Class | Notes |
|---|---|---|
| Fire | Transient | Force is transient; *results* (lit torch, melted ice, burned bridge) are persistent |
| Water | Persistent | Pools and wetness linger, slowly dry |
| Ice | Persistent | Until melted |
| Wind | Transient | Gust, then gone |
| Nature | Persistent | Grown structures stay; whip-swing is Transient |
| Stone | Persistent | Physical barriers/pillars |
| Light | Sustained | Beam holds while channeled; a placed source persists |
| Electricity | Sustained | Flows while powered; persists if wired to a persistent source |
| Void | Sustained / Persistent | Zone is sustained; dispel *result* is permanent |
| Space | Transient / Persistent | Action is instant; object's new position persists |
| Attuned | Sustained | Boost/reveal lasts while active |

**Puzzle mapping:** Persistent abilities own logic-gate, weight, and platform puzzles (they hold a switch while you leave). Transient and Sustained abilities own timing, relay, and window puzzles — and serve as the best weapons.

**Chargeable objects (Sustained → time-limited Persistent).** Certain world objects are *chargeable* — they accept a Sustained ability's output and hold it independently for a fixed duration before decaying back to inert. This is effectively a fourth state, time-limited persistence, achieved through object/ability interaction rather than a new ability class.

| Receptacle | Charged by | Holds | Use |
|---|---|---|---|
| Light crystal | Light | ~30s | Carry illumination into dark areas; activate solar plates |
| Electric conduit | Electricity | ~20s | Power distant switches; conduct through wired networks |
| Glow-moss | Light | ~60s, slow fade | Long-burn illumination, gentler timer |
| Battery / cell | Electricity | varies | Persistent power source if recharged in a loop |

*Generalization parked:* heat could charge a warm stone that cools; cold could chill an object that warms back. Faster decay than light/electricity, different puzzle uses.

**Decay as a puzzle primitive.** A time-bounded effect's behavior at its boundaries is a usable game event, in four forms:
- **Deadline** — act before the effect ends (freeze lava, cross before it melts).
- **Relay** — the effect ending triggers a new event (open a door for 5s, dash through, its closing opens the next door).
- **Rhythm** — pulsing effects timed against player movement.
- **Charge-and-carry** — charge a receptacle, transport it under a decay clock, use it before it dies.

**Escape hatch.** Transient → persistent conversion is possible via combos (wind + pushable block holds a plate) or a "Lingering" item that extends the next effect's duration. So transience shapes *how* a loadout solves a room without ever hard-blocking it.

---

## 6. Reaction Rules Table

The deterministic chemistry. Authored once. Every reaction listed here is something the generator can rely on and the player can learn. *Working draft — extracted from the Combos entries above and to be expanded.*

| Input A | Input B | Result | Notes |
|---|---|---|---|
| Fire | Ice | Water | Ice melts |
| Fire | Water | Steam (brief) | Vision-blocking cloud, fills small spaces |
| Fire | Nature | Burning growth | Spreads to adjacent nature |
| Fire | Oil | Spreading fire | Chain reaction along oil trail |
| Ice | Water | Ice | Water freezes solid (platform) |
| Wind | Fire | Spreading fire | Wind extends fire's reach |
| Wind | Smoke / Steam | Cleared | Dispels vision blockers |
| Wind | Flame source | Extinguished (temp) | Only Void permanently extinguishes |
| Electricity | Water | Conducting water | Charge propagates through all connected water |
| Electricity | Metal | Conducting metal | Charge propagates through metal |
| Electricity | Nature | Burning growth | Chars and ignites |
| Nature | Water | Accelerated growth | Bigger / faster platforms |
| Nature | Fire | Burned away | Nature destroyed |
| Light | Crystal / Prism | Refracted beam | Redirects through item placement |
| Light | Darkness | Mutual cancel | Local equilibrium |
| Void | (any active effect) | Dispelled permanently | Tier 2 rule-breaker |
| Space | (any object) | Position changed | Teleport / swap, doesn't alter the object |
| Attuned | (any ability) | Boosted / revealed | Amplifies range or makes targets visible |
| Light | Chargeable receptacle | Charged (decays ~30s) | Light crystals, glow-moss; carry illumination |
| Electricity | Chargeable receptacle | Charged (decays ~20s) | Electric conduits, batteries; powers distant switches |

**Design rules for additions:** every reaction must be (a) deterministic, (b) describable in one sentence, (c) symmetric where natural (Fire + Ice = Ice + Fire), and (d) compose with at least one other reaction (chain potential).

### Combat as Reactive Puzzle

The game is a **puzzle-combat hybrid**, but combat is *not* a separate HP/DPS system — it's real-time puzzle-solving against a moving, hostile target, expressed entirely through the reaction system. One system doing double duty, not two competing ones. An enemy is a *moving lock whose key is its weakness*.

**Enemy affinities.** Every enemy carries: a **weakness** (affordance that wrecks it), an **immunity** (affordance it shrugs off), and a **hazard** (reaction it inflicts on the player). Examples:

| Enemy | Weakness | Immunity | Hazard |
|---|---|---|---|
| Ember enemy | Ice / Water | Fire | Ignites nearby flammables |
| Frost golem | Fire | Ice | Freezes nearby water |
| Charged eel | Physical | Electricity | Electrifies water it occupies |
| Stone sentinel | Heat↔cold cycling | Physical | Heavy; crushes on fall |
| Shade | Light | Physical / Dark | Spreads darkness |

Identifying and exploiting the weakness *is* the combat solve — it reuses the affordance-key structure directly.

**Baseline attack (anti-softlock).** Every loadout has a weak, universal attack that can defeat any enemy slowly. Abilities and reactions provide *advantage* (faster, safer, sometimes instant), never *gating*. Combat locks are therefore always solvable regardless of loadout — same principle as multi-solve affordance locks.

**Player vulnerability (stakes).** The reaction system threatens the player too. Conducting water + electric attack hurts *you*; a fire you lit can spread to you; ice you made is slippery underfoot. The sandbox is dangerous in both directions — this is what prevents risk-free cheese and gives combat tension.

**Reaction-mediated damage (resolves the damage-profile question).** Abilities carry no flat damage stats. Damage emerges from reaction-vs-affinity: Fire vs. a frost/flammable enemy is devastating; Fire vs. an ember enemy does nothing. Plus the baseline attack for universal cleanup.

**Synergy with transient affordances.** Transient outputs (wind gust, fire burst) make poor logic-gate keys but excellent weapons — they don't need to persist to land a hit. This gives transient abilities a clear combat role.

---

## 7. Mission Grammar

A formal generative grammar (per Dormans). Nonterminals expand via weighted production rules into a *dependency graph*; terminals are concrete rooms, locks, and actors. The generator starts at `DUNGEON`, recurses until everything is terminal, then Layer 3 realizes the graph spatially. *Working draft.*

### 7.1 Vocabulary

**Node types** — what a room/space can be:

| Node | Role |
|---|---|
| Entrance | Start point |
| Challenge | Puzzle room; exit is affordance-locked |
| Combat | Contains enemies; exit gated by defeating/evading them |
| Key Room | Yields a key (sigil, literal key, switch-state, world-state) |
| Reward | Optional; yields item, lore, bonus sigil, or Tier-2 charge |
| Hub | Junction with multiple exits |
| Logic | Cluster of switches feeding a gate |
| Boss Gate | Sigil-locked door |
| Boss Arena | Final encounter |
| Safe / Rest | Refill point, no threat |
| Secret | Hidden, reward-bearing |

**Lock types** — what blocks an edge:

| Lock | Opened by |
|---|---|
| Affordance lock | Producing affordance A (via ability, enemy, or item) |
| Combat lock | Defeating or evading enemies |
| Logic gate | Satisfying a boolean condition over switches |
| Sigil lock | Collecting N sigils |
| Literal-key lock | Possessing a physical key item |
| State lock | A world state achieved upstream (water drained, power on) |
| Sequence lock | Performing actions in a required order |
| Timing lock | Acting within a time/room limit |

**Key types** — what satisfies locks:

| Key | Source | Notes |
|---|---|---|
| Ability | Player loadout | Produces affordances; available from the start |
| Enemy-derived | Manipulating an enemy | *Dynamic* — see 7.2 |
| Sigil | Key rooms | Collectible |
| Literal key | Key rooms / enemies | Carried; logistics flavor |
| Switch-state | Logic puzzles | Persistent or transient |
| World-state | Solving upstream rooms | Persistent |

### 7.2 Enemies as Affordance Sources (core idea)

Enemies are not a separate combat layer — they are **mobile, hostile affordance dispensers.** This multiplies the affordance economy without adding new abilities, and partially patches ability-coverage gaps (a loadout missing Fire can still get "apply heat" from an ember enemy).

| Enemy archetype | Affordance it can provide | How |
|---|---|---|
| Ember wisp | Apply heat / light | Bait attack, freeze-and-carry, lure to flammables |
| Frost golem | Apply cold / weight | Freeze it (becomes a heavy block), redirect its breath |
| Charged eel | Apply electricity | Route through water it swims in |
| Boulder beast | Apply weight / block | Defeat → leaves a corpse/stone usable as weight |
| Gust sprite | Push at distance | Provoke its wind attack toward a target |
| Shade | Apply darkness | Lives in/creates shadow; manipulable by Light/Void |

Design implication: enemies need *manipulable states*, not just HP. An enemy is a reactive object that also fights back. Each enemy carries both an **affordance it can dispense** (this section) and **combat affinities** — weakness, immunity, hazard (see Combat as Reactive Puzzle in §6). The two often relate: an ember enemy *dispenses* heat and is *immune* to fire.

### 7.3 Logic Gates

A **switch is an affordance detector** — a weight plate detects weight, a brazier detects heat, a sensor detects light. A logic puzzle is therefore "produce affordance X at switch 1 AND affordance Y at switch 2, under condition G."

Gate types: **AND** (all switches active), **OR** (any), **XOR** (exactly one), **NOT/inverter** (open when switch is *off*), **SEQUENCE** (activate in order), **LATCH** (stays once triggered), **TIMED** (all active within a window).

These produce the deepest puzzles because they demand *holding multiple states at once* — which is precisely where persistent affordances (ice block, grown platform, dropped enemy) shine and transient ones (wind gust) fail. See gap analysis 7.6.

### 7.4 Production Rules

Weighted choices at each nonterminal drive variety. `·` = sequence, `{n..m}` = repetition, `lock(K, X)` = X reachable only after satisfying key K.

```
DUNGEON    → ENTRANCE · BODY · BOSSGATE · BOSS

BODY       → SEGMENT
           | SEGMENT · BODY                  (recursion → length)

SEGMENT    → CHALLENGE
           | COMBAT
           | LOCKCHAIN
           | HUB
           | LOGIC
           | OPTIONAL
           | LOOP

CHALLENGE  → room[ exit: affordance(A) ]      A ∈ affordance vocab
COMBAT     → room[ enemies: E ][ exit: combat | affordance(A) ]
LOCKCHAIN  → KEYROOM · lock(K, SEGMENT)
KEYROOM    → room[ yields: K ]                K ∈ {sigil, literal-key, switch, world-state}
HUB        → hubroom · BRANCH{2..4} · lock(siglock_N, SEGMENT)
BRANCH     → SEGMENT · KEYROOM
LOGIC      → SWITCH{2..3} · gate(G, SEGMENT)  G ∈ {AND,OR,XOR,NOT,SEQUENCE,LATCH,TIMED}
SWITCH     → room[ detector: affordance(A) ]
OPTIONAL   → lock(A, REWARD)                  skippable
REWARD     → room[ yields: item | lore | bonus-sigil | charge ]
LOOP       → SEGMENT · shortcut-back(prior-node)
BOSSGATE   → lock(siglock_N, door)
```

### 7.5 Composition Patterns

Reusable shapes the grammar favors (the "style" of a dungeon):

- **Linear Chain** — each room gates the next. Connective tissue.
- **Hub-and-Spoke** — central hub, N branches, each yields a key; progress gated on M of N.
- **Gated Branch** — optional subgraph behind a specific affordance; skippable reward wing.
- **Inverse (Key First)** — find a key before its lock is revealed.
- **Loop** — path returns to an earlier node with changed state.
- **Timing Pressure** — lock that closes after N rooms / opens after T seconds.
- **Nested Lock** — recursive sub-dungeons. Use sparingly.
- **Logic Cluster** — switches + gate; the deep-puzzle pattern.
- **Red Herring Sigil** — extra sigil for optional content, not the boss.

Example recipe:
> `Linear Chain(3) → Hub-and-Spoke(4 branches, need 3) → Logic Cluster(XOR) → Gated Branch(optional, requires Ice) → BossGate`

**Variety target:** 10–15 patterns × combination + nesting rules → thousands of structurally distinct dungeons before spatial realization or theming.

### 7.6 Worked Example

Expanding the grammar once:

1. `DUNGEON → ENTRANCE · BODY · BOSSGATE · BOSS`
2. `BODY → SEGMENT · BODY`
3. First `SEGMENT → HUB`: hubroom with 3 branches, each `BRANCH → CHALLENGE · KEYROOM`
   - Branch 1: challenge[cross-gap] → keyroom[sigil]
   - Branch 2: challenge[apply-weight] → keyroom[sigil]
   - Branch 3: combat[frost golem; exit affordance(apply-cold)] → keyroom[sigil]
   - Hub exit: `lock(siglock_3, …)`
4. Next `SEGMENT → LOGIC`: two switches (detect weight, detect heat) feeding an `AND` gate → opens path
5. `BODY → SEGMENT`: `OPTIONAL → lock(affordance(reveal-hidden), REWARD[bonus-sigil])`
6. `BOSSGATE → lock(siglock_3, door)` · `BOSS`

Result: a hub dungeon where branch 3 lets you solve an ice puzzle *without the Ice ability* by exploiting the frost golem — exactly the dynamic-key payoff.

### 7.7 Gap Analysis Framework

The grammar is a **gap-finding machine.** It defines *demand* (every lock type it can emit); the ability/reaction/enemy systems define *supply* (keys). Mismatches are gaps.

For each lock type, ask: can a typical loadout satisfy it, and can the generator guarantee a key is reachable?

**Gaps surfaced so far:**

- **Coverage-thin affordances.** *Pull toward self* (only Nature, Space) and *apply darkness* (only Void) have ≤2 keys. The generator must only emit these locks when it can guarantee a key — otherwise re-roll or insert an enemy/item source.
- **Persistent vs. transient affordances (NEW).** Logic gates and simultaneous puzzles need affordances that *persist*. Ice/Nature/Stone are persistent; Wind/Fire are transient. We have no model classifying this. **Action: tag every ability output as persistent or transient.**
- **Combat capability (NEW).** Combat locks assume the player can deal damage. We never decided whether abilities fight. **Action: define damage capability per ability, or a baseline attack, or have combat locks verify loadout.**
- **Literal-key logistics (NEW).** If carrying a key disables abilities, a key-carry segment can't also contain affordance puzzles requiring those abilities. **Action: decide carry rules.**
- **Sigil supply guarantee.** A `siglock_N` gate requires ≥N sigils placed upstream. The generator must track and guarantee this during expansion.

This is the workflow going forward: each new lock type or grammar rule gets run through this demand-vs-supply check, and the gaps become action items.

### 7.8 Global State & Cross-Room Systems

The grammar so far produces a graph of rooms joined by locks — effectively a tree. **Global state** adds *shared mutable variables* that rooms can read and write, turning the dungeon from a sequence of puzzles into a single system that is itself a puzzle.

- A **state variable** is a named value with a domain: `water_level ∈ {0,1,2,3}`, `power ∈ {on,off}`, `gravity ∈ {down,up,left,right}`, `world ∈ {light,dark}`, `central_rotation ∈ {N,E,S,W}`.
- A room can **read** state (its layout/solvability depends on it) and/or **write** state (solving it changes the variable).
- A **state link** is a non-lock edge: "Room 3 writes `water_level`; Rooms 5, 7, 9 read it."

This is the single largest complexity multiplier we have. Examples:
- Master water valve raises/lowers flood level across a whole wing (drowned routes vs. walkable routes).
- A day/night toggle that swaps which platforms are solid and which enemies are active.
- A rotating central mechanism that simultaneously re-orients four spoke rooms.
- A power grid where routing electricity to one room de-powers another.

**Solvability cost:** global state explodes the search space (the generator must reason over state combinations, not just reachability). Guardrails: cap the number of simultaneous state variables per dungeon (1–2), keep domains small, and verify solvability across all reachable states during generation. Treat global state as a *premium* feature used in a fraction of dungeons, not every one.

### 7.9 Pacing & Intensity

Not every room is a puzzle. Dungeon joy is *struggle mixed with breath* — peaks and valleys deliberately arranged. Every room carries an **intensity tag**, and the generator runs a pacing pass to enforce variety.

Intensity levels:
- **Idle** — no demands; traversal, vistas, lore, aesthetic. No problem to solve.
- **Low** — minor obstacle or single-step interaction (find lever, kill a weak enemy, grab item).
- **Medium** — a real single-room puzzle or single-enemy combat.
- **High** — complex/multi-step puzzle, hub gate, logic cluster, or tougher combat.
- **Peak** — boss, mini-boss, or multi-room climax.

Pacing rules (enforced by the generator):
- No two High rooms back-to-back without an Idle or Low between them.
- Peaks reserved for structural climaxes (boss gate, end of a major hub).
- Idle/Low rooms compose ~30–40% of total room count.
- The room immediately before a Peak should be Idle or Low — a held breath.

Idle/Low content (the downtime):
- Vistas — visual moments, sense of scale
- Lore rooms — environmental storytelling, optional readables
- Discovery rooms — find a secret, no challenge to claim it
- Sanctuaries — refill, save, breath
- Shortcuts — a previously-locked door opens, signals progress

These aren't filler. They are what makes the High rooms feel earned.

### 7.10 White-box Trace: Sunken Temple

A worked end-to-end example showing the engine producing a complete dungeon. Demonstrates: mission grammar + global state + chargeable objects + persistence classes + material flags + combat affinities + pacing + multi-room solving.

**Inputs:**
- Theme: Sunken Temple
- Loadout: Fire, Ice, Light (Tier 1) + baseline attack
- Sigils required: 3
- Target length: 9 rooms

**Generated dungeon:**

| # | Room | Intensity | Mechanic |
|---|---|---|---|
| 1 | Temple façade | Idle | Establish theme |
| 2 | Flooded corridor | Low | One shade enemy (weakness: Light) |
| 3 | Master Valve | Medium | Light a submerged brazier via charged crystal; yields **Sigil 1**; sets `water_level: high → low` |
| 4 | Hidden alcove | Idle | Lore + heal |
| 5 | The Drained Path | High | Multi-visit. First (water high): swim for **Sigil 2**, but a submerged crystal blocks the next door. Return after Room 3: water drains, crystal accessible, but a flame the water hid now blocks the path. Use Ice to extinguish, Light to charge the crystal, carry under decay clock |
| 6 | Logic cluster | Medium | Two pressure plates → AND gate. Persistent solve: Ice block + frozen frost-golem corpse. Yields **Sigil 3** |
| 7 | Rest sanctuary | Idle | Refill point, breath |
| 8 | Boss Gate | Low | Insert 3 sigils + charged crystal from Room 5 as final key |
| 9 | Boss arena: Frozen Leviathan | Peak | Weakness: Fire; immune: Ice; hazard: freezes floor under the player |

**Systems verified end-to-end:**
- Mission grammar: linear → multi-visit loop → logic → peak
- Global state (`water_level`) actually drives a puzzle across rooms
- Chargeable receptacle bridges rooms (Room 5 → Room 8)
- All four time classes used: Persistent (ice on plate), Sustained (light beam), Transient (fire burst), Chargeable (carried crystal)
- Material flags applied (Crystal: Reflective + Chargeable + Fragile; frost corpse: Heavy)
- Affinity combat (Shade ← Light; Leviathan ← Fire)
- Pacing: 4 of 9 rooms are Idle/Low (44%); no Highs adjacent; Idle just before Peak
- Solvable within the given loadout; no softlock

**Issues surfaced by the trace (new open questions):**
- Chargeable-key gates can soft-lock if the player charged the receptacle too early. **Generator constraint needed:** chargeable-key gates may only appear within N rooms of where the receptacle is charged.
- Multi-room global-state puzzles need clear signaling that a return visit is intended. A player who misses the state change wanders.
- The boss arena's affinity must be checked against the loadout at generation time. Here, Fire was required to defeat Leviathan. **Generator rule needed:** boss affinity must be satisfiable by either the loadout or an item the generator seeds upstream.

---

## 8. Puzzle Taxonomy

A survey of puzzle types organized by the underlying **mental operation** rather than surface appearance. There aren't infinitely many puzzle *types* — there are roughly a dozen operations that combine, so this closes the space. Each entry notes its **PCG fit**: 🟢 Generatable (provably solvable, lean on these), 🟡 Hybrid (systemic mechanic but good instances are hard to generate — use as authored set-pieces), 🔴 Authored (cannot be generated well — rare handcrafted boss-puzzles or skip).

For a *mostly-procedural* game: **build on 🟢, garnish with 🟡, mostly avoid 🔴.**

### A. Navigation & Spatial
- 🟢 Maze / pathfinding — find a route through complex space
- 🟢 Hidden path / reveal — uncover concealed routes
- 🟢 Line-of-sight / stealth — avoid vision cones, break LoS
- 🟢 Sliding — move until hitting a wall (ice-slide, Tomb of the Mask)
- 🟡 Non-euclidean / portals — space that connects unintuitively
- 🔴 Perspective / viewpoint (Monument Valley, Fez) — geometry changes with camera

### B. Logic & State
- 🟢 Switches & levers — binary state toggles
- 🟢 Logic gates — AND/OR/XOR/NOT/SEQUENCE/LATCH (see 7.3)
- 🟢 Toggle puzzles — flip one, flip neighbors (Lights Out)
- 🟢 Sequence / order — do things in the right order
- 🟢 Constraint satisfaction — Sudoku/nonogram-style grids
- 🟢 Parity — odd/even or coloring constraints

### C. Physics & Dynamics
- 🟢 Weight / balance — pressure plates, scales
- 🟢 Fluid level / flow — raise, lower, redirect liquid
- 🟢 Gravity manipulation — flip or rotate gravity
- 🟢 Timing / moving platforms — act in rhythm with motion
- 🟢 Friction / sliding surfaces — momentum across ice
- 🟡 Momentum / ballistics — aim and fire with arcs
- 🟡 Chain reaction / Rube Goldberg — set up a cascade

### D. Transformation (our reaction system)
- 🟢 Element combination — fire + ice → water (Section 6)
- 🟢 Color mixing — red + blue → purple
- 🟢 State change — solid/liquid/gas, charged/inert

### E. Pattern & Matching
- 🟢 Color matching — align colors to colors
- 🟢 Shape fitting — Tetris, tangram, silhouette
- 🟢 Symbol / glyph matching — pair marks
- 🟢 Memory / Simon — repeat a shown sequence
- 🟢 Sorting / categorization — group by attribute
- 🟡 Pattern completion — infer "what comes next"

### F. Object Manipulation
- 🟢 Block pushing — Sokoban (the most-studied generatable puzzle)
- 🟢 Rotation / orientation — turn pieces, set facing
- 🟢 Stacking — build up to reach or weigh
- 🟢 Connection — pipes, wires, circuits (Pipe Dream)
- 🟢 Mirror / beam routing — redirect light or lasers

### G. Perception & Information
- 🟢 Hidden object — find the thing in the scene
- 🟢 Symmetry detection — complete or spot a mirror
- 🔴 Codes / ciphers — substitution, decode
- 🔴 Riddles — wordplay (we deprioritized these)
- 🔴 Environmental clue-reading — interpret authored hints

### H. Resource & Economy
- 🟢 Limited moves — solve within N actions
- 🟢 Limited resources — ration ability uses/charges
- 🟢 Trade-offs / sacrifice — give up X to gain Y

### I. Temporal
- 🟢 Time limit — beat the clock
- 🟡 Time rewind — undo/replay (Braid, Prince of Persia)
- 🟡 Record-and-replay clones — play alongside past selves (The Talos Principle)
- 🟡 Simultaneity — be in two places via echoes

### J. Multi-Agent & Cooperative
- 🟢 Enemy manipulation — enemies as affordance sources (7.2)
- 🟡 Multiple characters — swap/control a party (Lost Vikings, Trine)
- 🟡 Escort / protect — keep an ally safe through a space

### K. Cross-Room / Systemic (see 7.8)
- 🟢 Global-state switches — one change reshapes many rooms
- 🟢 Flood / water-level systems — shared liquid level
- 🟢 Power routing — distribute a limited resource across rooms
- 🟢 Beam-across-rooms — route light/energy between spaces

### L. Meta & Knowledge (mostly incompatible with PCG)
- 🔴 Knowledge-as-key — progress by understanding (Outer Wilds)
- 🔴 Language decode — learn an invented script (Tunic, Heaven's Vault)
- 🔴 Fourth-wall / system exploits — use the game's own rules unexpectedly

**Takeaway:** the 🟢 set alone — roughly 30 puzzle types — combined with our affordance verbs, property adjectives, reaction rules, enemy keys, logic gates, and global state, is more than enough for 100 hours. The 🟡 and 🔴 sets are spice: a handful of authored set-piece rooms the generator can drop in as fixed "landmarks" among the procedural content.

---

## 9. Ability × Affordance Matrix

A quick read on coverage. ✓ = primary, • = via combo with another ability/item.

| Affordance | Fire | Water | Ice | Wind | Nature | Stone | Light | Electric | ‖ | Void | Space | Attuned |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Cross gap | | • | ✓ | ✓ | ✓ | • | | | ‖ | | ✓ | |
| Reach high | | | | | ✓ | ✓ | | | ‖ | | ✓ | |
| Apply weight | | | ✓ | | ✓ | ✓ | | | ‖ | | ✓ | |
| Push at distance | | • | | ✓ | ✓ | | | | ‖ | | ✓ | |
| Pull toward self | | | | | ✓ | | | | ‖ | | ✓ | |
| Apply heat | ✓ | | | | | | • | • | ‖ | | | • |
| Apply cold | | • | ✓ | • | | | | | ‖ | | | • |
| Apply wet | | ✓ | • | | | | | | ‖ | | | • |
| Apply electricity | | • | | | | • | | ✓ | ‖ | | | • |
| Apply light | ✓ | | | | | | ✓ | • | ‖ | | | ✓ |
| Apply darkness | | | | | | | | | ‖ | ✓ | | |
| Block path | | | ✓ | | ✓ | ✓ | • | | ‖ | ✓ | | |
| Break fragile | ✓ | | | | | ✓ | | ✓ | ‖ | ✓ | ✓ | |
| Reveal hidden | • | • | | • | | | ✓ | • | ‖ | | | ✓ |
| Dispel effect | | • | | • | | | | | ‖ | ✓ | | |
| Sympathetic activate | | | | | | | | • | ‖ | | | ✓ |

The ‖ column separates Tier 1 (left) from Tier 2 (right). Note how Tier 2 columns are sparser — that's the point. They cover *new* affordances (darkness, dispel, sympathetic activation) and act as flexible wildcards for Tier 1 gaps (Space fills almost every spatial gap, Void breaks rules nothing else can, Attuned amplifies and informs).

---

## 10. Item Modifiers (Concept)

Items extend or transform an ability's affordance set. This is how the "whip can also bring things to you" idea generalizes.

Examples to flesh out later:
- **Hookshot tip** on Nature whip → adds *pull toward self* and *cross gap (pull-to-point)*
- **Conductive gloves** → Water ability can safely apply electricity without self-harm
- **Prism lens** → Light ability gains *split / refract*, unlocks beam puzzles
- **Heavy boots** → player counts as *apply weight* directly
- **Ember core** → Fire ability gains *sustained burn* (works on stone over time)

Open: do items stack with abilities you have, or are they alternatives? Probably stack — items are how a 50-hour player gets new verbs out of old abilities.

---

## 11. Theme Constraints (Concept)

Each dungeon picks a theme that biases its room module pool and ability rewards.

Starter themes to develop:
- **Frozen Tower** — ice everywhere, heat/fire is rare and precious, light puzzles via reflection
- **Overgrown Ruins** — nature dominant, fire is destructive shortcut, water grows obstacles
- **Sunken Temple** — water filled, electricity is dangerous, ice creates routes
- **Ember Forge** — fire/heat baseline, water/ice are precious, stone puzzles central
- **Shadow Catacombs** — darkness as antagonist, light is essential, sight-line puzzles

---

## 12. Sigil / Boss-Key System (Concept)

- Each dungeon has N sigils scattered across rooms (need ~3–4 to unlock boss)
- Extra sigils (M total > N) unlock optional rewards: bonus items, lore, alt boss path
- Sigils could themselves require affordance solves to obtain (locked behind side-room puzzles)
- Boss door arrangement could be a small final puzzle using the sigils you found

---

## 13. Open Questions

Things we haven't decided. Don't lose track.

- How many abilities does the player start a run with? 1, 2, 3?
- Are abilities found *inside* the dungeon, or chosen before entering?
- Combat layer — present, optional, or absent?
- Death loop — full restart, checkpoint, persistent meta-progression?
- How is difficulty tuned? Per-room tags? Per-dungeon scaling? Adaptive?
- Resource economy — do abilities consume mana/energy, or are they always available?
- How are room modules connected — corridors? doors? open arenas?
- What does the meta-progression unlock — new abilities, new themes, new room modules, all of the above?
- How do we prevent the "I always pick the same loadout" problem?
- ✅ ~~**Persistent vs. transient: which ability outputs hold a state and which are momentary?**~~ **Resolved:** three classes (Transient / Sustained / Persistent), all 11 abilities tagged; decay adopted as a puzzle primitive (deadline/relay/rhythm); combo/item escape hatch. See Persistence Classes in §5.
- ✅ ~~Do abilities deal damage? Is there a baseline attack? How are combat locks satisfied across loadouts?~~ **Resolved:** puzzle-combat hybrid; reaction-mediated damage + universal baseline attack + enemy affinities. See Combat as Reactive Puzzle in §6.
- **Carrying rules: does holding a literal key disable abilities? Can enemies hold keys?**
- How does the generator guarantee enough sigils upstream of a sigil gate?
- Can enemies be "saved"/reused, or are they consumed when manipulated (e.g., a frozen golem melts)?
- 🔄 ~~Which object properties (color, shape, orientation, material) do we actually adopt, and in what order?~~ **Order locked:** Material → Orientation → Shape → Color. **Material adopted** (see §4). Orientation next.
- How many simultaneous global-state variables can a dungeon support before solvability checking becomes intractable?
- Which 🟡/🔴 puzzle types (if any) get authored as fixed "landmark" set-pieces, and how does the generator place them?
- Do colored/oriented affordances need their own keys, or do existing abilities gain a "tint/aim" modifier via items?
- **Chargeable-key gates: enforce max-distance from charging source (in rooms) to prevent decay-timer softlocks.**
- **Multi-room global-state puzzles: how does the generator signal a return visit is required?**
- **Boss-affinity solvability: generator must verify the boss's weakness is satisfiable by the loadout, or seed an upstream item providing it.**
- **Idle/Low room content: what's the actual catalog of vistas, lore beats, sanctuaries, shortcuts the generator draws from?**

---

## 14. Decisions Log

Date entries as we lock things in.

- **(today)** Affordance-based puzzle design adopted as core principle
- **(today)** Handcrafted modules + procedural arrangement chosen over runtime LLM generation
- **(today)** Sigil system replaces riddle/letter idea
- **(today)** Starter ability set: Fire, Water, Ice, Wind, Nature, Stone, Light, Electricity
- **(today)** Two-tier ability system: Tier 1 (Elemental) changes the world, Tier 2 (Mystical) changes the rules
- **(today)** Tier 2 starter set: Void, Space, Attuned. All Tier 2 abilities require cost/limit constraints
- **(today)** Added affordances: Apply darkness, Dispel effect, Sympathetic activation
- **(today)** Architecture pivot: "handcrafted atoms, procedural molecules" replaced with **"handcrafted rules, procedural everything else."** Three layers: deterministic reaction system, mission grammar, spatial realization
- **(today)** Reactions must be deterministic — players need to be able to learn and reason about the system
- **(today)** Mission grammar approach adopted for dungeon structure (per Dormans). Target 10–15 graph patterns
- **(today)** Formalized mission grammar: node types, lock types, key types, production rules
- **(today)** Enemies reframed as mobile affordance sources / dynamic keys — combat is part of the reaction economy, not a separate layer
- **(today)** Logic gates added; a switch is defined as an affordance detector
- **(today)** Literal keys kept alongside affordance-keys for logistics/risk flavor
- **(today)** Grammar adopted as the gap-analysis tool: demand (locks) vs. supply (keys)
- **(today)** Puzzle taxonomy added, organized by mental operation; types tagged Generatable / Hybrid / Authored
- **(today)** Mostly-procedural strategy locked: build on Generatable puzzles, garnish with Hybrid set-pieces, mostly avoid Authored
- **(today)** Global state / cross-room systems adopted as a premium grammar primitive (1–2 state vars per dungeon, small domains, full-state solvability check)
- **(today)** Object-property "adjective layer" (color, shape, orientation, material) added on top of affordance "verbs"; introduce one at a time
- **(today)** **Combat: puzzle-combat hybrid chosen.** Combat is the reaction system in real time, not a separate system. Enemy = moving lock; weakness = key
- **(today)** Combat model = enemy affinities (weakness/immunity/hazard) + universal baseline attack (anti-softlock) + player vulnerability to reactions + reaction-mediated damage (no flat damage stats)
- **(today)** **Persistence resolved as three classes: Transient / Sustained / Persistent.** All 11 abilities tagged. Decay (deadline/relay/rhythm) adopted as a puzzle primitive. Transient→persistent escape hatch via combos/items
- **(today)** Chargeable objects added: receptacles that accept a Sustained ability's output and hold it for a fixed decay window — effectively a fourth, time-limited persistent state via object interaction. Canonical for Light + Electricity; heat/cold generalization parked. New puzzle pattern: charge-and-carry / race-against-decay
- **(today)** Property adoption order locked: Material → Orientation → Shape → Color
- **(today)** **Material adopted** as binary flags (Conductive, Flammable, Heavy, Fragile, Buoyant, Reflective). Objects are flag combinations, not enumerated types. Reaction rules now reference flags instead of named materials
- **(today)** **Pacing system adopted.** Five intensity levels (Idle / Low / Medium / High / Peak); generator enforces no-adjacent-Highs, Peaks at climaxes, ~30–40% downtime, Idle-before-Peak. Downtime content is first-class, not filler
- **(today)** First white-box trace completed (Sunken Temple). Engine produces a coherent dungeon end-to-end; three new generator constraints surfaced and logged as open questions
