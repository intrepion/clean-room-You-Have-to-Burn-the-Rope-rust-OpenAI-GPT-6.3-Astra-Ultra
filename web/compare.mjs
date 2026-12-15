import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { gzipSync } from "node:zlib";
import assert from "node:assert/strict";

const samples = process.argv.includes("--check") ? 1 : 31;
const { inputs, finishTicks, ...native } = JSON.parse(
  execFileSync(
    "cargo",
    [
      "run",
      "--locked",
      "--quiet",
      "--release",
      "-p",
      "bellwake-game",
      "--example",
      "replay",
      "--",
      String(samples),
    ],
    { encoding: "utf8", cwd: new URL("../", import.meta.url) },
  ),
);
const bytes = readFileSync(new URL("public/bellwake.wasm", import.meta.url));
const { instance } = await WebAssembly.instantiate(bytes, {});
const game = instance.exports;
const framesPerRun = inputs.length;
let pixelHash = 2166136261;
let finish = 0;
for (const input of inputs) {
  game.advance(16667, input);
  const ptr = game.frame();
  const pixels = new Uint8Array(
    game.memory.buffer,
    ptr,
    game.width() * game.height() * 4,
  );
  for (let i = 0; i < pixels.length; i++) {
    pixelHash = Math.imul(pixelHash ^ pixels[i], 16777619) >>> 0;
  }
  if (game.won()) finish = game.ticks();
}
assert.equal(finish, finishTicks);
assert.equal(game.ticks(), 0);
assert.equal(pixelHash, native.pixelHash, "Wasm and native pixels differ");
const times = [];
for (let run = 0; run < samples + 5; run++) {
  const start = performance.now();
  for (const input of inputs) {
    game.advance(16667, input);
    game.frame();
  }
  const us = ((performance.now() - start) * 1000) / framesPerRun;
  if (run >= 5) times.push(us);
}
const medianUs = times.sort((a, b) => a - b)[Math.floor(samples / 2)];
const wasm = {
  medianUs,
  pixelHash,
  bytes: bytes.length,
  gzipBytes: gzipSync(bytes).length,
};
console.log(
  JSON.stringify({ samples, framesPerRun, finishTicks, native, wasm }, null, 2),
);
