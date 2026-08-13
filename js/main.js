import init, { get_memory, init_player, step_player, get_player_ptr, player_f32_count, sync_world, get_scratch_ptr, scratch_f32_count } from "../pkg/yorg.js";

const keys = { up: false, down: false, left: false, right: false };

window.addEventListener("keydown", (e) => {
    switch (e.code) {
        case "KeyW": case "ArrowUp":    keys.up = true;    e.preventDefault(); break;
        case "KeyS": case "ArrowDown":  keys.down = true;  e.preventDefault(); break;
        case "KeyA": case "ArrowLeft":  keys.left = true;  e.preventDefault(); break;
        case "KeyD": case "ArrowRight": keys.right = true; e.preventDefault(); break;
    }
});

window.addEventListener("keyup", (e) => {
    switch (e.code) {
        case "KeyW": case "ArrowUp":    keys.up = false;    break;
        case "KeyS": case "ArrowDown":  keys.down = false;  break;
        case "KeyA": case "ArrowLeft":  keys.left = false;  break;
        case "KeyD": case "ArrowRight": keys.right = false; break;
    }
});

async function main() {
    await init();

    const app = new PIXI.Application();
    await app.init({
        resizeTo: window,
        background: 0x0b1016,
        antialias: true,
    });
    document.body.appendChild(app.canvas);

    // open world: player spawns at the world origin (0, 0);
    // the camera owns making them appear on screen, never the data
    init_player(0, 0);

    // player buffer layout from Rust: [x, y, size, vx, vy] = 5 floats
    const playerView = new Float32Array(get_memory().buffer, get_player_ptr(), player_f32_count());

    const texture = await PIXI.Assets.load("assets/player.png");
    texture.source.scaleMode = "nearest";
    const player = new PIXI.Sprite(texture);
    player.anchor.set(0.5);
    player.width = playerView[2] * 2;
    player.height = playerView[2] * 2;

    // the world lives inside a container that the camera translates
    const world = new PIXI.Container();

    // infinite world: Rust derives chunks deterministically into a fixed
    // scratch buffer every frame. we cache sprites PER CHUNK so walking back
    // into an area reuses them instantly. art is presentation's job ->
    // kind maps to coloured shape stubs.
    const CHUNK = 1024; // must match Rust's CHUNK
    const TYPE_STYLE = {
        0: { color: 0x3f8f4f }, // 0 = tree   -> green blob
        1: { color: 0x8a8f98 }, // 1 = rock   -> grey blob
        2: { color: 0xe05a7d }, // 2 = flower -> pink blob
    };
    const chunkView = new Float32Array(get_memory().buffer, get_scratch_ptr(), scratch_f32_count());
    const chunkCache = new Map(); // "cx,cy" -> { container, sprites: [] }

    world.addChild(player); // player renders on top of the scenery
    app.stage.addChild(world);

    // cam = the world coordinate currently at the CENTRE of the screen
    const cam = { x: 0, y: 0 };

    app.ticker.add(() => {
        const dt = Math.min(app.ticker.deltaMS / 1000, 0.05);
        const ax = (keys.right ? 1 : 0) - (keys.left ? 1 : 0);
        const ay = (keys.down ? 1 : 0) - (keys.up ? 1 : 0);
        // ask Rust to redraw the whiteboard FIRST so collision in step_player
        // sees THIS frame's objects (not last frame's)
        const liveFloats = sync_world(playerView[0], playerView[1]);
        const liveObjects = liveFloats / 4;
        step_player(dt, ax, ay, liveObjects);

        // position + cache sprites, grouped by their chunk
        const seenChunks = new Set();
        const slots = new Map(); // chunk key -> next sprite slot for THIS frame
        for (let i = 0; i < liveObjects; i++) {
            const k = i * 4;
            const ox = chunkView[k];
            const oy = chunkView[k + 1];
            const size = chunkView[k + 2];
            const kind = chunkView[k + 3];
            const key = Math.floor(ox / CHUNK) + "," + Math.floor(oy / CHUNK);
            seenChunks.add(key);

            let entry = chunkCache.get(key);
            if (!entry) {
                entry = { container: new PIXI.Container(), sprites: [] };
                world.addChild(entry.container);
                chunkCache.set(key, entry);
            }
            // slot resets to 0 each frame; Rust writes each chunk's 6 objects
            // in a fixed deterministic order, so slot i is always the same
            // object -> we reuse the cached sprite, never leak a new one
            let slot = slots.get(key) ?? 0;
            slots.set(key, slot + 1);
            let sprite = entry.sprites[slot];
            if (!sprite) {
                sprite = new PIXI.Graphics()
                    .circle(0, 0, size)
                    .fill(TYPE_STYLE[kind]?.color ?? 0xffffff);
                entry.container.addChild(sprite);
                entry.sprites.push(sprite);
            }
            sprite.position.set(ox, oy);
        }

        // unload chunks that left the visible ring (memory stays bounded)
        for (const [key, entry] of chunkCache) {
            if (!seenChunks.has(key)) {
                world.removeChild(entry.container);
                chunkCache.delete(key);
            }
        }

        player.position.set(playerView[0], playerView[1]);

        // smart follow camera: smooth + velocity lookahead, never overshoots.
        // lookahead is driven by real Rust velocity, so it collapses to the
        // player the instant they stop -> the camera glides to rest on them.
        const lookahead = 0.25;
        const targetX = playerView[0] + playerView[3] * lookahead;
        const targetY = playerView[1] + playerView[4] * lookahead;
        const alpha = 1 - Math.exp(-8 * dt);
        cam.x += (targetX - cam.x) * alpha;
        cam.y += (targetY - cam.y) * alpha;

        // screen position = world - cam, shifted so cam sits at screen centre
        world.position.set(app.screen.width / 2 - cam.x, app.screen.height / 2 - cam.y);
    });
}

main();