#!/usr/bin/env bash
# End-to-end GiftBack demo on Stellar testnet.
# Walks one card through: create -> merchant bonus -> partial redeem ->
# regift -> redeem by the new recipient, and a second short-lived card
# through expiry give-back. Takes ~11 minutes (waits out the ~10-minute
# short expiry; the ledger clock can run ahead of the local clock).
# Requires deployment.testnet.json from scripts/deploy_testnet.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

# Hard network guard: this script must never touch mainnet. Any NETWORK
# value other than exactly "testnet" aborts before any identity is created,
# funded, or used to sign, and the deployment record must also say testnet.
NETWORK="${NETWORK:-testnet}"
if [ "$NETWORK" != "testnet" ]; then
  echo "Refusing to run: NETWORK must be exactly 'testnet' (got '$NETWORK')." >&2
  exit 1
fi

command -v stellar >/dev/null || { echo "stellar CLI not found"; exit 1; }
[ -f deployment.testnet.json ] || { echo "Run scripts/deploy_testnet.sh first"; exit 1; }

DEPLOYED_NETWORK="$(python3 -c 'import json;print(json.load(open("deployment.testnet.json")).get("network",""))')"
if [ "$DEPLOYED_NETWORK" != "testnet" ]; then
  echo "Refusing to run: deployment.testnet.json network must be 'testnet' (got '$DEPLOYED_NETWORK')." >&2
  exit 1
fi
CONTRACT_ID="$(python3 -c 'import json;print(json.load(open("deployment.testnet.json"))["contract_id"])')"
echo "Network: $NETWORK (hard-checked, deployment record agrees)"
# Native XLM Stellar Asset Contract on this network (no trustline needed).
XLM_SAC="$(stellar contract id asset --asset native --network "$NETWORK")"
echo "Contract: $CONTRACT_ID"
echo "XLM SAC:  $XLM_SAC"

ensure_identity() {
  local name="$1"
  if ! stellar keys address "$name" >/dev/null 2>&1; then
    stellar keys generate "$name" --network "$NETWORK" --fund >/dev/null
  fi
  stellar keys address "$name"
}

SENDER_ADDR="$(ensure_identity giftback-sender)"
RECIPIENT_ADDR="$(ensure_identity giftback-recipient)"
MERCHANT_ADDR="$(ensure_identity giftback-merchant)"
FRIEND_ADDR="$(ensure_identity giftback-friend)"
echo "sender=$SENDER_ADDR recipient=$RECIPIENT_ADDR merchant=$MERCHANT_ADDR friend=$FRIEND_ADDR"

# Every invocation's full output (including any transaction hash the CLI
# prints) is appended to a timestamped log so demo evidence survives the
# terminal and can be copied into the submission.
DEMO_LOG="demo-testnet-$(date +%Y%m%d-%H%M%S).log"
echo "Demo log: $DEMO_LOG"
invoke() { # invoke <source-identity> <function> [args...]
  local source="$1"; shift
  echo ">> invoke $source $*" >> "$DEMO_LOG"
  stellar contract invoke --id "$CONTRACT_ID" --source "$source" --network "$NETWORK" -- "$@" | tee -a "$DEMO_LOG"
}

NOW="$(date +%s)"
EXPIRY=$((NOW + 30 * 24 * 3600))          # 30 days
SHORT_EXPIRY=$((NOW + 600))               # ~10 min: ledger clock can run ahead of local clock

echo "== create card: 10 XLM (100000000 stroops) sender -> recipient @ merchant =="
invoke giftback-sender create_card \
  --sender "$SENDER_ADDR" --recipient "$RECIPIENT_ADDR" --merchant "$MERCHANT_ADDR" \
  --token "$XLM_SAC" --amount 100000000 --expires_at "$EXPIRY"
CARD_ID="$(invoke giftback-sender card_count | tr -d '"')"
echo "card_id=$CARD_ID"

echo "== merchant adds 1 XLM bonus match =="
invoke giftback-merchant add_bonus --merchant "$MERCHANT_ADDR" --card_id "$CARD_ID" --amount 10000000

echo "== recipient redeems 3.3 XLM (merchant also earns 0.33 XLM of bonus) =="
invoke giftback-recipient redeem --recipient "$RECIPIENT_ADDR" --card_id "$CARD_ID" --amount 33000000

echo "== recipient regifts the card to a friend =="
invoke giftback-recipient regift --recipient "$RECIPIENT_ADDR" --card_id "$CARD_ID" --new_recipient "$FRIEND_ADDR"

echo "== friend redeems 1 XLM =="
invoke giftback-friend redeem --recipient "$FRIEND_ADDR" --card_id "$CARD_ID" --amount 10000000

echo "== card state =="
invoke giftback-sender get_card --card_id "$CARD_ID"

echo "== second card with ~10min expiry, to show the give-back =="
invoke giftback-sender create_card \
  --sender "$SENDER_ADDR" --recipient "$RECIPIENT_ADDR" --merchant "$MERCHANT_ADDR" \
  --token "$XLM_SAC" --amount 20000000 --expires_at "$SHORT_EXPIRY"
SHORT_ID="$(invoke giftback-sender card_count | tr -d '"')"
invoke giftback-merchant add_bonus --merchant "$MERCHANT_ADDR" --card_id "$SHORT_ID" --amount 2000000
# Note: on a fresh run this redeem succeeds, so the give-back below
# returns 1.5 XLM principal / 0.15 XLM bonus. (In the recorded 2026-12-24
# run the redeem hit CardExpired, so that tx returned the full 2 / 0.2.)
invoke giftback-recipient redeem --recipient "$RECIPIENT_ADDR" --card_id "$SHORT_ID" --amount 5000000

echo "Waiting for expiry of card $SHORT_ID..."
while [ "$(date +%s)" -lt "$SHORT_EXPIRY" ]; do sleep 5; done
sleep 6 # let a ledger close past the expiry timestamp

echo "== anyone triggers expire_refund: unspent principal -> sender, unreleased bonus -> merchant =="
invoke giftback-friend expire_refund --card_id "$SHORT_ID"
invoke giftback-sender get_card --card_id "$SHORT_ID"

echo "Demo complete. Contract: $CONTRACT_ID"
echo "Full invocation output saved to $DEMO_LOG"
