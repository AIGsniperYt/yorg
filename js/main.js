import init, { get_memory, init_player, step_player, get_player_ptr, player_f32_count, get_objects_ptr, object_count, object_f32_count } from "../pkg/yorg.js";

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

    // world objects: layout [x, y, size, kind] read straight from Rust each
    // frame. art is presentation's job -> kind maps to coloured shape stubs
    const KIND_STYLE = {
        0: { color: 0x3f8f4f }, // 0 = tree   -> green blob
        1: { color: 0x8a8f98 }, // 1 = rock   -> grey blob
        2: { color: 0xe05a7d }, // 2 = flower -> pink blob
    };
    const objectView = new Float32Array(get_memory().buffer, get_objects_ptr(), object_f32_count());
    const objects = [];
    for (let i = 0; i < object_count(); i++) {
        const size = objectView[i * 4 + 2];
        const kind = objectView[i * 4 + 3];
        const sprite = new PIXI.Graphics()
            .circle(0, 0, size)
            .fill(KIND_STYLE[kind]?.color ?? 0xffffff);
        world.addChild(sprite);
        objects.push(sprite);
    }

    world.addChild(player); // player renders on top of the scenery
    app.stage.addChild(world);

    // cam = the world coordinate currently at the CENTRE of the screen
    const cam = { x: 0, y: 0 };

    app.ticker.add(() => {
        const dt = Math.min(app.ticker.deltaMS / 1000, 0.05);
        const ax = (keys.right ? 1 : 0) - (keys.left ? 1 : 0);
        const ay = (keys.down ? 1 : 0) - (keys.up ? 1 : 0);
        step_player(dt, ax, ay);

        player.position.set(playerView[0], playerView[1]);

        // objects are static: no stepping, just reflect the Rust buffer
        for (let i = 0; i < objects.length; i++) {
            const o = objects[i];
            o.position.set(objectView[i * 4], objectView[i * 4 + 1]);
        }

        // smart follow camera: smooth + velocity lookahead, never overshoots.
        // lookahead is driven by real Rust velocity, so it collapses to the
        // player the instant they stop -> the camera glides to rest on them.
        const lookahead = 0.35;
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