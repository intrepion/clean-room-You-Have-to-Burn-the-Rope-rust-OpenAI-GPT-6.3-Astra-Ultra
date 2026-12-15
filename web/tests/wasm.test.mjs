import { readFile } from "node:fs/promises";
import test from "node:test";
import assert from "node:assert/strict";

test("a fresh Wasm instance can render and win without importing a network or clock", async () => {
  const bytes = await readFile(
    new URL("../public/bellwake.wasm", import.meta.url),
  );
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const game = instance.exports;
  assert.deepEqual([game.width(), game.height()], [480, 270]);
  const address = game.frame();
  const pixels = new Uint8Array(
    game.memory.buffer,
    address,
    game.width() * game.height() * 4,
  );
  assert.equal(pixels[3], 255);
  assert.equal(game.ticks(), 0);
  for (let tick = 0; tick < 170; tick++) {
    const jump = [12, 48, 84, 120, 164].includes(tick);
    game.advance(16667, (tick < 164 ? 2 : 0) | (jump ? 4 : 0));
  }
  assert.equal(game.won(), 1);
  assert.equal(game.ticks(), 167);
  game.advance(0, 8);
  assert.equal(game.ticks(), 0);
  assert.equal(game.won(), 0);
});
