import init, { get_memory, init_player, step_player, get_player_ptr, player_f32_count } from "../pkg/yorg.js";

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

    init_player(app.screen.width / 2, app.screen.height / 2);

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
    world.addChild(player);
    app.stage.addChild(world);

    const cam = { x: playerView[0], y: playerView[1] };

    app.ticker.add(() => {
        const dt = Math.min(app.ticker.deltaMS / 1000, 0.05);
        const ax = (keys.right ? 1 : 0) - (keys.left ? 1 : 0);
        const ay = (keys.down ? 1 : 0) - (keys.up ? 1 : 0);
        step_player(dt, ax, ay);

        player.position.set(playerView[0], playerView[1]);

        // smart follow camera: smooth + velocity lookahead, never overshoots.
        // lookahead is driven by real Rust velocity, so it collapses to the
        // player the instant they stop -> the camera glides to rest on them.
        const lookahead = 0.35;
        const targetX = playerView[0] + playerView[3] * lookahead;
        const targetY = playerView[1] + playerView[4] * lookahead;
        const alpha = 1 - Math.exp(-8 * dt);
        cam.x += (targetX - cam.x) * alpha;
        cam.y += (targetY - cam.y) * alpha;

        world.position.set(-cam.x, -cam.y);
    });
}

main();