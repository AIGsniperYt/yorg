use std::sync::Mutex; // to make global variables safe because its single thread
use wasm_bindgen::prelude::*; // to make the function callable from JS

// set up alias constants so we dont remember numbers when indexing
const X: usize = 0;
const Y: usize = 1;
const SIZE: usize = 2;
const VX: usize = 3;
const VY: usize = 4;
const F32_COUNT: usize = 5;

// make a new global mutable safe static for the player
// this can be accessed everywhere 
// buffer layout: [x, y, size, vx, vy] - vx/vy = measured velocity px/s
static PLAYER: Mutex<[f32; F32_COUNT]> = Mutex::new([0.0, 0.0, 48.0, 0.0, 0.0]);
// mutex = mutable exclusive (to one thread only - which wasm IS)


// we need a rust side api to init the player from js
#[wasm_bindgen]
pub fn init_player(x: f32, y: f32) {
    // attempts to make a mutable borrow which can only be accessed
    // PLAYER is static, so this doesnt move or clone it
    // player_state is a MutexGuard - a key to unlock the data there
    let mut player_state = PLAYER.lock().unwrap(); // unwrap = panic if access denied because other code is using it
    
    player_state[X] = x;
    player_state[Y] = y;
    player_state[SIZE] = 48.0;
    player_state[VX] = 0.0;
    player_state[VY] = 0.0;
}

// the player's hitbox is a RECTANGLE (matches the slender sprite), and these
// two numbers are its half-width / half-height as a FRACTION of `size`.
// the sprite renders at size*2 = 96px square, but the visible body inside is
// slim, so we collide as e.g. 60% wide x 88% tall. tune to hug the art.
const HITBOX_W: f32 = 0.60;
const HITBOX_H: f32 = 0.88;

// now a rust side api to step update the player from js
// NOTE: took a 4th arg - object_count = how many objects are valid in SCRATCH
// this frame. JS passes this right after sync_world() fills the scratch buffer
#[wasm_bindgen]
pub fn step_player(dt: f32, ax: f32, ay: f32, object_count: usize) {
    let mut player_state = PLAYER.lock().unwrap(); // same as above
    const SPEED: f32 = 240.0; // how fast the player moves pixels/s

    // where we started, so we can measure real velocity at the end
    let prev_x = player_state[X];
    let prev_y = player_state[Y];

    // try the full intended move first - we'll un-overlap afterwards
    let mut new_x = player_state[X] + ax * SPEED * dt;
    let mut new_y = player_state[Y] + ay * SPEED * dt;

    // the player is a rectangle centred at (new_x, new_y) with these half-
    // extents. HALF because we measure from the centre to an edge, not edge
    // to edge. computed from `size` so it scales with the sprite.
    let hw = player_state[SIZE] * HITBOX_W;
    let hh = player_state[SIZE] * HITBOX_H;

    // lock the scratch buffer ONCE - the helper below reads it too
    let objects = SCRATCH.lock().unwrap();

    // resolve() pushes the player OUT of any object they overlap, instead of
    // just rejecting a whole axis. this is what removes the "snag": instead
    // of freezing, you get pushed along the wall's surface = smooth sliding.
    fn resolve(objects: &[f32], object_count: usize, px: &mut f32, py: &mut f32, hw: f32, hh: f32) {
        for i in 0..object_count {
            let s = i * STRIDE; // start of this object's 4 floats

            // flowers (kind 2) are tiny + passable - skip them entirely
            if objects[s + 3] == 2.0 {
                continue;
            }

            let cx = objects[s + 0]; // object circle centre x
            let cy = objects[s + 1]; // object circle centre y
            let r = objects[s + 2]; // object circle radius

            // THE trick of rectangle-vs-circle: find the closest point ON the
            // rectangle to the circle's centre, then treat it like a circle-
            // circle test against THAT point. clamp() locks the value into the
            // rectangle's range - if the centre is inside, the closest point
            // is the centre itself (distance 0).
            let closest_x = cx.clamp(*px - hw, *px + hw);
            let closest_y = cy.clamp(*py - hh, *py + hh);

            // vector from closest point -> circle centre
            let dx = cx - closest_x;
            let dy = cy - closest_y;
            let d2 = dx * dx + dy * dy;

            if d2 < r * r {
                let dist = d2.sqrt();
                if dist > 0.0 {
                    // normal case: circle is OUTSIDE the rect. push the rect
                    // AWAY from the centre (that's the -dx/-dy) until it just
                    // stops touching. moving along the normal leaves the
                    // sideways motion intact -> that's sliding.
                    let push = r - dist;
                    *px += -dx / dist * push;
                    *py += -dy / dist * push;
                } else {
                    // circle centre is INSIDE the rectangle (dist 0 = no
                    // direction). push out through whichever edge needs the
                    // least travel, so it always pops free cleanly.
                    let left = *px + hw - cx; // to exit out the right edge
                    let right = cx - (*px - hw); // ...out the left edge
                    let top = *py + hh - cy; // ...out the bottom edge
                    let bottom = cy - (*py - hh); // ...out the top edge
                    let min = left.min(right).min(top).min(bottom);
                    if min == left {
                        *px = cx - hw;
                    } else if min == right {
                        *px = cx + hw;
                    } else if min == top {
                        *py = cy - hh;
                    } else {
                        *py = cy + hh;
                    }
                }
            }
        }
    }

    // move, then un-overlap. running resolve a few times lets corners between
    // two objects settle smoothly instead of wedging the player in.
    for _ in 0..3 {
        resolve(&objects[..], object_count, &mut new_x, &mut new_y, hw, hh);
    }

    // commit the final (pushed-out) position
    player_state[X] = new_x;
    player_state[Y] = new_y;

    drop(objects); // release the scratch lock, done reading objects

    // measured velocity in px/s - real displacement / dt, so it is 0
    // the moment input stops (the camera lookahead relies on this).
    // if we were blocked the displacement reflects what actually moved, so
    // the velocity is honest and the camera glide follows naturally.
    if dt > 0.0 {
        player_state[VX] = (player_state[X] - prev_x) / dt;
        player_state[VY] = (player_state[Y] - prev_y) / dt;
    }
}

// hand over the raw memory as WASM memory object to js 
// for 0 copy fast access to the player state and debugging!
// NOTE: cannot be named `memory` - the wasm binary already exports its own
// linear memory under that name, so it would be a duplicate and the build fails
#[wasm_bindgen]
pub fn get_memory() -> wasm_bindgen::JsValue {
    wasm_bindgen::memory()
}


// This is the get_ptr functions section, giving pointers to js

#[wasm_bindgen]
pub fn get_player_ptr() -> *const f32 { // remember, our player mutex stores f32!
    let player_state = PLAYER.lock().unwrap(); // same as above
    player_state.as_ptr() // returns the pointer location so JS can direct access
}

// how many floats the JS Float32Array view should cover
#[wasm_bindgen]
pub fn player_f32_count() -> usize {
    F32_COUNT
}

const SEED: u64 = 1234567890;
const OBJ_PER_CHUNK: usize = 6;
const CHUNK_SIZE: f32 = 1024.0;
const STRIDE: usize = 4; // how many data items per object

const RENDER_DISTANCE: i32 = 1;
// (2*RD+1) is the ring WIDTH: with RD=1 that's 3x3=9 chunks, not 2^2=4!
const VISIBLE_CHUNKS: usize = ((2 * RENDER_DISTANCE + 1) as usize).pow(2);
const MAX_FLOATS: usize = VISIBLE_CHUNKS * OBJ_PER_CHUNK * STRIDE;

// a scratch buffer that inf overwrites itself instead of overfilling :D
static SCRATCH: Mutex<[f32; MAX_FLOATS]> = Mutex::new([0.0; MAX_FLOATS]);

fn hash(mut v: u64) -> u64 { // splitmix64-style mixer
    v = v.wrapping_add(0x9E3779B97F4A7C15);
    v = (v ^ (v >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    v = (v ^ (v >> 27)).wrapping_mul(0x94D049BB133111EB);
    v ^ (v >> 31)
}

// 0..1 float from any (cx, cy, slot) - each attribute uses a different slot
// so x, y and kind all get independent randomness:
fn rand01(cx: i32, cy: i32, slot: usize) -> f32 {
    let h = hash(SEED ^ (cx as u64) ^ (cy as u64).rotate_left(16) ^ (slot as u64).rotate_left(32));
    h as f32 / u64::MAX as f32
}

//   PURE function - what SHOULD exist in this chunk (the canonical world)
fn generate_chunk(cx: i32, cy: i32, out: &mut [f32]) -> usize {
    // the chunk is a 3x2 grid of CELLS - each object owns ONE cell and is
    // only allowed to jitter INSIDE it. that's the overlap fix: two objects
    // can never land on the same spot because they never leave their own box
    const GRID_W: usize = 3;
    const GRID_H: usize = 2;
    let cell_w = CHUNK_SIZE / GRID_W as f32; // 341px wide per cell
    let cell_h = CHUNK_SIZE / GRID_H as f32; // 512px tall per cell

    // a deterministic "centre of gravity" for this chunk (slots 900/901) -
    // objects lean toward it, so chunks get loose natural clumps instead of
    // boring uniform spacing. still 100% deterministic - same chunk, same clump
    let ccx = rand01(cx, cy, 900);
    let ccy = rand01(cx, cy, 901);

    // the chunk's THEME (slot 902): some chunks are forests, some rocky,
    // some mixed - gives the land personality instead of every chunk = same
    let theme = rand01(cx, cy, 902);

    let mut n = 0;
    for i in 0..OBJ_PER_CHUNK {
        let s = i * STRIDE;
        let col = i % GRID_W; // which column this object owns
        let row = i / GRID_W; // which row

        // this cell's centre as a fraction of the whole chunk (0..1)
        let cell_cx = (col as f32 + 0.5) / GRID_W as f32;
        let cell_cy = (row as f32 + 0.5) / GRID_H as f32;

        // how far this cell sits from the clump centre, clamped so the jitter
        // below can never push us OUT of our own cell (that's the guarantee)
        let bias_x = (ccx - cell_cx).clamp(-0.3, 0.3);
        let bias_y = (ccy - cell_cy).clamp(-0.3, 0.3);

        // position fraction INSIDE our cell: 0.5 = dead centre, pulled toward
        // the clump by at most 0.3 -> always stays in the safe 0.2..0.8 band,
        // so we never touch a cell wall (and never a neighbour's object)
        let fx = 0.5 + bias_x * rand01(cx, cy, s + 0);
        let fy = 0.5 + bias_y * rand01(cx, cy, s + 1);

        // turn the cell fraction into an absolute world position
        out[s + 0] = cx as f32 * CHUNK_SIZE + (col as f32 + fx) * cell_w;
        out[s + 1] = cy as f32 * CHUNK_SIZE + (row as f32 + fy) * cell_h;

        // kind weighted by this chunk's theme - each roll is still its own
        // deterministic hash, so nothing changes between visits
        let kind = rand01(cx, cy, s + 2);
        let k = if theme < 0.35 {
            if kind < 0.7 { 0 } else if kind < 0.9 { 2 } else { 1 } // forest-heavy
        } else if theme < 0.7 {
            if kind < 0.7 { 1 } else if kind < 0.9 { 2 } else { 0 } // rocky
        } else {
            if kind < 0.4 { 0 } else if kind < 0.8 { 1 } else { 2 } // mixed
        };
        out[s + 3] = k as f32;

        // size owned by kind: tree 36, rock 42, flower 14
        out[s + 2] = match k { 0 => 36.0, 1 => 42.0, 2 => 14.0, _ => 30.0 };
        n += STRIDE;
    }
    n
}

//   MANAGER - refill the whiteboard with everything visible around the player
#[wasm_bindgen]
pub fn sync_world(px: f32, py: f32) -> usize {
    let mut scratch = SCRATCH.lock().unwrap();
    let pcx = (px / CHUNK_SIZE).floor() as i32; // what does this "p" mean?
    let pcy = (py / CHUNK_SIZE).floor() as i32;
    let mut written = 0; // how does any of this work?
    for cy in (pcy - RENDER_DISTANCE)..=(pcy + RENDER_DISTANCE) {
        for cx in (pcx - RENDER_DISTANCE)..=(pcx + RENDER_DISTANCE) {
            written += generate_chunk(cx, cy, &mut scratch[written..]);
        }
    }
    written
}

#[wasm_bindgen]
pub fn get_scratch_ptr() -> *const f32 {
    let scratch = SCRATCH.lock().unwrap();
    scratch.as_ptr()
}
//
#[wasm_bindgen]
pub fn scratch_f32_count() -> usize {
    MAX_FLOATS
}