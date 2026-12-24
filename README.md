# GiftBack — gift cards that give back what's left

**Stellar Hacks: Full Orbit entry.** A Soroban contract that turns XLM or a
stablecoin into a gift card for one recipient at one merchant — and gives
back whatever is left.

## Judge in 2 minutes

1. **Feel it (30s, no wallet/toolchain):** clone or download this repo,
   then open [`demo.html`](demo.html) from your local copy in a browser
   (GitHub shows the file's source, it does not run it; GitHub Pages is
   not enabled yet, so there is no hosted demo URL to link). Try the
   one-click scenarios A (rounding 33/33/34 → bonus 3/3/4), B (partial
   spend → regift → expiry give-back) and C (joint cancel) — a local
   simulation of the exact accounting rules with a live conservation
   check, in whole demo units (not XLM). It signs nothing; the real
   thing is on testnet.
2. **Verify it on-chain (30s):** the testnet contract and every demo
   transaction are linked in the status box below.
3. **Run the tests (60s once dependencies are cached):** `cargo test`
   (10/10) and
   `node --test model/giftback.test.mjs scripts/test_demo.mjs` (12/12).
   The exact CI definition is published at
   [`docs/ci-workflow.yml`](docs/ci-workflow.yml); it is not yet
   activated on GitHub Actions (the pushing token lacks the
   `workflow` scope), so there is no CI badge — the suites above
   were last run locally on 2026-12-24: cargo 10/10, node 12/12.
4. **Check the market math:** [`docs/MERCHANT-ECONOMICS.md`](docs/MERCHANT-ECONOMICS.md)
   prices the promotion exactly (including the honest "no live merchants
   yet" status and what a pilot would need to prove).

> **Status (honest box):** contract + tests + accounting model are complete
> in this repo (`cargo test` 10/10, model tests 8/8, demo-core tests 4/4, Wasm builds with
> `stellar contract build`), and the contract is **deployed on Stellar
> testnet** with a full demo run on-chain (below). Nothing in this repo is
> a mock of the contract itself; `model/` is a labelled accounting mirror
> for reviewers without a Rust toolchain.
>
> **Testnet deployment (2026-12-23 21:13 UTC / 2026-12-24 CST):**
> - Contract ID: `CDLFMULX3GU7COJKSAFG5FRR3WMEO3YH3G54LTAVTDD4ZSCCZPZL4LBW`
>   ([explorer](https://stellar.expert/explorer/testnet/contract/CDLFMULX3GU7COJKSAFG5FRR3WMEO3YH3G54LTAVTDD4ZSCCZPZL4LBW))
> - Wasm hash: `e5a3c20c25014ab4ac031a679271122925daedeb688da7e0dc75ffd14896c326`
> - Upload tx: [`e57a65ba…5bd35`](https://stellar.expert/explorer/testnet/tx/e57a65bac31adc3c71848ef4d308466925223160919e65dca88af66c9855bd35)
> - Deploy tx: [`82b7fede…684c`](https://stellar.expert/explorer/testnet/tx/82b7fedea6ceff667f04de2d376d74504c263930114dfca934e2dad54a1f684c)
> - Demo card 1, in order — create 10 XLM
>   [`f6fea631…67e7b9`](https://stellar.expert/explorer/testnet/tx/f6fea631a89604888bf5dcd141e48abc5df4f361134a4e7ed40c94801067e7b9)
>   → merchant adds 1 XLM bonus
>   [`fa2c6d51…a3a3`](https://stellar.expert/explorer/testnet/tx/fa2c6d51f93c508a95a718b37807eacff5bde29bce7d360cb29e8928fd1ab5a3)
>   → recipient redeems 3.3 XLM (+0.33 XLM bonus to merchant)
>   [`a3cd9f27…dbda2`](https://stellar.expert/explorer/testnet/tx/a3cd9f27a596b239de1ed07866d98f1abfa576572838981cc3913f85e92dbda2)
>   → regift
>   [`04a3e531…8bdf`](https://stellar.expert/explorer/testnet/tx/04a3e5318f96dc461a2115f56f7aa05dd196c550ca9e7f207c00a5ac645c8bdf)
>   → new recipient redeems 1 XLM (+0.10 XLM bonus)
>   [`5c13b0ed…bb5`](https://stellar.expert/explorer/testnet/tx/5c13b0edce0a6511f875479f9c0a296192381ba994c76c09b182fb79d4f2abb5)
> - Demo card 2 expiry give-back (2 XLM principal → sender, 0.2 XLM bonus →
>   merchant): [`112b3a87…ae26`](https://stellar.expert/explorer/testnet/tx/112b3a8761f0af1a0afbc7d4b8a5b6a949a7763b14a9b2b39419bf25aeecae26)

## The problem

Gift cards are a huge, broken market. A large share of every card's value is
never spent — it expires, gets lost, or strands a few dollars nobody can
use. That unspent remainder ("breakage") quietly becomes profit for the
issuer, paid for by the person who bought the gift. Meanwhile merchants who
want to run a "buy 100, get 10 bonus" promotion have to trust an issuer's
ledger for both the principal and the bonus.

## Market: who hurts, who pays, why now

Gift cards are not a niche behaviour looking for a problem. US holiday
gift-card spending alone was expected to reach **$29.1 billion USD in
2025** (43% of holiday shoppers planned to gift gift cards; average
$171.32 USD per person) — [NRF/Prosper Insights, Nov 2025](https://nrf.com/media-center/press-releases/thanksgiving-weekend-expected-to-draw-largest-number-of-shoppers-on-record).
And the waste is measurable: **43% of US adults held at least one unused
gift card, voucher or store credit, averaging $244 USD per holder**
([Bankrate/YouGov survey, Aug 2024, n=2,373](https://www.bankrate.com/archive/gift-cards-survey/)).
That stranded value is exactly what conventional issuers book as breakage
and what GiftBack returns by construction.

**Wedge (first users, not "everyone"):** (1) crypto-native merchants
already taking XLM/USDC who want a verifiable "buy 100, get 10" promotion
without an issuer ledger; (2) employers/aid programs issuing restricted
value, where unspent budget returning to the program is an audit feature;
(3) small merchants who cannot front bonus money for cards that never
convert. Full worked math: [`docs/MERCHANT-ECONOMICS.md`](docs/MERCHANT-ECONOMICS.md).

**Why Stellar:** the card is a payment, not an investment — it needs cheap,
fast settlement in XLM or a stablecoin (SEP-41), and a sender who can lock
value for a named recipient/merchant without either side trusting a private
ledger. That is the design fit this contract is built for; no throughput or
fee benchmark is claimed here beyond the testnet run linked above.

**Alternatives, honestly:** a conventional issuer card keeps breakage and
asks both sides to trust its ledger; generic escrow holds money for one
condition but has no partial redemption, no second funder releasing
proportionally, no regift, and no dual give-back; a plain token transfer
gives the recipient unrestricted money (no merchant restriction, no bonus
match, no refund of the unspent part). GiftBack is the combination, and
each piece is load-bearing for the promotion economics.

**Business model status:** the contract charges **no protocol fee** and
there are **no live merchants yet** — both stated plainly so the claim can
be checked. A production version would have to earn from merchant tooling
(point-of-sale/SEP-7 QR flow, directory, reporting), not from breakage;
whether merchants pay for that is the pilot question. A pilot would need
to prove, with real numbers: redemption rate of bonus vs plain cards,
bonus cost per converted sale, and sender willingness to gift larger
amounts when the unspent part is refundable. Until then, no conversion or
revenue figure is claimed.

## How GiftBack fixes it

1. **Create.** The sender locks tokens (XLM via its Stellar Asset Contract,
   USDC, or any SEP-41 token) into the contract, naming one recipient, one
   merchant, and an expiry (up to two years).
2. **Bonus match.** The merchant can add a bonus to the card. The bonus is
   released to the merchant *in proportion to principal redeemed* — a
   promotion the merchant only pays for as real sales happen.
3. **Redeem in parts.** The recipient spends at the merchant in any number
   of partial redemptions; each one pays the merchant principal + the bonus
   share earned by that redemption.
4. **Regift.** The recipient can pass the card to someone else; balances and
   merchant stay the same.
5. **Give-back.** At expiry, anyone can trigger the refund: unspent
   principal returns to the sender, unreleased bonus returns to the
   merchant. Early cancellation is also possible when sender and recipient
   both sign. There is no breakage, and no admin who can touch the money.

### The accounting, exactly

Bonus release uses a cumulative target so rounding never drifts:

```
target     = floor(bonus_total * redeemed_principal / principal_total)
bonus_now  = max(0, target - bonus_released)      # never claws back
# when principal hits zero, target is forced to bonus_total (dust swept)
```

Example: principal 100, bonus 10, redemptions of 33 / 33 / 34 release bonus
3 / 3 / 4 — exactly 10 in total. Topping up the principal after a bonus was
added only *delays* further release (the target is monotonic); the full
bonus is still released once the enlarged principal is fully redeemed.

Cards are credited with what **actually arrived** (the contract measures
its token balance before/after each inbound transfer), so fee-on-transfer
or otherwise non-standard tokens cannot inflate a card's balance.

## How to run

Prerequisites: a current stable Rust (`rustup`; developed and tested
with cargo 1.100.1), Node 22+ (model + demo-core tests), Python 3
(the demo script reads `deployment.testnet.json` with it), and the
Stellar CLI 30.x for building/deploying (`stellar`).

```bash
# 1. Contract unit tests (no keys; the first run downloads the
#    soroban-sdk dependency from crates.io, later runs work offline)
cargo test

# 2. Accounting-model + browser-demo core tests (plain Node, BigInt-exact,
#    no dependencies to install)
node --test model/giftback.test.mjs scripts/test_demo.mjs

# 3. Build the contract Wasm
stellar contract build

# 4. Deploy a fresh copy to testnet and run the end-to-end demo
#    (creates/funds throwaway testnet identities via Friendbot, deploys a
#     NEW contract — it does not reuse the one linked above — writes
#     deployment.testnet.json, then walks a card through
#     create -> bonus -> partial redeem -> regift -> expiry give-back;
#     the demo waits out a ~10-minute short expiry, so allow ~11 minutes)
bash scripts/deploy_testnet.sh
bash scripts/demo_testnet.sh
```

No environment variables or secrets are needed for steps 1–2. Both
scripts hard-refuse any network other than exactly `testnet` and use
throwaway testnet identities generated by the Stellar CLI; never point
them at mainnet keys. `deployment.testnet.json` and the demo log are
git-ignored local outputs, not repo files.

## Contract interface

| Function | Who signs | What it does |
|---|---|---|
| `create_card(sender, recipient, merchant, token, amount, expires_at) -> u64` | sender | Fund a new card; returns its id |
| `add_bonus(merchant, card_id, amount)` | merchant | Add a bonus match |
| `top_up(sender, card_id, amount)` | sender | Add principal |
| `redeem(recipient, card_id, amount) -> i128` | recipient | Spend; merchant is paid principal + earned bonus; returns total |
| `regift(recipient, card_id, new_recipient)` | recipient | Pass the card on |
| `cancel(card_id)` | sender **and** recipient | Early close; leftovers refunded both ways |
| `expire_refund(card_id)` | anyone (after expiry) | Give-back: principal to sender, bonus to merchant |
| `get_card(card_id) -> Card` / `card_count() -> u64` | — | Read-only views |

(Signatures above omit the leading `env: Env` argument and the
`Result<_, Error>` wrapper every function returns; see
`contracts/giftback/src/lib.rs` for the exact types.)

States: `Active -> Exhausted | ExpiredRefunded | Cancelled`. Terminal
states reject every further action, so a card can never settle twice.

```mermaid
stateDiagram-v2
    [*] --> Active: create_card (sender funds principal)
    Active --> Active: add_bonus / top_up / redeem (partial) / regift
    Active --> Exhausted: redeem drains principal (bonus dust swept)
    Active --> Cancelled: cancel (sender + recipient both sign)
    Active --> ExpiredRefunded: expire_refund (anyone, after expiry)
    Exhausted --> [*]
    Cancelled --> [*]
    ExpiredRefunded --> [*]
```

Why this is not generic escrow: two funders (sender principal, merchant
bonus), partial redemptions to a named merchant, bonus releasing
*proportionally to principal spent*, regifting, and permissionless expiry
settlement refunding both funders — removing any piece breaks the
promotion economics in `docs/MERCHANT-ECONOMICS.md`.

## Security notes & limitations

- **No admin, no pause, no protocol fee.** The deployer cannot move any
  card's funds. Every party action checks `require_auth` and that the
  signer matches the party recorded on the card (`cancel` requires both
  sender and recipient); `expire_refund` is deliberately permissionless
  and the read-only views need no auth.
- **Time boundary is exact:** redeem/regift/top-up/bonus/cancel require
  `now < expires_at`; `expire_refund` requires `now >= expires_at`.
- **Checked arithmetic everywhere;** the bonus formula uses a
  divide-first decomposition so intermediate products stay far from the
  `i128` ceiling, and overflow returns an error instead of wrapping.
- **Merchant trustline:** for issued assets (e.g. USDC) the merchant needs
  a trustline or redemption transfers fail and revert atomically (funds are
  never lost). XLM's SAC needs no trustline; the demo uses XLM.
- **Token choice is the sender's:** the contract is permissionless and does
  not whitelist tokens. Recipients/merchants should verify the token
  contract address on the card before relying on it.
- **Storage rent:** card entries extend their TTL on every write
  (~58 days at 5s/ledger, well under the 2-year max card life). A card
  left untouched longer than that may be archived; anyone can restore
  the entry (a separate restore transaction, rent paid by the restorer)
  and then continue, including triggering the expiry give-back —
  archiving never destroys funds, but the refund is not one-click for a
  long-dormant card.
- **Party addresses:** the contract rejects itself as sender/recipient/
  merchant/token, but it cannot detect every unspendable address. In
  particular, never name the token's own contract address as merchant or
  recipient: payouts sent there cannot be signed for and would lock.
- Not audited. This is hackathon software; do not put mainnet money in it
  without an audit.

## Repo layout

```
contracts/giftback/   Soroban contract (Rust, soroban-sdk 30.0.0) + tests
model/                dependency-free JS mirror of the accounting rules + tests
demo.html             single-file interactive accounting demo (offline, no wallet;
                      open it from a local clone — GitHub only shows its source)
index.html + .nojekyll  static-hosting prep (redirects to demo.html);
                      GitHub Pages is not enabled yet, so no hosted URL is linked
docs/                 MERCHANT-ECONOMICS.md (worked promotion math + honest
                      status) and ci-workflow.yml (CI definition, not yet
                      activated on GitHub Actions — see Judge step 3)
scripts/              testnet deploy + end-to-end demo (Stellar CLI), demo tests
VIDEO-SCRIPT.md       90-second demo video script (EN narration + 中文对照)
VIDEO-CAPTIONS.srt    timed EN captions matching the script (13 cues, 0.5–89.5s)
AGENTS.md             build/test/deploy commands and invariants for reviewers
LICENSE               MIT
```

## Roadmap

- SEP-7 / QR deep links so a card can be gifted as a scannable code.
- Merchant directory + point-of-sale redeem flow (recipient signs a
  pre-built redeem transaction presented by the merchant).
- Multi-merchant cards and category-restricted cards (e.g. groceries only)
  for aid and employee-benefit programs — same give-back accounting.

## License

MIT — see [`LICENSE`](LICENSE).
