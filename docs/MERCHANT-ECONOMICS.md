# Merchant economics — why a shop would run GiftBack

Honest status first: GiftBack has **no live merchants or users yet**. This
page is the worked arithmetic a merchant would check before piloting, with
every assumption stated, so the market claim is falsifiable instead of
hand-waved. All figures are illustrative units (read them as USD or XLM).

## The promotion, priced exactly

A merchant offers "buy a 100 gift card, we add 10 bonus". Three worlds:

| Outcome (recipient redeems…) | Conventional issuer card | GiftBack |
|---|---|---|
| all 100 | merchant eventually receives 100 principal; the 10 bonus is a ledger promise the issuer may or may not honour on schedule | merchant receives 100 + 10 = 110, paid per redemption as sales happen |
| 60 of 100, then expiry | 40 unspent principal ("breakage") typically stays with the issuer; sender loses 40, merchant may never see the sale or the bonus accounting | sender gets 40 back; merchant keeps 60 principal + 6 released bonus, gets 4 unreleased bonus back; nobody profits from the unspent 40 |
| 0 of 100 | issuer keeps 100 breakage | sender gets 100 back, merchant gets 10 bonus back; bonus paid out is 0 (the 10 was locked in the contract until expiry, and transaction fees are not counted here) |

Read the GiftBack column gross, the conventional column net: at
100% redemption the merchant receives 110 but funded the 10 bonus
itself, so its net is the same 100 principal as the conventional
card — the difference is not extra revenue, it is that the 10
promotion cost is paid out only against real sales (6 at 60%
redemption, 0 at 0%): the bonus is funded into the contract up
front, but the unreleased part is locked there and returns
automatically rather than being spent on sales that never happen.

The merchant's bonus cost is therefore **pay-for-performance by
construction**: cumulative bonus released targets
`floor(bonus_total × redeemed_principal / principal_total)` (never
clawed back if a top-up enlarges `principal_total`; rounding dust is
swept when principal is fully redeemed), so a 10% bonus on a card
that only converts 60% costs 6, not 10 — and the
unreleased 4 returns when anyone submits `expire_refund` after
expiry (the caller pays the transaction fee; there is no keeper
bounty, so in practice the sender or merchant triggers it) — no
refund request, no issuer reconciliation, and no trust in a
private ledger. The sender, in turn, can
gift a larger card without fearing the stranded-balance loss, which is the
demand-side reason card sizes can grow.

## Who this is for first (wedge, not "everyone")

1. **Crypto-native merchants already accepting XLM/USDC** — no new payment
   rail, one contract call at point of sale, bonus budget locked on-chain
   where customers can verify it exists.
2. **Employers / aid programs issuing restricted-value cards** — expiry
   give-back returns unspent budget to the program instead of an issuer,
   which is an audit-friendly property conventional cards cannot offer.
3. **Small merchants who cannot afford an issuer's breakage economics** —
   bonus is only ever *paid out* against real sales. It is still funded
   into the contract up front and locked until redemption, expiry or
   cancel, so the saving is never losing bonus on cards that never
   convert — not avoiding the lockup (or its opportunity cost) itself.

## What would have to be true (and is not claimed yet)

- A point-of-sale flow where the recipient signs a pre-built `redeem`
  transaction (SEP-7 / QR deep link) — roadmap, not built.
- Merchant discovery (directory) and stablecoin trustline onboarding.
- Real pilot data: conversion rate of bonus cards vs plain cards. Until a
  pilot exists, any conversion uplift number would be invented, so none is
  claimed here.

## Why this is not just "escrow with a new name"

Generic escrow holds money until a condition; GiftBack's primitive is the
combination that gift cards actually need and escrow templates do not have:
partial redemptions against a named merchant, a second funder (the
merchant) whose money releases **proportionally to the first funder's
principal being spent**, regifting without changing the merchant, joint
early cancel, and permissionless expiry settlement that refunds **both**
funders their unspent shares. Removing any one of those breaks the
promotion economics above; together they make breakage structurally
impossible rather than policy-dependent.
