import test from "node:test";
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium } from "playwright";
import { preview } from "astro";

export const browserCoverage = [];
const outDir = process.env.BELLWAKE_COVERAGE;

async function openGame(t, options = {}) {
  const server = await preview({
    outDir,
    server: { host: "127.0.0.1", port: 4519 },
    logLevel: "silent",
  });
  t.after(() => server.stop());
  const browser = await chromium.launch({
    executablePath:
      process.env.CHROMIUM ||
      (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined),
  });
  const page = await browser.newPage(options);
  t.after(async () => {
    try {
      if (outDir) {
        const data = await page.evaluate(() => globalThis.__coverage__);
        assert.ok(data, "The page must use the instrumented build");
        browserCoverage.push(data);
      }
    } finally {
      await browser.close();
    }
  });
  page.setDefaultTimeout(4000);
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  const url = new URL(
    process.env.BELLWAKE_BASE || "/",
    `http://127.0.0.1:${server.port}`,
  );
  page.on("response", (response) => {
    const asset = new URL(response.url());
    if (
      asset.origin === url.origin &&
      (!asset.pathname.startsWith(url.pathname) || response.status() >= 400)
    ) {
      errors.push(`${response.status()} ${asset.pathname}`);
    }
  });
  await page.goto(url.href);
  assert.deepEqual(errors, []);
  await page.locator("#pause:enabled").waitFor();
  return { page, errors };
}

test("keyboard play, pausing and restarting work with no game server", async (t) => {
  const { page, errors } = await openGame(t);
  await page.getByRole("button", { name: "Pause" }).click();
  const timer = page.locator("time");
  await page.keyboard.down("ArrowRight");
  await page.waitForTimeout(100);
  assert.equal(await timer.innerText(), "00:00.00");
  await page.keyboard.up("ArrowRight");
  await page.getByRole("button", { name: "Resume" }).click();
  await page.keyboard.press("Space");
  await page.waitForFunction(
    () => document.querySelector("time").textContent !== "00:00.00",
  );
  await page.keyboard.press("r");
  await page.waitForFunction(
    () => document.querySelector("time").textContent === "00:00.00",
  );
  assert.deepEqual(errors, []);
});

test("landscape touch controls follow direction order and a short tap jumps", async (t) => {
  const { page, errors } = await openGame(t, {
    hasTouch: true,
    viewport: { width: 844, height: 390 },
  });
  const button = (name) => page.getByRole("button", { name });
  const left = await button("Move left").boundingBox();
  const right = await button("Move right").boundingBox();
  assert.ok(left.x + left.width <= right.x);
  await button("Jump").tap();
  await page.waitForFunction(
    () => document.querySelector("time").textContent !== "00:00.00",
  );
  await button("Restart").tap();
  assert.equal(await page.locator("time").innerText(), "00:00.00");
  assert.deepEqual(errors, []);
});

async function freezeClock(page) {
  const now = new Date("2026-01-01T12:00:00Z");
  await page.clock.install({ time: now });
  await page.clock.pauseAt(new Date(now.getTime() + 500));
  await page.reload();
  await page.locator("#pause:enabled").waitFor();
}

test("the keeper can finish using only the published keyboard controls", async (t) => {
  const { page, errors } = await openGame(t);
  await freezeClock(page);
  await page.clock.runFor(32);
  await page.keyboard.down("ArrowRight");
  await page.clock.runFor(200);
  for (let i = 0; i < 4; i++) {
    await page.keyboard.press("Space");
    await page.clock.runFor(600);
  }
  await page.clock.runFor(130);
  await page.keyboard.up("ArrowRight");
  await page.keyboard.press("Space");
  await page.clock.runFor(600);
  assert.match(await page.locator("#goal").innerText(), /awake/);
  const time = await page.locator("time").innerText();
  await page.clock.runFor(350);
  assert.equal(await page.locator("time").innerText(), time);
  await page.keyboard.press("r");
  assert.equal(await page.locator("time").innerText(), "00:00.00");
  assert.match(await page.locator("#goal").innerText(), /Ring the bell/);
  assert.deepEqual(errors, []);
});

test("an active quarter-second stall advances the same 15 ticks as native", async (t) => {
  const { page } = await openGame(t);
  await freezeClock(page);
  // Establish a single initial animation timestamp with no partial ticks.
  await page.clock.fastForward(32);
  await page.keyboard.down("ArrowRight");
  await page.clock.fastForward(250);
  assert.equal(await page.locator("time").innerText(), "00:00.25");
});

test("F is harmless when the browser disables fullscreen", async (t) => {
  const { page, errors } = await openGame(t);
  await page.route("**/", async (route) => {
    const response = await route.fetch();
    await route.fulfill({
      response,
      headers: { ...response.headers(), "permissions-policy": "fullscreen=()" },
    });
  });
  await page.reload();
  await page.locator("#pause:enabled").waitFor();
  assert.equal(await page.locator("#zoom").count(), 0);
  await page.keyboard.press("f");
  await page.keyboard.press("Space");
  await page.waitForFunction(
    () => document.querySelector("time").textContent !== "00:00.00",
  );
  assert.deepEqual(errors, []);
});

test("keyboard shortcuts respect modifiers, repeat and focused buttons", async (t) => {
  const { page, errors } = await openGame(t);
  const button = (name) => page.getByRole("button", { name, exact: true });
  await page.keyboard.press("Alt+p");
  assert.equal(await page.locator("#overlay").isVisible(), false);
  await page.keyboard.down("p");
  await page.keyboard.down("p");
  await page.keyboard.up("p");
  assert.ok(await page.locator("#overlay").isVisible());
  await page.keyboard.press("p");
  assert.ok(await page.locator("#overlay").isHidden());
  await page.keyboard.press("Tab");
  await page.keyboard.press("Space");
  await button("Unmute").waitFor();
  assert.equal(await page.locator("time").innerText(), "00:00.00");
  await button("Unmute").click();
  await button("Mute").waitFor();
  await page.keyboard.press("m");
  await button("Unmute").waitFor();
  await page.keyboard.press("Space");
  await page.waitForFunction(
    () => document.querySelector("time").textContent !== "00:00.00",
  );
  assert.deepEqual(errors, []);
});

test("toggling fullscreen twice restores the frame and control label", async (t) => {
  const { page, errors } = await openGame(t);
  await page.keyboard.press("f");
  await page.getByRole("button", { name: "Exit fullscreen" }).waitFor();
  assert.ok(
    await page.evaluate(
      () => document.fullscreenElement === document.documentElement,
    ),
  );
  await page.keyboard.press("f");
  await page.getByRole("button", { name: "Fullscreen", exact: true }).waitFor();
  assert.equal(await page.evaluate(() => document.fullscreenElement), null);
  assert.deepEqual(errors, []);
});

test("pause releases held pointers and ignores touches until resume", async (t) => {
  const { page, errors } = await openGame(t, {
    hasTouch: true,
    viewport: { width: 844, height: 390 },
  });
  const right = page.getByRole("button", { name: "Move right" });
  await right.hover();
  await page.mouse.down();
  assert.equal(await page.locator(".held").count(), 1);
  await page.keyboard.press("p");
  assert.equal(await page.locator(".held").count(), 0);
  await page.mouse.up();
  await page.mouse.down();
  assert.equal(await page.locator(".held").count(), 0);
  await page.mouse.up();
  assert.deepEqual(errors, []);
});

test("hiding the tab pauses play and clears held movement", async (t) => {
  const { page, errors } = await openGame(t);
  await freezeClock(page);
  // Chromium's headless shell keeps all tabs visible. Deliver the browser's
  // visibility state and event together while the animation clock is frozen.
  const hidden = (value) =>
    page.evaluate((hidden) => {
      Object.defineProperty(document, "hidden", {
        configurable: true,
        value: hidden,
      });
      document.dispatchEvent(new Event("visibilitychange"));
    }, value);
  await page.keyboard.down("ArrowRight");
  await hidden(true);
  assert.ok(await page.locator("#overlay").isVisible());
  await page.clock.runFor(200);
  await hidden(false);
  assert.ok(await page.locator("#overlay").isHidden());
  await page.clock.runFor(200);
  assert.equal(await page.locator("time").innerText(), "00:00.00");
  assert.deepEqual(errors, []);
});

test("a missing Wasm file leaves the controls disabled and suggests a retry", async (t) => {
  const { page } = await openGame(t);
  await page.route("**/bellwake.wasm", (route) =>
    route.fulfill({ status: 404, body: "" }),
  );
  await page.reload();
  await page.getByText("Game unavailable. Reload to retry.").waitFor();
  assert.equal(await page.locator("button:enabled").count(), 0);
});

test("a user action resumes suspended audio", async (t) => {
  const { page, errors } = await openGame(t);
  await page.addInitScript(() => {
    // Retain a handle to the browser's real context to simulate an interruption.
    window.AudioContext = class extends AudioContext {
      constructor(...options) {
        super(...options);
        window.audio = this;
      }
    };
  });
  await page.reload();
  await page.locator("#pause:enabled").waitFor();
  await page.keyboard.press("Space");
  await page.evaluate(() => window.audio.suspend());
  assert.equal(await page.evaluate(() => window.audio.state), "suspended");
  await page.keyboard.press("ArrowLeft");
  await page.waitForFunction(() => window.audio.state === "running");
  assert.deepEqual(errors, []);
});

// The instrumented build allows each page to select a server. The production
// bundle keeps Astro's compile-time PUBLIC_BELLWAKE_SERVER setting.
if (outDir) {
  for (const [apiVersion, label] of [
    [1, "Online"],
    [2, "Offline"],
  ]) {
    test(`API version ${apiVersion} starts ${label} and keeps local play available`, async (t) => {
      const { page, errors } = await openGame(t);
      await page.addInitScript(() => {
        window.testServer = "./fixture";
      });
      const rpc = "**/fixture/bellwake.v1.GameService/GetCapabilities";
      await page.route(rpc, (route) => route.fulfill({ json: { apiVersion } }));
      const response = page.waitForResponse(rpc);
      await page.reload();
      const capabilities = await response;
      await capabilities.finished();
      await page.locator("#pause:enabled").waitFor();
      await page.keyboard.press("Space");
      await page.waitForFunction(
        () => document.querySelector("time").textContent !== "00:00.00",
      );
      assert.equal(await page.locator("#connection").textContent(), label);
      assert.deepEqual(errors, []);
    });
  }
}
