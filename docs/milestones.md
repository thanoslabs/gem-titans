---
title: Implementation Milestones
tags: [design, roadmap]
date: 2026-12-23
---

# First playable iteration

Use Rust and Bevy (proposed stack), with a deterministic pure-Rust simulation separated from input, rendering, animation and sound. Follow repository instructions, pin toolchain versions before running tools, and use reviewed PRs; do not select unverified dependency versions in design docs.

The goal is a small but complete replayable run, not a large content library. Validate movement and the board before building the entire economy.

## Prototype targets (provisional)

One Titan (Colossus), six gem types, configurable 8x8 board, 120-gem starting collection, 9-second drag, five turns per trial, six basic formations, five relic slots, three consumable slots. Twelve relics, three infusions, three tile types, eight consumables, four to six stage modifiers, two Guardians, one art environment. Two Ascensions with branching map sections (~5–6 layers each, two or three possible routes); tune duration around 15–25 minutes. Map nodes include non-trial nodes, so node count is not equivalent to scored trial count.

## Architecture and invariants

Simulation owns board, persistent gem IDs, draw/discard, movement state, score, event queue, modifiers, inventory, economy and map/run state. Bevy sends commands and consumes events/snapshots. Seed RNG deterministically; store input paths and quantized elapsed time so replay is independent of render frames. Keep content definitions typed/data-driven with tests and explicit effect phases. Stable ordering for simultaneous actions. Bound cascade waves and total effect activations; if a limit is reached award committed score, terminate effects and recover board safely without extra rewards. Detect repeated states where feasible; do not rely on cycle detection alone. No hang, lost or duplicated gem IDs outside explicit transactions, impossible opening board, or invalid stage transition.

## Stacked development sequence

Phase 2 reprioritized after M4: M5 game feel and wave playback, M6 sequential stage rules, M7 relics/effect foundation, M8 collection crafting; browser packaging follows in the same stack. Tiles and remaining effect layers stay in the backlog for the next slice. M9 adds the constellation map, M10 Flux/rewards, M11 shops and crafting, M12 tiles/movement, M13 consumables/infusions, and M14 specialized Guardians/full run. The original sequence below is retained as design reference.

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| M0 | Project scaffold, tool pins, dependency policy, CI, build targets | Native app launches; fmt, lint, tests and web build validated in CI; docs are linked; no game content required. |
| M1 | Board and original placeholder gem sprites | Configurable board; six distinct shapes/colors; unique gem IDs and stable selection; pixel-scaled HUD layout foundation. |
| M2 | Timed continuous drag | Each crossed orthogonal cell swaps with held gem; no skipped cells at high pointer speed; timer begins on displacement; release/timeout commits once; no mid-drag resolve; unlimited planning; bounds and input focus handled. |
| M3 | Formation and cascade resolution | Test lines, intersections, simultaneous formations, gravity and refill; no duplicate gem score by default; deterministic wave events. |
| M4 | Finite collection, score and standalone trial | Recycle cleared IDs, stable playable opening and bounded repair; hidden draw order; target/turn win/loss; deterministic seed replay and conservation tests. |
| M5 | Effect engine | Explicit gem/tile/global phases and stable order; bounded recursion; test modifier composition and effect budgets. |
| M6 | Relics | Buy/equip/reorder in test harness, top-to-bottom activation feedback, capacity and scrollable inventory; initial effects tested. |
| M7 | Collection crafting | Inspect inventory without draw order; remove, convert, acquire and duplicate; validate proposed size/diversity/concentration and board feasibility; invalid transactions do not spend resources. |
| M8 | Tiles and movement modifiers | Amplifier, Time Well, Locked; tile persists separately from gem; timed buffs/debuffs work; once-per-turn Time Well and path budget prevent infinite movement; telegraph restrictions. |
| M9 | Consumables and gem infusions | Hotbar and cancelable targeting; invalid use preserves item; Volatile/Gilded/Prismatic interactions tested; no uncontrolled recursive scoring. |
| M10 | Flux and shop encounters | Earn and spend Flux, buy/sell/reroll with clear prices and valid inventory transitions; no automatic shop assumption. |
| M11 | Branching map | Seeded forward DAG, reachable outgoing choices only, varied route rewards and encounter types, every valid route reaches Guardian, no repeated node rewards; readable map UI and previews. |
| M12 | Full run and encounter modifiers | Standard/Modified/Elite/Sanctum/Guardian nodes work; two Ascensions, clear win/loss, persisted build across stages, temporary rules expire; title/start/restart and summary. |
| M13 | Pixel-art vertical slice | Original gem/relic/item sprites and small avatar, HUD and constellation map consistent with visual style; no next queue. |
| M14 | Game feel | Responsive movement and entertaining cascade feedback, layered audio and scoring breakdown; animation speed/reduced effects options. |
| M15 | Playtest and web demo | Headless simulation, regression tests for seeds, constraints and pathological effects; performance/input/accessibility checks; assess fun and route variety; publish web demo where hosting permits. |

## Initial content (illustrative, tune in simulation)

Relics: Broken Clock (+time), Titan's Echo (retrigger), Heart of Inferno (red-match destruction), Midas Touch (yellow matches generate Flux), Trailblazer (unique path cells), Purity (eliminated types), Spectrum (diversity), Eternal Flame (cascade depth), Stillness (time-for-score tradeoff), Architect's Eye (tile strengths), Refiner (removal payoff), Shattered Crown (large formations).

Infusions: Volatile, Gilded, Prismatic. Tiles: Amplifier, Time Well (once per turn), Locked. Items: Void Rune (remove), Chromatic Dust (convert), Mirror Shard (duplicate), Molten Essence (infuse), Enchanted Chisel (tile upgrade), Hourglass (time), Shatter Bomb (board clear), Chaos Orb (reshuffle). Guardians: Time Eater (time restriction), Petrifier (locked cells). Stage modifiers: reduced/bonus time, locked cells, fewer turns, enhanced tiles and bonus Flux. Numbers are placeholders until tested.

## Checkpoints

- After M4: test 6x6/7x7/8x8 and movement windows; judge input feel, deliberate combos, readability and fairness. Validate no repair loops and bounded scoring.
- After M9: demonstrate multiple distinct builds (time/path, tiles, pool specialization, destruction) without individually managing 120 gems. Verify upgrades genuinely change decisions.
- After M12: run from start to Guardian victory/failure; compare alternative paths, trade-offs, shops and modifiers. No route hardlocks.
- After M15: observe voluntary restarts and build experimentation, not playtime alone. Tune based on playtesting rather than promising hundreds of hours.

## Deferred backlog

Additional Titans and optional active powers; enhanced formations, portals/conveyors, variable board shapes; richer individual gem stats/editions/inscriptions; Forge/Shrine/events; deeper maps; progression unlocks, difficulty levels, endless, run history, daily seeds, Steam integration. Keep board/movement crafting primary. No multiplayer or unrelated game systems in first slice.

See [[game-design]] and [[visual-style]].
