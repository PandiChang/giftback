# GiftBack — gift cards that give back what's left

**Stellar Hacks: Full Orbit entry.** A Soroban contract that turns XLM or a
stablecoin into a gift card for one recipient at one merchant — and gives
back whatever is left.


**The 33/33/34 story:** three friends split a 100-unit gift card; naive
rounding loses a unit (33+33+33=99). GiftBack's largest-remainder split
gives 33/33/34 and the promotion bonus 3/3/4 — every unit accounted,
conservation-checked on-chain and in the demo (scenario A).

## Judge in 2 minutes

1. **Feel it (30s, no wallet/toolchain):** open the hosted demo at
   https://pandichang.github.io/giftback/ (GitHub Pages, redirects to
   demo.html), or clone this repo and open [`demo.html`](demo.html)
   locally. Watch the 90-second testnet demo video:
   https://youtu.be/MVzB5a7mt5k (unlisted; locally generated slides +
   synthetic narration, disclosed in the video description). Try the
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
   CI runs on GitHub Actions (`.github/workflows/ci.yml`): cargo and
   node suites green — see the Actions tab for the latest run.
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
(3) small merchants who cannot afford to *lose* bonus money on cards
that never convert (the bonus is still funded into the contract up
front and locked until redemption, expiry or cancel — what they avoid
is paying it out on sales that never happen, not the lockup itself).
Full worked math: [`docs/MERCHANT-ECONOMICS.md`](docs/MERCHANT-ECONOMICS.md).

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

**Promotion sensitivity (arithmetic, not pilot data):** principal 100,
bonus 10. Merchant promotion cost tracks redeemed principal at the
bonus rate — cumulative target `floor(bonus_total × redeemed /
principal_total)`, so integer rounding can lag the exact rate by
under one unit mid-card (redeeming 33 releases 3, not 3.3) and the
remainder is swept on full redemption; a later top-up enlarges
`principal_total` and pauses further release without clawing any
back. Unspent value returns instead of stranding:

| Redemption | Merchant receives (gross) | Sender gets back | Unreleased bonus back to merchant | Merchant promo cost |
|---|---|---|---|---|
| 0% | 0 | 100 | 10 | 0 |
| 30% | 33 | 70 | 7 | 3 |
| 60% | 66 | 40 | 4 | 6 |
| 80% | 88 | 20 | 2 | 8 |
| 100% | 110 | 0 | 0 | 10 |

"Merchant receives" is gross: at 100% the 110 includes the merchant's
own 10 bonus coming back, so net principal received is the same 100 as
a conventional card — the difference is the promo cost is paid only
against real sales (6 at 60% redemption, 0 at 0%), not extra revenue.

The honest trade-off: a merchant also gives up breakage income and
prepaid float. Large chains that profit from those are therefore *not*
the wedge; the wedge is merchants who never see breakage and currently
pay for promotions upfront — crypto-native shops, employers, and aid
programs. Symmetrically, the sender's expected stranded loss on a
conventional card grows with face value, so the give-back matters most
for larger and bulk-issued cards, and least for small cards where wallet
friction dominates.

**Addressable wedge, bottom-up (labelled assumptions, not a TAM claim):**
the $29.1 billion USD figure above is the size of the problem, not
GiftBack's market. Illustrative scenarios — merchants × cards/month ×
face value: a 10-merchant pilot at 50 cards of $50.00 USD is
$300,000.00 USD/year of principal flow; 50 merchants at 100 × $50.00 USD
is $3,000,000.00 USD/year; 200 at 100 × $75.00 USD is
$18,000,000.00 USD/year; 1,000 at 200 × $50.00 USD is
$120,000,000.00 USD/year. If merchant tooling ever charged 0.5% of flow,
those scenarios imply $15,000.00 / $90,000.00 / $600,000.00 USD/year at
the last three scales — pure sensitivity arithmetic with **zero
willingness-to-pay evidence**; a pilot should be free in exchange for
data. Stellar retail-merchant density and recipient wallet penetration
are the real bottlenecks, which is why the wedge order above starts
where recipients already have, or can be bulk-issued, wallets.

**Competitive position, including the weak spot:** conventional issuers
keep breakage and own distribution; crypto gift-card resellers sell
conventional codes (the code still expires worthless) and own the brand
catalogue; generic escrow has no partial redemption, proportional second
funder, regift, or dual give-back. GiftBack occupies only the
"merchant issues its own card, bonus paid per real sale, unspent value
auto-returns" cell — and currently has **no distribution** (no merchant
directory, no point-of-sale/SEP-7 flow yet), stated plainly as its
weakest point.

**Validation status and plan (no real signal yet):** as of this writing
GiftBack has **zero live merchants, zero users, zero pilot interviews,
and zero willingness-to-pay evidence** — every merchant/user number
above is labelled arithmetic, not validation. The validation plan is:
interview 5 merchants across the wedge segments (recording refusals and
their reasons as signal), run a 1-merchant / 10-card pilot measuring
redemption, regift, and expiry-refund rates against the sensitivity
table, and probe tooling pricing only after a free pilot. If no
interviewed merchant will pilot because breakage is their profit source,
the wedge shifts to employer/aid issuance or the project stays an
open-source tool. This submission claims "pilot-ready plus a validation
plan", nothing more.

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
   merchant stay the same. Regifting back to the sender is allowed (only
   the merchant, the current recipient and the contract itself are
   rejected) — the sender then holds the spending right, and joint
   cancel needs only that one signer. Regifting to the token
   contract's own address is not rejected either — nobody can sign
   for it, so the spending right is frozen until expiry (principal
   then returns to the sender); never regift to the token address.
5. **Give-back.** At expiry, anyone can trigger the refund (the caller
   pays the transaction fee; there is no keeper bounty, so in practice
   the sender or merchant submits it): unspent principal returns to
   the sender, unreleased bonus returns to the merchant. Early cancellation is also possible when sender and recipient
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
Timing matters the other way too: a bonus added *after* partial redemption
is not released on the spot for sales already made — the catch-up share is
paid only at the next redemption, and if no further redemption happens
before expiry or cancellation, that catch-up share returns to the merchant
unreleased despite the earlier sales.

Cards are credited with what **actually arrived** (the contract measures
its token balance before/after each inbound transfer), so fee-on-transfer
or otherwise non-standard tokens cannot inflate a card's balance. That
protection is inbound only: outbound payouts (redemption to the merchant,
refunds to sender/merchant) debit the card by the full gross amount and
are not balance-delta measured, so with a fee-on-transfer token the
payee may receive less than the gross amount the accounting and events
report — the tables above assume a no-fee token such as XLM/USDC.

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
  and the read-only views need no auth. There is also no upgrade
  function: a bug found after deployment cannot be patched in place,
  existing cards stay under the deployed code until they settle or
  expire (up to two years) and cannot be migrated, so a fix means a
  new deployment for new cards only.
- **Time boundary is exact:** redeem/regift/top-up/bonus/cancel require
  `now < expires_at`; `expire_refund` requires `now >= expires_at`.
  `expires_at` is fixed at creation — no function extends or renews
  it, and top-ups/bonuses do not move it, so funding a card minutes
  before expiry buys almost no spending window. A mistakenly short
  expiry cannot be repaired in place: the only early exit is joint
  cancel (sender + current recipient both sign) and recreating the
  card, otherwise the card simply refunds at expiry.
- **Checked arithmetic everywhere;** the bonus formula uses a
  divide-first decomposition so intermediate products stay far from the
  `i128` ceiling, and overflow returns an error instead of wrapping.
- **Merchant trustline:** for issued assets (e.g. USDC) the merchant needs
  a trustline or redemption transfers fail and revert atomically (funds are
  never lost). XLM's SAC needs no trustline; the demo uses XLM.
- **Refund trustlines:** the same applies in reverse — if the sender (or
  merchant, for unreleased bonus) removes their trustline for an issued
  asset after funding, `expire_refund`/`cancel` transfers revert
  atomically and the card stays Active until the trustline is restored;
  the refund is delayed, never redirected or lost.
- **Token choice is the sender's:** the contract is permissionless and does
  not whitelist tokens. Recipients/merchants should verify the token
  contract address on the card before relying on it. "No admin" describes
  this contract only: for issued assets the token issuer keeps its own
  controls — with authorization-revocable assets it can deauthorize
  (freeze) a trustline, including this contract's, blocking payouts, and
  with clawback-enabled assets it can claw tokens back out of the
  contract. GiftBack cannot override the issuer; the no-breakage
  guarantee holds only while the chosen token's issuer does not exercise
  those controls (native XLM has no issuer and is unaffected).
- **Storage rent:** card entries extend their TTL on every write
  (~58 days at 5s/ledger, well under the 2-year max card life). A card
  left untouched longer than that may be archived; anyone can restore
  the entry (a separate restore transaction, rent paid by the restorer)
  and then continue, including triggering the expiry give-back —
  archiving never destroys funds, but the refund is not one-click for a
  long-dormant card.
- **Party addresses:** the contract rejects itself as sender/recipient/
  merchant/token and rejects recipient == merchant, but it deliberately
  allows sender == recipient (a self-gift; joint cancel then needs only
  that one signer) and sender == merchant (the merchant funding its own
  card; redemption volume from such cards is not evidence of real
  sales). It cannot detect every unspendable address. In
  particular, never name the token's own contract address as merchant or
  recipient: payouts sent there cannot be signed for and would lock.
- **Merchant consent and sale confirmation are off-chain:** naming a
  merchant at creation needs no merchant signature, and redemption
  needs only the recipient's signature — the merchant does not
  co-sign or confirm that goods changed hands, and there is no
  dispute or chargeback path. A card can therefore be created naming
  a merchant who never agreed to take it, and a recipient and
  merchant acting together can drain principal plus bonus without a
  real sale; the contract enforces the money rules, not the sale.
  The merchant also cannot exit early: unreleased bonus stays locked
  until redemption releases it, joint cancel (sender + recipient —
  the merchant is not a cancel party) returns it, or expiry refunds
  it, which can be up to two years after creation.
- **No card privacy:** card ids are sequential from 1 and
  `get_card`/`card_count` need no auth, so anyone can enumerate every
  card's sender, recipient, merchant, token, balances, expiry and status.
  A card id is not a secret and this design must not be sold as private.
- **No minimum amount:** `create_card`/`add_bonus`/`top_up` accept any
  positive amount, down to 1 stroop, and naming a merchant needs no
  merchant signature (above), so anyone can mint dust cards naming any
  merchant and pollute the sequential id space an indexer or merchant
  directory would scan; amount and party filtering is an off-chain
  indexing job, the contract does not rate-limit card creation.
- **No minimum lifetime:** `create_card` only requires
  `now < expires_at <= now + 2 years`, so a card expiring one
  second after creation is valid and the recipient may get no
  usable spending window at all; the contract sends no expiry
  warning to recipient or merchant, and a bonus added to a
  near-expiry card can be locked and then refunded unreleased
  before any sale can happen. Checking `expires_at` (via
  `get_card`) before relying on or funding a card, and warning
  the recipient off-chain, is the parties' job.
- **No key-loss recovery:** there is no guardian, rotation or
  reissue path. If the recipient loses their key, nobody can redeem,
  regift or joint-cancel, so the card is frozen until expiry refunds
  principal to the sender and unreleased bonus to the merchant. If
  the sender loses their key, top-ups and joint cancel are blocked
  (redemption, regifting and expiry refund still work, but the
  refund lands at the lost sender address). If the merchant loses
  their key, they cannot add a bonus, yet redemptions and any expiry
  bonus refund still pay the recorded merchant address.
- **Settlement is all-or-nothing:** there is no partial cancel,
  partial recall or card split. `cancel` closes the whole card
  (all unspent principal to the sender, all unreleased bonus to
  the merchant), the sender cannot claw back just part of the
  balance, one card cannot be divided among several recipients
  or merchants, and the recipient has no cash-out — principal
  can only be spent at the named merchant via `redeem`, passed
  on via `regift`, or returned by joint cancel/expiry. Anyone
  needing partial refunds or cash redemption needs a different
  instrument, not this contract.
- **Sender, merchant and token are immutable:** only the recipient
  can change (via `regift`). `add_bonus` and `top_up` always pull
  the card's recorded token, so a bonus cannot be paid in a
  different asset or in points, and there is no way to redirect
  redemptions or refunds if the merchant rotates wallets or closes,
  or to move the card to a healthier token if the chosen one loses
  its peg or liquidity. The only early migration is joint cancel
  (sender + current recipient, before expiry) and recreating the
  card; otherwise the recorded parties and token stand until expiry.
- **Regifting needs no acceptance:** `regift` is signed only by the
  current recipient — the new recipient does not sign, accept or
  confirm control of the address, and neither sender nor merchant
  consents or is notified on-chain. There is no regift count limit
  (only the `u32` counter and expiry bound it), so a card can be
  passed on repeatedly; but a regift to a mistyped or unwilling
  address cannot be undone by the sender — only that new recipient
  can regift it back, otherwise it waits for joint cancel (which
  then needs that recipient) or expiry. Verify the new address
  off-chain before regifting.
- **No balance or bonus-ratio cap:** neither `create_card`/`top_up`
  nor `add_bonus` caps the amount or the bonus-to-principal ratio
  (checked `i128` overflow is the only ceiling), so a bonus can
  dwarf the principal it matches and a merchant can lock far more
  than the card will ever release before expiry. The contract does
  not enforce the economics in `docs/MERCHANT-ECONOMICS.md`; sizing
  principal and bonus sanely is the parties' job.
- **No minimum redemption:** `redeem` accepts any positive amount down
  to 1 stroop and the merchant cannot set a minimum ticket or
  denomination, so a recipient can split one card into many dust
  redemptions (each a separate signed transaction, with floor-rounded
  bonus possibly releasing 0 on the smallest ones until the cumulative
  target catches up). POS integration must aggregate or absorb that
  transaction and reconciliation overhead off-chain; the contract does
  not rate-limit redemptions.
- **No per-party card index:** the only views are `get_card(card_id)`
  and `card_count()` — there is no list-by-sender, recipient or
  merchant, and no pagination or batch read. A wallet or POS that does
  not already know a card id must scan ids `1..=card_count` (or index
  the `CardCreated`/`Regifted` events) and filter off-chain, and dust
  cards (above) make that scan longer; "find my cards" is an indexing
  service the deployer must run, not a contract query.
- Not audited. This is hackathon software; do not put mainnet money in it
  without an audit.

## Repo layout

```
contracts/giftback/   Soroban contract (Rust, soroban-sdk 30.0.0) + tests
model/                dependency-free JS mirror of the accounting rules + tests
demo.html             single-file interactive accounting demo (offline, no wallet;
                      open it from a local clone — GitHub only shows its source)
index.html + .nojekyll  GitHub Pages entry (redirects to demo.html);
                      hosted at https://pandichang.github.io/giftback/
docs/                 MERCHANT-ECONOMICS.md (worked promotion math + honest
                      status)
scripts/              testnet deploy + end-to-end demo (Stellar CLI), demo tests
VIDEO-SCRIPT.md       90-second demo video script (EN narration + 中文对照);
                      published cut: https://youtu.be/MVzB5a7mt5k
                      (unlisted, synthetic narration disclosed)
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
