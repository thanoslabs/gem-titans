---
title: Visual Style
tags: [design, art]
date: 2026-12-23
---

# Cosmic Arcade Pixel Art

The approved direction leans strongly into retro pixel art: playful tactile arcade presentation, original cosmic mythology, restrained psychedelic effects that intensify during successful cascades. Look to Balatro and RACCOIN for feedback, legibility and arcade personality; look to chunky proportions of Enter the Gungeon and Nuclear Throne for avatar design. These are broad inspirations, not templates for reproducing specific artwork, characters or interfaces.

## Gameplay layout

- Central board is the largest element, with a movement timer immediately above it. During planning time is full; during drag the meter drains and communicates urgency.
- Left: trial target, current score, Energy/Mult (and amplification breakdown as needed), remaining turns, Flux, combo/cascade counters and gem collection access.
- Right: small, stubby animated Titan avatar (not an enormous portrait) and a vertical relic inventory directly below it. Top-to-bottom activation order; scroll if content exceeds space. Visible capacity, tooltips, drag-to-reorder and clear trigger feedback.
- Under board: horizontal consumable hotbar, targeted/cancelable use and visible capacity.
- **No next-gem preview** anywhere. Collection inspection must not disclose draw order.
- Map: forward-only original constellation graph, node icons differentiated by type, reachable/current/completed states and clear modifier/reward previews. Keep path choices visually legible.

## Art and motion

- Chunky, original pixel gems with distinct silhouettes and limited facet palettes; six types.
- Small avatars with oversized heads, stubby limbs, visible personality, simple idle, reaction and win/loss frames. Proposed 32x32 native sprites.
- Relic icons and item sprites should be readable at small sizes, with strong silhouettes. Illustrate infusions on gems without obscuring their match type. Distinguish fixed tile effects via ground markings/borders and symbols, not color alone.
- Warm retro jewel palette: deep cosmic indigo, violet, coral, gold, mint, cream. Backgrounds use animated celestial textures, subtle dithering and parallax, without obscuring board cells. Avoid ornate fantasy UI or continuous heavy distortion.
- Reference resolution and exact sprite sizes remain adjustable (start with a 16:9 layout; 24–32 px gem sprites and integer/nearest-neighbor scaling).
- A gem follows the cursor immediately, swaps have crisp feedback, drops and matches use snappy motion. Highlight held gem, path restrictions, active buffs/debuffs, and expiry.
- Escalate audiovisual feedback during cascades: crystalline clicks, melodic rising notes, pixel debris, score ticks, relic pulses and brief cosmic effects. Keep animation speed adjustable and resolution non-blocking to the simulation.
- Reduced motion/flashing, scalable readable text, color/shape coding, keyboard/controller and alternative movement accommodation where feasible. No compulsory CRT effect.

Earlier cosmic monolith and gem concept images remain exploratory art references only; the later small-avatar and no-preview HUD decisions supersede earlier mockups.

See [[game-design]] and [[milestones]].
