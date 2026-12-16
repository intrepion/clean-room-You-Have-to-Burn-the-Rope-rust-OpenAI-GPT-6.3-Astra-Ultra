import test from "node:test";
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium } from "playwright";
import { preview } from "astro";

async function openGame(t, options = {}) {
  const server = await preview({
    server: { host: "127.0.0.1", port: 4519 },
    logLevel: "silent",
  });
  t.after(() => server.stop());
  const browser = await chromium.launch({
    executablePath:
      process.env.CHROMIUM ||
      (existsSync("/usr/bin/chromium") ? "/usr/bin/chromium" : undefined),
  });
  t.after(() => browser.close());
  const page = await browser.newPage(options);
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

test("the keeper can finish using only the published keyboard controls", async (t) => {
  const { page, errors } = await openGame(t);
  const now = new Date("2026-01-01T12:00:00Z");
  await page.clock.install({ time: now });
  await page.clock.pauseAt(new Date(now.getTime() + 500));
  await page.reload();
  await page.waitForFunction(
    () => !document.querySelector("#pause").disabled,
    undefined,
    { polling: 25 },
  );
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
  assert.deepEqual(errors, []);
});

test("an active quarter-second stall advances the same 15 ticks as native", async (t) => {
  const { page } = await openGame(t);
  const now = new Date("2026-01-01T12:00:00Z");
  await page.clock.install({ time: now });
  await page.clock.pauseAt(new Date(now.getTime() + 500));
  await page.reload();
  await page.clock.runFor(28);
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
