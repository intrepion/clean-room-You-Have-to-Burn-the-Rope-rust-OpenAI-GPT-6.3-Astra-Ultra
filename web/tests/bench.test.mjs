import assert from "node:assert/strict";
import test from "node:test";
import { execFileSync } from "node:child_process";

test("benchmark compares native and Wasm on the same completed run", () => {
  const output = execFileSync(process.execPath, ["compare.mjs", "--check"], {
    encoding: "utf8",
  });
  const result = JSON.parse(output);
  assert.equal(result.framesPerRun, 240);
  assert.equal(result.finishTicks, 167);
  assert.ok(result.native.medianUs > 0);
  assert.ok(result.wasm.medianUs > 0);
  assert.equal(result.native.pixelHash, result.wasm.pixelHash);
});
