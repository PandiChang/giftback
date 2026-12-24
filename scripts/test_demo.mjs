// Tests the pure accounting core embedded in demo.html, so the browser
// demo can never silently drift from the contract's money rules.
// Run: node --test scripts/test_demo.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const html = readFileSync(new URL("../demo.html", import.meta.url), "utf8");
const match = html.match(/<script id="giftback-core">([\s\S]*?)<\/script>/);
assert.ok(match, "demo.html must contain the giftback-core script");
const makeGiftBackDemo = new Function(`${match[1]}; return makeGiftBackDemo;`)();

test("demo core: 33/33/34 redemptions release bonus 3/3/4, conservation holds", () => {
  const d = makeGiftBackDemo();
  d.create(100);
  d.addBonus(10);
  assert.equal(d.redeem(33).bonusNow, 3);
  assert.equal(d.redeem(33).bonusNow, 3);
  assert.equal(d.redeem(34).bonusNow, 4);
  assert.equal(d.card.status, "Exhausted");
  assert.equal(d.wallets.Merchant, 50 - 10 + 110);
  assert.ok(d.conservationOk());
});

test("demo core: expiry give-back returns principal and unreleased bonus", () => {
  const d = makeGiftBackDemo();
  d.create(100);
  d.addBonus(10);
  d.redeem(40); // releases floor(10*40/100)=4 bonus
  d.regift("Friend");
  const r = d.close("ExpiredRefunded");
  assert.equal(r.toSender, 60);
  assert.equal(r.toMerchant, 6);
  assert.equal(d.wallets.Sender, 60);
  assert.ok(d.conservationOk());
  assert.throws(() => d.redeem(1), /not active/);
});

test("demo core: invalid amounts and over-redeem are rejected, nothing moves", () => {
  const d = makeGiftBackDemo();
  d.create(100);
  assert.throws(() => d.redeem(0), /positive integer/);
  assert.throws(() => d.redeem(101), /exceeds/);
  assert.throws(() => d.regift("Merchant"), /invalid/);
  assert.equal(d.card.principalLeft, 100);
  assert.ok(d.conservationOk());
});

test("demo core: preset B sequence (spend 40, regift, spend 20, expiry)", () => {
  const d = makeGiftBackDemo();
  d.create(100); d.addBonus(10);
  assert.equal(d.redeem(40).bonusNow, 4);
  d.regift("Friend");
  assert.equal(d.redeem(20).bonusNow, 2);
  const r = d.close("ExpiredRefunded");
  assert.equal(r.toSender, 40);
  assert.equal(r.toMerchant, 4);
  assert.equal(d.wallets.Sender, 40);
  assert.equal(d.wallets.Merchant, 50 - 10 + 44 + 22 + 4);
  assert.ok(d.conservationOk());
});
