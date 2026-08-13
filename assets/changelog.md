# Changelog

### UPDATE 13/8/2026 UPDATE 1.6

#### Date: 13/8/2026
- **changed: the wilds are evenly spread** — scenery now sits in tidy, non-overlapping arrangements as you wander.

### UPDATE 13/8/2026 UPDATE 1.5

#### Date: 13/8/2026
- **changed: movement feels right** — you slide smoothly around trees and rocks instead of getting stuck, and your hitbox hugs your sprite so collisions are fair from every direction.

### UPDATE 13/8/2026 UPDATE 1.4

#### Date: 13/8/2026
- **added: endless wilderness** — the land now generates forever as you walk, with trees, rocks and flowers in every direction.

### UPDATE 13/8/2026 UPDATE 1.3

#### Date: 13/8/2026
- **added: the land is waking up** — trees, rocks, and flowers now dot the world around you.

### UPDATE 13/8/2026 UPDATE 1.2

#### Date: 13/8/2026
- **fixed: you're properly centred now** — you sit dead-centre on screen and the world scrolls smoothly around you.

### UPDATE 13/8/2026 UPDATE 1.1

#### Date: 13/8/2026
- **added: the camera glides now** — the view smoothly follows you instead of snapping, and leans gently ahead in the direction you're moving. When you stop, it settles right back on you — no jitter, no overshoot.
- **changed: you're bigger on screen** — the player is scaled up so they're easier to see, and they stay razor sharp (proper pixel-art rendering now).

### UPDATE 13/8/2026 UPDATE 1

#### Date: 13/8/2026
- **added: you're in** — you spawn in the middle of an open, borderless world. There are no walls and no corners; the world is yours to roam.
- **added: you can move** — steer with **WASD** or the **arrow keys**, in any direction, diagonals included. Movement speed is a brisk 240 pixels per second.
- **changed: you now have a real sprite** — the little circle placeholder is gone, replaced with an actual player sprite.
- **(under the hood) the engine is native** — your position and movement are computed in fast compiled code, and the game reads that state straight out of memory every single frame so the render loop never has to slow down or rebuild. That's the whole point of this project, and it's already live.