import init, { version } from "../pkg/yorg.js";

const PLAYER_F32_COUNT = 6;
const PLAYER_SPEED = 240;
const PLAYER_RADIUS = 14;

const world = { x: 320, y: 240 };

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
    console.log("wasm loaded:", version());

    const app = new PIXI.Application();
    await app.init({
        resizeTo: window,
        background: 0x0b1016,
        antialias: true,
    });
    document.body.appendChild(app.canvas);

    world.x = app.screen.width / 2;
    world.y = app.screen.height / 2;

    const player = new PIXI.Graphics();
    player.circle(0, 0, PLAYER_RADIUS).fill({ color: 0x4fd8f2 });
    app.stage.addChild(player);

    app.ticker.add(() => {
        const dt = Math.min(app.ticker.deltaMS / 1000, 0.05);

        const ax = (keys.right ? 1 : 0) - (keys.left ? 1 : 0);
        const ay = (keys.down ? 1 : 0) - (keys.up ? 1 : 0);
        if (ax !== 0 || ay !== 0) {
            const len = Math.hypot(ax, ay);
            world.x += (ax / len) * PLAYER_SPEED * dt;
            world.y += (ay / len) * PLAYER_SPEED * dt;
        }

        world.x = Math.max(PLAYER_RADIUS, Math.min(app.screen.width - PLAYER_RADIUS, world.x));
        world.y = Math.max(PLAYER_RADIUS, Math.min(app.screen.height - PLAYER_RADIUS, world.y));

        player.position.set(world.x, world.y);
    });
}

main();