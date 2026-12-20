import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFile } from "node:fs/promises";

// The caller starts the app with a disposable local data directory.
export async function checkClinicFlow(execute, fixture) {
  const license = await readFile(fixture, "utf8");
  const password = randomUUID();
  const call = (command) =>
    execute(`return window.__TAURI_INTERNALS__.invoke("clinic", {
      payload: ${JSON.stringify(JSON.stringify(command))}
    });`);
  const run = (op, fields) => call({ action: "run", request: { op, ...fields } });
  const status = await call({ action: "status" });
  assert.equal(status.state, "unlicensed");
  await call({ action: "setup", owner: "آزمایشی", password, license });
  const unlocked = await call({ action: "unlock", password });
  assert.equal(unlocked.locked, false);
  const { id: patient } = await run("save_patient", {
    first_name: "تست",
    last_name: "آزمایشی",
    code_melli: "۰۰۱۲۳۴۵۶۷۹",
    phone: "۰۹۱۲۳۴۵۶۷۸۹",
    notes: "",
  });
  const { id: service } = await run("save_service", {
    name: "آزمایش",
    price: "500",
    active: true,
    items: [],
  });
  const { id: visit } = await run("schedule", {
    patient,
    start: Math.floor(Date.now() / 1000),
    duration: 30,
    notes: "",
    lines: [{ service, quantity: 1 }],
  });
  for (const step of ["checked_in", "in_progress"]) {
    await run("transition", { visit, status: step });
  }
  const { id: bill } = await run("complete", { visit, discount: "50" });
  await run("pay", {
    bill,
    amount: "300",
    method: "card",
    paid_at: Math.floor(Date.now() / 1000),
  });
  const receipt = await run("receipt", { bill });
  assert.equal(receipt.bill.status, "partially_paid");
  const finance = await run("finance", {
    from: 0,
    to: Math.floor(Date.now() / 1000) + 1,
  });
  assert.equal(finance.billed, "450");
  assert.equal(finance.collected, "300");
  assert.equal(finance.outstanding, "150");
  assert.equal((await call({ action: "lock" })).locked, true);
}
