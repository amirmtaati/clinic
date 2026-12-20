import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { checkClinicFlow } from "./test-clinic-flow.mjs";
import { tmpdir } from "node:os";
import { access, mkdtemp, rm } from "node:fs/promises";
import { resolve } from "node:path";
import { setTimeout } from "node:timers/promises";

const binaries = process.argv.slice(2);
assert.equal(
  binaries.length,
  2,
  "Pass the clinic app and installer binaries, in that order.",
);
for (const binary of binaries) await access(binary);

const fixture = process.env.CLINIC_TEST_LICENSE;
if (fixture) assert.equal(process.platform, "linux");
const testData = fixture ? await mkdtemp(resolve(tmpdir(), "clinic-e2e-")) : null;
const port = 4444;
const driver = spawn("tauri-driver", ["--port", String(port)], {
  stdio: "inherit",
  env: testData ? { ...process.env, XDG_DATA_HOME: testData } : process.env,
});
let driverError;
driver.on("error", (error) => {
  driverError = error;
});

async function request(method, path, body) {
  const response = await fetch(new URL(path, `http://127.0.0.1:${port}`), {
    method,
    headers: { "content-type": "application/json" },
    body: JSON.stringify(body),
    signal: AbortSignal.timeout(12_000),
  });
  const { value } = await response.json();
  if (!response.ok) {
    throw new Error(`${method} ${path}: ${value?.message ?? response.status}`);
  }
  return value;
}

async function until(check, description) {
  let lastError;
  const deadline = Date.now() + 12_000;
  while (Date.now() < deadline) {
    try {
      if (await check()) return;
    } catch (error) {
      lastError = error;
    }
    await setTimeout(150);
  }
  throw new Error(`Timed out waiting for ${description}`, { cause: lastError });
}

async function checkApp(binary, heading, verifyScreen) {
  const { sessionId } = await request("POST", "/session", {
    capabilities: {
      alwaysMatch: { "tauri:options": { application: resolve(binary) } },
    },
  });
  const session = `/session/${sessionId}`;
  const execute = (script) =>
    request("POST", `${session}/execute/sync`, { script, args: [] });

  try {
    await until(
      () => execute("return document.querySelector('h1') !== null"),
      `${heading} to render`,
    );
    const page = await execute(`
      return {
        language: document.documentElement.lang,
        direction: getComputedStyle(document.body).direction,
        title: document.title,
        heading: document.querySelector("h1").textContent,
        text: document.body.innerText,
        protocol: location.protocol,
        hostname: location.hostname,
      };
    `);
    assert.equal(page.language, "fa");
    assert.equal(page.direction, "rtl");
    assert.equal(page.title, heading);
    assert.equal(page.heading, heading);
    assert.doesNotMatch(page.text, /\p{Script=Latin}/u);
    assert.equal(page.protocol, "tauri:");
    assert.equal(page.hostname, "localhost");

    await until(
      () =>
        execute(`
        return [...document.fonts].some(
          (font) => font.family === "Vazirmatn" && font.status === "loaded"
        );
      `),
      "bundled Vazirmatn to load",
    );

    for (const theme of ["dark", "light", "system"]) {
      await until(
        () =>
          execute(`
          const select = document.querySelector("select");
          select.value = "${theme}";
          select.dispatchEvent(new Event("change", { bubbles: true }));
          const expected = "${theme}" === "system"
            ? (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light")
            : "${theme}";
          return document.documentElement.dataset.theme === expected
            && getComputedStyle(document.documentElement).colorScheme === expected;
        `),
        `${theme} theme to apply`,
      );
    }
    if (binary === binaries[0]) {
      const access = await execute(`
        return window.__TAURI_INTERNALS__.invoke("clinic", {
          payload: JSON.stringify({ action: "status" })
        }).then(({ kind, locked }) => ({ kind, locked }));
      `);
      assert.deepEqual(access, { kind: "access", locked: true });
      const denied = await execute(`
        return window.__TAURI_INTERNALS__.invoke("clinic", {
          payload: JSON.stringify({ action: "run", request: { op: "settings" } })
        }).then(() => false, (code) => code === "locked");
      `);
      assert.equal(denied, true);
      if (fixture) await checkClinicFlow(execute, fixture);
    }
    await verifyScreen(execute);
    console.log(`Passed desktop smoke check for ${binary}`);
  } finally {
    await request("DELETE", session);
  }
}

try {
  await until(async () => {
    if (driverError) throw driverError;
    return (await request("GET", "/status")).ready;
  }, "Tauri WebDriver");
  await checkApp(binaries[0], "مدیریت مطب دندان‌پزشکی", (execute) =>
    until(
      () =>
        execute(`
          const calendar = document.getElementById("appointment-calendar")?.closest("section");
          const dates = [...(calendar?.querySelectorAll("time") ?? [])];
          return dates.length === 7 && dates.every((date) =>
            /[۰-۹]/u.test(date.textContent) && !/[0-9]/u.test(date.textContent)
          );
        `),
      "the default seven-day Jalali calendar to render",
    ),
  );
  await checkApp(binaries[1], "راه‌اندازی نرم‌افزار مطب", (execute) =>
    until(
      () =>
        execute(`
          const photo = document.querySelector('img[src="/clinic-operatory.webp"]');
          return photo?.complete && photo.naturalWidth > 0;
        `),
      "the bundled operatory photo to load",
    ),
  );
} finally {
  driver.kill();
  if (testData) await rm(testData, { recursive: true, force: true });
}
