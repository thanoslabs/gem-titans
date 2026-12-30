---
title: Gem Titans Game Design
tags: [design, preproduction]
date: 2026-12-23
---

# Gem Titans

**A roguelike gem buster.** Match. Shatter. Ascend.

## Design intent

Single-player cosmic arcade puzzle roguelike for Steam (desktop and eventually Steam Deck), with a web demo. Make a familiar gem-matching foundation into a system players can deliberately manipulate. The joy is planning a build, executing a movement path, and watching it generate spectacular, intelligible combos and cascades.

Design pillars, in priority order:
- Spatial board and movement manipulation: timed dragging, traversal constraints, special tiles and movement economy.
- Finite gem-pool crafting: control composition, consistency and cycling.
- Relic synergies: global rule changes and interactions across movement, tiles, gems and score.
- Branching stage progression: choose paths with different challenges, modifiers and rewards.
- Supporting systems: consumables, simpler persistent gem infusions and formation upgrades. Avoid requiring individual inspection of dozens of gems every turn.

## Decisions and tuning

Confirmed direction: timed continuous dragging (supersedes one-swap turns), hidden incoming draw order, finite recycled collection, fresh gem arrangement per trial, pool validity constraints, movement buffs and debuffs, sequential branching map, cosmic retro pixel art, small avatar, relic inventory under avatar and consumable row beneath board. Spatial mechanics take precedence over copying card-style layers onto every gem.

All numeric values, content names/effects, scoring weights, reward cadence and scope below are prototype defaults or design recommendations unless otherwise specified.

## Turn and trial

1. Plan at leisure; inspect the board, gems, modifiers, relics and usable items.
2. Pick up a gem and drag through adjacent cells, swapping the held gem with each traversed gem. Default orthogonal movement, revisits allowed. Timer starts at first actual displacement; release or expiry commits the path. Use 9 seconds initially (7.5 seconds during Temporal Rift).
3. Resolve all valid formations simultaneously, then effects, clearing, gravity, refill and repeated cascades. No matches resolve during dragging.
4. Check the trial target after the entire move resolves. Proposed: one committed path consumes one turn even if no match; selection without movement is free. Five turns initially. On reaching the target, finish the trial after resolution, award unused-turn bonuses; failure ends the run if turns expire below target.
5. Choose rewards or next map node; retain run-wide build.

Board size is configurable; test 8x8 first versus 6x6 and 7x7 for timed-drag readability. Six base colors with distinguishable silhouettes. Opening boards should be stable (no free initial match score) and support useful movement under active constraints. Refill order is deterministic but not visible to players.

Formations: Triplet, Quad, Quint, Corner, Tee, Cross, plus longer lines and simultaneous independent formations. Unlockable patterns (squares, diagonals, mixed colors, rings) can come later. Count each gem once by default; overlapping lines classify as a single connected formation where appropriate, and independent formations count separately. A **combo** is independent formations in a wave, a **cascade** is successive waves after clearing and refilling, and a **retrigger** repeats a specific effect.

Score per wave = Energy × Resonance × Amplification, summed across the turn. Energy includes formation and gem contributions, resonance accumulates additive bonuses (including cascade depth), amplification multiplies them. Provide a readable breakdown and consistent event ordering; exact numbers are tunable. Reward both precise high-value matches and long cascades.

## Gem collection

Every gem has a unique identity, base type and optional persistent infusion. Standard gems need not have multiple independent card-like scoring layers. Special scaling and multipliers can remain rare effects. Editions and inscriptions are deferred.

At trial start, shuffle all owned gems into a draw pile and populate the board. Cleared gems enter discard; replenish from draw; shuffle discard into draw when exhausted. At trial end reunite all owned gems. Destruction on the board is not permanent collection removal unless explicitly stated. Gem creation, removal and conversion are explicit transactions.

Starting proposal: 120 gems (20 per type), minimum 64 for 8x8, at least 3 colors, at most 50% of one color. These are provisional constraints, not proof of board feasibility. Wildcard treatment and minimum playable composition require tests. No fully monochrome pools. Validate every permanent mutation (including relic-driven ones), reject invalid operations without consuming resources, and preserve gem IDs and upgrades when recoloring. Duplication creates a new independent ID with copied upgrades. Support bulk remove/convert, acquire, duplicate and infuse; transplant later. Inspect full collection by color/status, without revealing next gems or ordered draw pile.

Pool constraints are distinct from board feasibility: bounded deterministic generation/repair must establish a valid board or fail safely, never loop indefinitely. A 64-gem pool can refill by recycling cleared gems. No free score from repairs. Guard against extreme wildcard concentrations, blocked movement and invalid compositions. No permanent mutation may silently violate invariants.

## Three effect layers

- **Gem:** moves with its instance (Volatile destroys neighbors, Gilded produces Flux, Prismatic wildcard).
- **Tile:** tied to board coordinate (Amplifier increases scoring, Time Well restores time once per turn, Locked prevents traversal). Persistent enchanted tiles may survive fresh boards; temporary encounter effects expire.
- **Global:** movement duration, allowed directions, path restrictions, swap limits, gravity, available turns, scoring and relic effects.

Movement economy is central: relics, items and stage modifiers may increase/decrease time, grant diagonal movement, limit swaps or revisits, lock cells, reward unique visited cells, or trade time for score. Time regeneration and path rewards need finite budgets and anti-oscillation rules. Telegraph restrictions before the player begins; never require impossible movement. Portal, conveyor, conversion, echo and mint tiles are promising backlog ideas.

Relics occupy a vertical, reorderable inventory; propose five slots, expandable later. Same-phase triggers resolve top-to-bottom in equipped order; reordering between turns, never during resolution. Consumables are single-use, carried across stages, with a bottom hotbar (three slots initially). Tactical items may affect the board, while crafting items change collection or tile state. Targeting is cancelable and invalid use costs nothing. Exact timing of free scoring items must be defined so they cannot bypass turn/score constraints.

## Branching progression — core requirement

A run is composed of sequential stages on a forward-only branching map, inspired by the strategic route selection of deckbuilding roguelikes. Use original constellation imagery, node symbols and layout. Each Ascension is a segment of the map ending at a Guardian; defeating it unlocks the next Ascension. The player chooses an accessible connected node, not every node on the map. Different paths offer distinct challenges, positive/negative modifiers, and rewards. Show known upcoming encounter modifiers and risk/reward before committing; reveal uncertainty honestly.

Prototype encounter types:
- Standard trial: score target within available turns; normal Flux/reward.
- Modified trial: extra board, movement or scoring rules; improved reward where difficulty warrants.
- Elite: higher challenge and stronger rewards, such as rare relics.
- Sanctum: shop node; spend Flux on relics, items and pool crafting, sell/reroll as appropriate.
- Guardian: distinctive telegraphed modifier and ascension gate.

Future nodes: Forge (gem/tile crafting), Shrine (blessings/curses), Celestial Event (choices and trade-offs). Possible modifiers: shortened time, locked cells, reduced turns, diagonal movement, enhanced tiles, bonus Flux, directional gravity, color-specific scoring, disabled relic. Start with a few simple modifiers; no stage should arbitrarily invalidate a build without warning or counterplay.

Generate a seeded directed acyclic layered graph; all routes must lead to the Guardian, no unreachable or softlocked nodes, choices only on outgoing edges, no repeated rewards or backtracking. Persist collection, relics, consumables, Flux and permanent tile effects between nodes; reset trial scores, temporary debuffs and gem arrangement. Shops occur at selected map nodes rather than automatically after every trial (prototype recommendation). Target two Ascensions, 5–6 node layers each, 2–3 branching paths, and two Guardians for the first full slice. Tune node density to achieve a short satisfying run.

## Economy and progression

Flux buys relics, rerolls, crafting, and items. Proposed rewards: baseline Flux for successful trials, higher elite/Guardian rewards, unused-turn bonuses and economic effects. Avoid one dominant strategy; small specialized pools, diverse pools and large collections should be viable. Initial character Colossus; later distinct original Titans with passive starting rules and pools. No active Titan powers necessary initially. Horizontal unlocks, seeded runs, higher difficulty and endless modes follow validation, not mandatory grinding.

## Visual direction

See [[visual-style]]. Core prototype and validation sequence: [[milestones]].

## Open questions to playtest

Board dimensions and movement duration, exact pool constraints, wildcard resolution, score curve and formation values, frequency of tile upgrades, movement-reward budgets, shop availability and map depth, balance of small versus large pools, accessibility alternative using a swap budget. Do not silently turn speculative content into a release commitment.

**Non-goal:** reproduce any existing game's specific art, characters, layouts or assets. Gem Titans uses its own cosmic arcade identity.
