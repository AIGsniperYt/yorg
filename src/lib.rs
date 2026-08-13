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

// now a rust side api to step update the player from js
#[wasm_bindgen]
pub fn step_player(dt: f32, ax: f32, ay: f32) {
    let mut player_state = PLAYER.lock().unwrap(); // same as above
    const SPEED: f32 = 240.0; // how fast the player moves pixels/s
    
    // a = acceleration
    let prev_x = player_state[X];
    let prev_y = player_state[Y];
    player_state[X] += ax * SPEED * dt;
    player_state[Y] += ay * SPEED * dt;
    
    // measured velocity in px/s - real displacement / dt, so it is 0
    // the moment input stops (the camera lookahead relies on this)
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

#[wasm_bindgen]
pub fn get_objects_ptr() -> *const f32 {
    let objects = OBJECTS.lock().unwrap();
    objects.as_ptr()
}

// how many floats the JS Float32Array view should cover
#[wasm_bindgen]
pub fn player_f32_count() -> usize {
    F32_COUNT
}

const OBJECT_STRIDE: usize = 4; // how many "items" per OBJECT - so js can interpret the data
const OBJECT_COUNT: usize = 4; // keep the Mutex size = COUNT * STRIDE!

static OBJECTS: Mutex<[f32; OBJECT_COUNT * OBJECT_STRIDE]> = Mutex::new([
    // x,      y,     size,  type
     // scatter a few around (0,0) so you spawn among them
     220.0,  150.0,  36.0,  0.0, // tree 1
     -180.0,  220.0,  42.0,  1.0, // rock 1
       90.0, -240.0,  38.0,  0.0, // tree 2
      -350.0, -120.0,  14.0,  2.0, // flower 1
]);


// this is needed so the js knows how long to iterate
#[wasm_bindgen]
pub fn object_count() -> usize {
    OBJECT_COUNT
}


// we need to tell how long our array is so js stops reading bytes at the right place
#[wasm_bindgen]
pub fn object_f32_count() -> usize {
    OBJECT_COUNT * OBJECT_STRIDE
}

