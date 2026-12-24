import { test } from "node:test";
import assert from "node:assert/strict";
import { GiftBackModel, GiftBackError, MAX_DURATION_SECS } from "./giftback.mjs";

const NOW = 1_700_000_000n;
const DAY = 86_400n;

function setup(opts) {
  const m = new GiftBackModel(opts);
  m.fund("sender", 1_000_000n);
  m.fund("merchant", 1_000_000n);
  return m;
}

function create(m, amount = 100n, expiresAt = NOW + 30n * DAY) {
  return m.createCard({
    sender: "sender",
    recipient: "recipient",
    merchant: "merchant",
    amount,
    expiresAt,
    now: NOW,
  });
}

const throwsCode = (fn, code) =>
  assert.throws(fn, (e) => e instanceof GiftBackError && e.code === code);

test("bonus releases 3/3/4 across 33/33/34 redemptions, remainder swept", () => {
  const m = setup();
  const id = create(m);
  m.addBonus({ merchant: "merchant", cardId: id, amount: 10n, now: NOW });
  assert.equal(m.redeem({ recipient: "recipient", cardId: id, amount: 33n, now: NOW }), 36n);
  assert.equal(m.redeem({ recipient: "recipient", cardId: id, amount: 33n, now: NOW }), 36n);
  assert.equal(m.redeem({ recipient: "recipient", cardId: id, amount: 34n, now: NOW }), 38n);
  assert.equal(m.getCard(id).status, "Exhausted");
  assert.equal(m.locked, 0n);
  assert.equal(m.balanceOf("merchant"), 1_000_100n);
});

test("expiry gives back unspent principal and unreleased bonus", () => {
  const m = setup();
  const id = create(m, 100n, NOW + 7n * DAY);
  m.addBonus({ merchant: "merchant", cardId: id, amount: 10n, now: NOW });
  m.redeem({ recipient: "recipient", cardId: id, amount: 40n, now: NOW });
  throwsCode(() => m.expireRefund({ cardId: id, now: NOW + 7n * DAY - 1n }), "NotYetExpired");
  throwsCode(
    () => m.redeem({ recipient: "recipient", cardId: id, amount: 1n, now: NOW + 7n * DAY }),
    "CardExpired",
  );
  m.expireRefund({ cardId: id, now: NOW + 7n * DAY });
  assert.equal(m.balanceOf("sender"), 999_960n);
  assert.equal(m.balanceOf("merchant"), 1_000_000n - 10n + 44n + 6n);
  assert.equal(m.locked, 0n);
  throwsCode(() => m.expireRefund({ cardId: id, now: NOW + 8n * DAY }), "CardNotActive");
});

test("regift, joint cancel, top-up monotonic bonus", () => {
  const m = setup();
  const id = create(m);
  m.addBonus({ merchant: "merchant", cardId: id, amount: 10n, now: NOW });
  assert.equal(m.redeem({ recipient: "recipient", cardId: id, amount: 50n, now: NOW }), 55n);
  m.topUp({ sender: "sender", cardId: id, amount: 100n, now: NOW });
  assert.equal(m.redeem({ recipient: "recipient", cardId: id, amount: 50n, now: NOW }), 50n);
  m.regift({ recipient: "recipient", cardId: id, newRecipient: "friend", now: NOW });
  throwsCode(
    () => m.redeem({ recipient: "recipient", cardId: id, amount: 1n, now: NOW }),
    "InvalidParty",
  );
  // Cancel needs both sides.
  throwsCode(
    () => m.cancel({ senderAgrees: true, recipientAgrees: false, cardId: id, now: NOW }),
    "InvalidParty",
  );
  m.cancel({ senderAgrees: true, recipientAgrees: true, cardId: id, now: NOW });
  assert.equal(m.getCard(id).status, "Cancelled");
  assert.equal(m.locked, 0n);
  // Sender: -100 create -100 top-up +100 refund. Merchant: -10 +55 +50 +5.
  assert.equal(m.balanceOf("sender"), 999_900n);
  assert.equal(m.balanceOf("merchant"), 1_000_100n);
});

test("invalid inputs rejected, nothing moves", () => {
  const m = setup();
  throwsCode(() => create(m, 0n), "InvalidAmount");
  throwsCode(() => create(m, 10n, NOW), "InvalidExpiry");
  throwsCode(() => create(m, 10n, NOW + MAX_DURATION_SECS + 1n), "ExpiryTooFar");
  throwsCode(
    () =>
      m.createCard({
        sender: "sender",
        recipient: "merchant",
        merchant: "merchant",
        amount: 10n,
        expiresAt: NOW + DAY,
        now: NOW,
      }),
    "InvalidParty",
  );
  const id = create(m, 60n);
  throwsCode(
    () => m.redeem({ recipient: "recipient", cardId: id, amount: 61n, now: NOW }),
    "InsufficientBalance",
  );
  throwsCode(() => m.addBonus({ merchant: "stranger", cardId: id, amount: 5n, now: NOW }), "InvalidParty");
  throwsCode(() => m.getCard(999), "NotFound");
  assert.equal(m.locked, 60n);
  assert.equal(m.cardCount(), 1);
});

test("fee-on-transfer token: cards credit only what arrived", () => {
  const m = setup({ feeBps: 100 }); // 1% inbound fee
  const id = create(m, 1000n);
  assert.equal(m.getCard(id).principalTotal, 990n);
  m.addBonus({ merchant: "merchant", cardId: id, amount: 100n, now: NOW });
  assert.equal(m.getCard(id).bonusTotal, 99n);
  const paid = m.redeem({ recipient: "recipient", cardId: id, amount: 990n, now: NOW });
  assert.equal(paid, 990n + 99n);
  assert.equal(m.locked, 0n);
});

test("conservation under a deterministic random workload", () => {
  const m = setup();
  m.fund("sender", 10_000_000n);
  m.fund("merchant", 10_000_000n);
  // Small LCG so the run is reproducible.
  let seed = 123456789;
  const rand = (n) => {
    seed = (seed * 1103515245 + 12345) % 2147483648;
    return seed % n;
  };
  const ids = [];
  let now = NOW;
  for (let step = 0; step < 600; step++) {
    const op = rand(6);
    try {
      if (op === 0 || ids.length === 0) {
        ids.push(create(m, BigInt(1 + rand(500)), now + BigInt(1 + rand(60)) * DAY));
      } else {
        const id = ids[rand(ids.length)];
        const card = m.getCard(id);
        if (op === 1) m.addBonus({ merchant: "merchant", cardId: id, amount: BigInt(1 + rand(50)), now });
        else if (op === 2) m.topUp({ sender: "sender", cardId: id, amount: BigInt(1 + rand(50)), now });
        else if (op === 3 && card.principalLeft > 0n)
          m.redeem({
            recipient: card.recipient,
            cardId: id,
            amount: BigInt(1 + rand(Number(card.principalLeft > 500n ? 500n : card.principalLeft))),
            now,
          });
        else if (op === 4) m.expireRefund({ cardId: id, now });
        else if (op === 5) now += BigInt(rand(3)) * DAY;
      }
    } catch (e) {
      // Rule rejections are expected (expired cards, closed cards, ...);
      // anything else is a bug.
      assert.ok(e instanceof GiftBackError, `unexpected error: ${e}`);
    }
    assert.equal(m.locked, m.expectedLocked(), `conservation broke at step ${step}`);
    assert.ok(m.locked >= 0n);
  }
  // Fast-forward past every expiry and sweep: everything returns home.
  now += 3n * 365n * DAY;
  for (const id of ids) {
    try {
      m.expireRefund({ cardId: id, now });
    } catch (e) {
      assert.equal(e.code, "CardNotActive");
    }
  }
  assert.equal(m.locked, 0n);
});

test("100% fee: NothingReceived keeps sender whole; absurd fees rejected", () => {
  // Regression 2026-12-18: #pull debited before the NothingReceived
  // check, so a 100%-fee token burned the sender's money in the model
  // (the contract reverts atomically). Negative fees minted principal.
  const m = setup({ feeBps: 10000 });
  throwsCode(() => create(m, 100n), "NothingReceived");
  assert.equal(m.balanceOf("sender"), 1_000_000n);
  assert.equal(m.locked, 0n);
  assert.equal(m.cardCount(), 0);
  throwsCode(() => new GiftBackModel({ feeBps: -1 }), "InvalidAmount");
  throwsCode(() => new GiftBackModel({ feeBps: 10001 }), "InvalidAmount");
  throwsCode(() => new GiftBackModel({ feeBps: 1.5 }), "InvalidAmount");
});

test("late bonus catches up at next redemption; regift role edges", () => {
  const m = setup();
  const id = create(m); // principal 100, no bonus yet
  // Redeem 90 before any bonus exists: merchant paid principal only.
  assert.equal(m.redeem({ recipient: "recipient", cardId: id, amount: 90n, now: NOW }), 90n);
  // Merchant adds bonus late; the cumulative target jumps to
  // floor(10 * 91 / 100) = 9 at the next 1-unit redemption, so the
  // recipient's spend releases 9 of the merchant's own bonus at once.
  m.addBonus({ merchant: "merchant", cardId: id, amount: 10n, now: NOW });
  assert.equal(m.redeem({ recipient: "recipient", cardId: id, amount: 1n, now: NOW }), 10n);
  assert.equal(m.getCard(id).bonusReleased, 9n);
  assert.equal(m.locked, m.expectedLocked());
  // Regifting back to the sender is allowed (their own money, no
  // arbitrage); regifting to the merchant is not.
  throwsCode(
    () => m.regift({ recipient: "recipient", cardId: id, newRecipient: "merchant", now: NOW }),
    "InvalidParty",
  );
  m.regift({ recipient: "recipient", cardId: id, newRecipient: "sender", now: NOW });
  assert.equal(m.redeem({ recipient: "sender", cardId: id, amount: 9n, now: NOW }), 10n);
  assert.equal(m.getCard(id).status, "Exhausted");
  assert.equal(m.locked, 0n);
});
