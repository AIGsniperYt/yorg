# Project Architecture & Developer Documentation

## Overview

This project is a high-performance, web-based factory building and grid-defense simulation inspired by games like *Yorg.io* and *Factorio*. The core game loop combines real-time resource extraction, dynamic conveyor and beam transport routing, automated processing, and periodic wave-defense survival mechanics.

To maintain 60 FPS performance under heavy entity loads—including thousands of concurrent resource packets, active defense structures, and pathfinding entities—the project utilizes a hybrid architecture leveraging WebAssembly (Rust) for performance-critical simulation logic and JavaScript/WebGL (PixiJS) for presentation.

---

## Technical Architecture & Core Principles

### 1. Hybrid WASM / JS Pipeline

* **Simulation Core (Rust / WASM):** All world state, spatial grids, entity data, pathfinding routing tables, resource networks, and collision logic reside entirely within continuous WebAssembly memory buffers.
* **Rendering & WebGL (JavaScript / PixiJS):** The JavaScript thread acts strictly as a presentation layer. It reads WASM memory buffers directly using typed array views without allocating garbage-collected objects during the render loop.

### 2. Decoupled Network Routing (Packet-Switched Architecture)

* Resource distribution avoids global per-item pathfinding.
* The supply chain operates as a directed graph of discrete links and nodes, functioning like a localized distance-vector routing protocol.
* Nodes compute and store directional signposts via local flood-fill algorithms upon network updates.
* Moving resource packets operate independently with $O(1)$ directional lookup per node hop.

### 3. Data-Oriented State Management

* Avoids heavy object-oriented abstractions for active world entities.
* State is stored in flat, contiguous vector arrays in Rust memory (`Vec<Node>`, `Vec<Link>`, `Vec<Packet>`).
* Minimizes cache misses, memory fragmentation, and eliminates main-thread JavaScript garbage collection stutters.

---

## Module Breakdown & Responsibilities

### WebAssembly Engine (`src/`)

* **Graph & Routing Subsystem:** Handles connection validation between placed structures, link creation, graph mutation, and local route signpost propagation.
* **Simulation Ticker:** Updates packet progress, increments entity lifetimes, processes factory production cycles, and enforces network throughput constraints.
* **Memory Exporter:** Exposes raw memory pointers (`*const f32`) for node coordinates, link vectors, packet progress states, and visual alphas directly to the host environment.

### Web Presentation Layer (`js/`)

* **Loop Manager & Frame Clock:** Manages the main requestAnimationFrame loop, calculates delta time (`dt`), and drives the WebAssembly step function.
* **Buffer Synchronization:** Maps WASM Float32 memory views to screen-space transformation matrices and batch-updated display objects.
* **Input & Placement Controller:** Handles UI interactions, mouse hitboxes, structural placement validation, and user action dispatches to the WebAssembly boundary.

---

## Build System & Local Development Setup

### Prerequisites

* Rust toolchain (edition 2021 or later)
* `wasm-pack` build utility
* Local HTTP server environment (e.g., Python `http.server`, Node.js `serve`, or Caddy)

### Build Pipeline

1. Compile the Rust module targeting WebAssembly Web outputs:
```bash
wasm-pack build --target web --out-dir pkg
```

2. Launch a local web server from the project root directory:
```bash
python3 -m http.server 8080
```

3. Open the browser to the local host address (`http://localhost:8080`) to view the application.

---

## Development Guidelines & Conventions

* **Zero Allocation in Hot Loops:** No new objects, arrays, or anonymous closures should be allocated inside the JavaScript render loop or the WebAssembly step tick.
* **Ownership & Memory Boundaries:** JavaScript must treat WebAssembly memory buffers as read-only views unless explicitly communicating through exported API calls.
* **Incremental WASM Offloading:** Any game system that scales exponentially with entity count (e.g., collision, distance checks, supply network routing) must be implemented on the Rust side of the WASM boundary.