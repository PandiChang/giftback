// GiftBack accounting model — a faithful, dependency-free mirror of the
// Soroban contract in contracts/giftback, for judges and reviewers who want
// to verify the money rules without a Rust toolchain.
//
// This is a MODEL, not chain execution: balances live in a Map, "signing"
// is passing the actor name, and time is an explicit `now` argument. The
// accounting rules, errors and rounding match the contract, with three
// model-only simplifications: there is no contract address, so the
// contract-as-party rejection has no counterpart; `cancel` takes two
// agreement booleans instead of two signatures; and `fund()` is a test
// harness for seeding wallet balances, not a contract function. The
// contract is the source of truth once deployed.
//
// Amounts are BigInt (stroops), so arithmetic is exact at any scale; the
// contract's i128 Overflow error therefore has no model counterpart.

export const MAX_DURATION_SECS = 2n * 365n * 24n * 60n * 60n;

export class GiftBackError extends Error {
  constructor(code) {
    super(code);
    this.code = code;
  }
}

function fail(code) {
  throw new GiftBackError(code);
}

const toBig = (v) => (typeof v === "bigint" ? v : BigInt(v));

export class GiftBackModel {
  /**
   * @param {{feeBps?: number}} opts feeBps simulates a fee-on-transfer
   *   token: that fraction of every inbound transfer never arrives, and
   *   cards are credited only with what actually arrived — exactly like
   *   the contract's balance-delta accounting.
   */
  constructor({ feeBps = 0 } = {}) {
    // A fee outside 0..10000 bps is not a token that exists: negative fees
    // minted principal from nothing, >100% made received negative
    // (probe 2026-12-18). Reject at construction.
    if (!Number.isSafeInteger(feeBps) || feeBps < 0 || feeBps > 10000) {
      fail("InvalidAmount");
    }
    this.feeBps = BigInt(feeBps);
    this.balances = new Map(); // account -> BigInt (external wallets)
    this.locked = 0n; // tokens held by the "contract"
    this.cards = new Map();
    this.nextId = 1;
  }

  fund(account, amount) {
    amount = toBig(amount);
    if (amount < 0n) fail("InvalidAmount"); // harness must not mint debt
    this.balances.set(account, this.balanceOf(account) + amount);
  }

  balanceOf(account) {
    return this.balances.get(account) ?? 0n;
  }

  #pull(from, amount) {
    amount = toBig(amount);
    if (this.balanceOf(from) < amount) fail("InsufficientBalance");
    const received = amount - (amount * this.feeBps) / 10000n;
    // Check before debiting: the contract's NothingReceived reverts the
    // whole transfer, so the model must not keep the sender's money on
    // this path (100% fee probe 2026-12-18: 100 vanished, locked stayed 0).
    if (received <= 0n) fail("NothingReceived");
    this.balances.set(from, this.balanceOf(from) - amount);
    this.locked += received;
    return received;
  }

  #pay(to, amount) {
    if (amount === 0n) return;
    if (this.locked < amount) fail("InsufficientBalance"); // never happens if rules hold
    this.locked -= amount;
    this.balances.set(to, this.balanceOf(to) + amount);
  }

  #load(id) {
    const card = this.cards.get(id);
    if (!card) fail("NotFound");
    return card;
  }

  #requireActiveUnexpired(card, now) {
    if (card.status !== "Active") fail("CardNotActive");
    if (toBig(now) >= card.expiresAt) fail("CardExpired");
  }

  createCard({ sender, recipient, merchant, amount, expiresAt, now }) {
    amount = toBig(amount);
    expiresAt = toBig(expiresAt);
    now = toBig(now);
    if (amount <= 0n) fail("InvalidAmount");
    if (recipient === merchant) fail("InvalidParty");
    if (expiresAt <= now) fail("InvalidExpiry");
    if (expiresAt - now > MAX_DURATION_SECS) fail("ExpiryTooFar");
    const received = this.#pull(sender, amount);
    const id = this.nextId++;
    this.cards.set(id, {
      id,
      sender,
      recipient,
      merchant,
      principalTotal: received,
      principalLeft: received,
      bonusTotal: 0n,
      bonusLeft: 0n,
      bonusReleased: 0n,
      redeemedPrincipal: 0n,
      createdAt: now,
      expiresAt,
      regiftCount: 0,
      status: "Active",
    });
    return id;
  }

  addBonus({ merchant, cardId, amount, now }) {
    amount = toBig(amount);
    if (amount <= 0n) fail("InvalidAmount");
    const card = this.#load(cardId);
    if (merchant !== card.merchant) fail("InvalidParty");
    this.#requireActiveUnexpired(card, now);
    const received = this.#pull(merchant, amount);
    card.bonusTotal += received;
    card.bonusLeft += received;
  }

  topUp({ sender, cardId, amount, now }) {
    amount = toBig(amount);
    if (amount <= 0n) fail("InvalidAmount");
    const card = this.#load(cardId);
    if (sender !== card.sender) fail("InvalidParty");
    this.#requireActiveUnexpired(card, now);
    const received = this.#pull(sender, amount);
    card.principalTotal += received;
    card.principalLeft += received;
  }

  /** Returns total paid to the merchant (principal + released bonus). */
  redeem({ recipient, cardId, amount, now }) {
    amount = toBig(amount);
    if (amount <= 0n) fail("InvalidAmount");
    const card = this.#load(cardId);
    if (recipient !== card.recipient) fail("InvalidParty");
    this.#requireActiveUnexpired(card, now);
    if (amount > card.principalLeft) fail("InsufficientBalance");

    card.principalLeft -= amount;
    card.redeemedPrincipal += amount;
    const target =
      card.principalLeft === 0n
        ? card.bonusTotal
        : (card.bonusTotal * card.redeemedPrincipal) / card.principalTotal;
    const bonusNow = target > card.bonusReleased ? target - card.bonusReleased : 0n;
    card.bonusReleased += bonusNow;
    card.bonusLeft -= bonusNow;
    if (card.principalLeft === 0n) card.status = "Exhausted";
    const total = amount + bonusNow;
    this.#pay(card.merchant, total);
    return total;
  }

  regift({ recipient, cardId, newRecipient, now }) {
    const card = this.#load(cardId);
    if (recipient !== card.recipient) fail("InvalidParty");
    this.#requireActiveUnexpired(card, now);
    if (newRecipient === card.merchant || newRecipient === card.recipient) {
      fail("InvalidParty");
    }
    card.recipient = newRecipient;
    card.regiftCount += 1;
  }

  /** Joint cancel: both sender and current recipient must agree. */
  cancel({ senderAgrees, recipientAgrees, cardId, now }) {
    const card = this.#load(cardId);
    if (!senderAgrees || !recipientAgrees) fail("InvalidParty");
    this.#requireActiveUnexpired(card, now);
    this.#close(card, "Cancelled");
  }

  /** Permissionless after expiry; money only returns to its owners. */
  expireRefund({ cardId, now }) {
    const card = this.#load(cardId);
    if (card.status !== "Active") fail("CardNotActive");
    if (toBig(now) < card.expiresAt) fail("NotYetExpired");
    this.#close(card, "ExpiredRefunded");
  }

  #close(card, status) {
    const toSender = card.principalLeft;
    const toMerchant = card.bonusLeft;
    card.principalLeft = 0n;
    card.bonusLeft = 0n;
    card.status = status;
    this.#pay(card.sender, toSender);
    this.#pay(card.merchant, toMerchant);
  }

  getCard(cardId) {
    return { ...this.#load(cardId) };
  }

  cardCount() {
    return this.nextId - 1;
  }

  /** Sum of everything the contract should be holding, per the cards. */
  expectedLocked() {
    let sum = 0n;
    for (const card of this.cards.values()) {
      sum += card.principalLeft + card.bonusLeft;
    }
    return sum;
  }
}
