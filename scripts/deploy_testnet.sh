#!/usr/bin/env bash
# Deploy GiftBack to Stellar testnet.
# Requires: Stellar CLI 30.x (`stellar`) and Rust with the wasm32v1-none
# target (stellar contract build handles the target). Testnet only —
# identities generated here are throwaway and funded by Friendbot.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v stellar >/dev/null || { echo "stellar CLI not found: https://developers.stellar.org/docs/tools/cli"; exit 1; }

NETWORK="${NETWORK:-testnet}"
DEPLOYER="${DEPLOYER:-giftback-deployer}"

if ! stellar keys address "$DEPLOYER" >/dev/null 2>&1; then
  echo "Generating throwaway testnet identity: $DEPLOYER"
  stellar keys generate "$DEPLOYER" --network "$NETWORK" --fund
fi

echo "Building contract Wasm..."
stellar contract build
WASM="target/wasm32v1-none/release/giftback.wasm"
[ -f "$WASM" ] || { echo "Wasm not found at $WASM"; exit 1; }

echo "Deploying to $NETWORK..."
CONTRACT_ID="$(stellar contract deploy --wasm "$WASM" --source "$DEPLOYER" --network "$NETWORK")"
echo "Contract ID: $CONTRACT_ID"

cat > deployment.testnet.json <<EOF
{
  "network": "$NETWORK",
  "contract_id": "$CONTRACT_ID",
  "deployer_identity": "$DEPLOYER",
  "wasm": "$WASM"
}
EOF
echo "Wrote deployment.testnet.json"
echo "Next: bash scripts/demo_testnet.sh"
