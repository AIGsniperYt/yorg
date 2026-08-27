# Project Architecture & Developer Documentation

## Game Vision

A **tower-defense × Factorio-style factory game**, hand-coded from scratch in Rust (compiled to WASM). Build the factory, fortify it, and survive the waves — with the loop, depth, and tuning of a real game, not a tech demo.

The long-form aim: **its own lore and world**, positioned as a sibling of **Equilibrium** — an extension or sequel's sandbox cousin rather than a standalone mini-game. Same universe energy, factory gameplay. That's the eventual destination; this repo is where the factory half is being built first.

Hand-rolled means hand-rolled: no off-the-shelf engine glue for the simulation. The whole performance core is written in Rust by me, because the scale (thousands of live resource packets, routing entities, defenders) only runs smooth in WASM.

## Overview

This project is a high-performance, web-based factory-building and grid-defense simulation inspired by games like *Yorg.io* (and *Factorio*, but less sp). The core game loop combines real-time resource extraction, dynamic conveyor and beam transport routing, automated processing, and periodic wave-defense survival mechanics.

To maintain a 60 FPS target under heavy entity loads — thousands of concurrent resource packets, active defense structures, and pathfinding entities — the project uses a hybrid architecture: WebAssembly (Rust) for the performance-critical simulation logic, and JavaScript/WebGL (PixiJS) for presentation.

---

## Technical Architecture & Core Principles

### 1. Hybrid WASM / JS pipeline

- **Simulation core (Rust / WASM):** all world state, spatial grids, entity data, pathfinding routing tables, resource networks, and collision logic live entirely inside continuous WebAssembly memory buffers.
- **Rendering & WebGL (JavaScript / PixiJS):** the JS thread is strictly a presentation layer. It reads WASM memory buffers directly through typed-array views, allocating no garbage-collected objects during the render loop.

### 2. Decoupled network routing (packet-switched architecture)

- Resource distribution avoids global per-item pathfinding.
- The supply chain is a directed graph of discrete links and nodes, functioning like a localized distance-vector routing protocol.
- Nodes compute and store directional signposts via local flood-fill when the network updates.
- Moving resource packets advance with an `O(1)` directional lookup per node hop.

### 3. Data-oriented state management

- Avoids heavy object-oriented abstractions for active world entities.
- State lives in flat, contiguous arrays in Rust: `Vec<Node>`, `Vec<Link>`, `Vec<Packet>`.
- Minimizes cache misses, memory fragmentation, and main-thread JS garbage-collection stutters.

---

## Module Breakdown & Responsibilities

### WebAssembly engine (`src/`)

- **Graph & routing subsystem:** connection validation between placed structures, link creation, graph mutation, and local route-signpost propagation.
- **Simulation ticker:** advances packet progress, increments entity lifetimes, runs factory production cycles, and enforces network throughput constraints.
- **Memory exporter:** exposes raw memory pointers (`*const f32`) for node coordinates, link vectors, packet progress state, and visual alphas directly to the host.

### Web presentation layer (`js/`)

- **Loop manager & frame clock:** drives the main `requestAnimationFrame` loop, computes delta time (`dt`), and steps the WebAssembly simulation.
- **Buffer synchronization:** maps WASM `Float32Array` views to screen-space transforms and batch-updated display objects.
- **Input & placement controller:** handles UI interaction, mouse hitboxes, structural-placement validation, and dispatches user actions across the WASM boundary.

---

## Build System & Local Development

### Prerequisites

- Rust toolchain, edition 2021 or later
- `wasm-pack`
- Local static server (e.g. Python `http.server`, `npx serve`, or Caddy)

### Build pipeline

1. Compile the Rust module to WebAssembly:

   ```bash
   
   wasm-pack build --target web --out-dir pkg
   ```

2. Serve the project root:

   ```bash
   python3 -m http.server 8080
   ```

3. Open <http://localhost:8080> in a browser.

---

## Development Guidelines & Conventions

- **Zero allocation in hot loops:** no new objects, arrays, or anonymous closures in the JS render loop or the WASM step tick.
- **Ownership & memory boundaries:** JS must treat WASM memory buffers as read-only views except when communicating through exported API calls.
- **Offload scaling systems to WASM:** anything that scales superlinearly with entity count (collision, distance checks, supply-network routing) belongs on the Rust side of the boundary.
