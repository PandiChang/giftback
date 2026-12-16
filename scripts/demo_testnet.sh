#!/usr/bin/env bash
# End-to-end GiftBack demo on Stellar testnet.
# Walks one card through: create -> merchant bonus -> partial redeem ->
# regift -> redeem by the new recipient, and a second short-lived card
# through expiry give-back. Takes ~2 minutes (waits for the short expiry).
# Requires deployment.testnet.json from scripts/deploy_testnet.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v stellar >/dev/null || { echo "stellar CLI not found"; exit 1; }
[ -f deployment.testnet.json ] || { echo "Run scripts/deploy_testnet.sh first"; exit 1; }

NETWORK="${NETWORK:-testnet}"
CONTRACT_ID="$(python3 -c 'import json;print(json.load(open("deployment.testnet.json"))["contract_id"])')"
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

invoke() { # invoke <source-identity> <function> [args...]
  local source="$1"; shift
  stellar contract invoke --id "$CONTRACT_ID" --source "$source" --network "$NETWORK" -- "$@"
}

NOW="$(date +%s)"
EXPIRY=$((NOW + 30 * 24 * 3600))          # 30 days
SHORT_EXPIRY=$((NOW + 100))               # ~100 seconds, for the give-back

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

echo "== second card with ~100s expiry, to show the give-back =="
invoke giftback-sender create_card \
  --sender "$SENDER_ADDR" --recipient "$RECIPIENT_ADDR" --merchant "$MERCHANT_ADDR" \
  --token "$XLM_SAC" --amount 20000000 --expires_at "$SHORT_EXPIRY"
SHORT_ID="$(invoke giftback-sender card_count | tr -d '"')"
invoke giftback-merchant add_bonus --merchant "$MERCHANT_ADDR" --card_id "$SHORT_ID" --amount 2000000
invoke giftback-recipient redeem --recipient "$RECIPIENT_ADDR" --card_id "$SHORT_ID" --amount 5000000

echo "Waiting for expiry of card $SHORT_ID..."
while [ "$(date +%s)" -lt "$SHORT_EXPIRY" ]; do sleep 5; done
sleep 6 # let a ledger close past the expiry timestamp

echo "== anyone triggers expire_refund: unspent principal -> sender, unreleased bonus -> merchant =="
invoke giftback-friend expire_refund --card_id "$SHORT_ID"
invoke giftback-sender get_card --card_id "$SHORT_ID"

echo "Demo complete. Contract: $CONTRACT_ID"
