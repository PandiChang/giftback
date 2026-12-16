# AGENTS.md — GiftBack reviewer guide

## Build & test (no network keys needed)

```bash
cargo test                              # Soroban contract unit tests
node --test model/giftback.test.mjs     # accounting-model tests (Node 22+)
stellar contract build                  # Wasm build (Stellar CLI 30.x)
```

## Deploy & demo (testnet only)

```bash
bash scripts/deploy_testnet.sh   # writes deployment.testnet.json
bash scripts/demo_testnet.sh     # create -> bonus -> redeem -> regift -> expire_refund
```

Scripts generate throwaway testnet identities via the Stellar CLI and fund
them with Friendbot. Never run them with mainnet identities.

## Invariants to verify

1. Conservation: contract token balance always equals the sum over all
   cards of `principal_left + bonus_left`.
2. Bonus: cumulative released bonus equals
   `floor(bonus_total * redeemed_principal / principal_total)`, except it
   never decreases after a top-up and equals `bonus_total` exactly when the
   card is exhausted.
3. Terminal states (`Exhausted`, `ExpiredRefunded`, `Cancelled`) reject
   every mutating call; a card settles at most once.
4. Time boundary: spending actions require `now < expires_at`;
   `expire_refund` requires `now >= expires_at`.
5. Cards credit only tokens that actually arrived (balance-delta), so
   fee-on-transfer tokens cannot inflate balances.
6. No admin/pause/fee functions exist; `expire_refund` is permissionless
   but can only refund the recorded sender and merchant.

## Where things live

- Contract: `contracts/giftback/src/lib.rs`, tests in `src/test.rs`
- Model mirror: `model/giftback.mjs` (labelled model, not chain execution)
- Deployment record (after running the script): `deployment.testnet.json`
