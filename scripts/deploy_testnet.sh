#!/usr/bin/env bash
# =============================================================================
# deploy_testnet.sh — Build and deploy SplitShorty contracts to Stellar Testnet
#
# Prerequisites:
#   - stellar-cli >= 22 installed (https://github.com/stellar/stellar-cli)
#   - Rust + cargo + wasm32-unknown-unknown target installed
#   - DEPLOYER_SECRET env var set to a funded Testnet secret key
#     (fund via https://laboratory.stellar.org/#account-creator?network=test)
#
# Usage:
#   chmod +x scripts/deploy_testnet.sh
#   DEPLOYER_SECRET=S... ./scripts/deploy_testnet.sh
# =============================================================================

set -euo pipefail

NETWORK="testnet"
RPC_URL="https://soroban-testnet.stellar.org"
NETWORK_PASSPHRASE="Test SDF Network ; September 2015"
WASM_PATH="target/wasm32-unknown-unknown/release/splitshorty_contracts.wasm"

# ── 1. Build the contract ─────────────────────────────────────────────────────
echo "▸ Building contract (release, wasm32)..."
stellar contract build

# Confirm the WASM exists
if [[ ! -f "$WASM_PATH" ]]; then
  echo "ERROR: WASM not found at $WASM_PATH"
  exit 1
fi
echo "  ✓ WASM built: $WASM_PATH ($(du -sh "$WASM_PATH" | cut -f1))"

# ── 2. Configure deployer identity ───────────────────────────────────────────
if [[ -z "${DEPLOYER_SECRET:-}" ]]; then
  echo "ERROR: DEPLOYER_SECRET environment variable is not set."
  echo "  Set it to a Testnet-funded Stellar secret key."
  exit 1
fi

stellar keys add deployer --secret-key "$DEPLOYER_SECRET" --overwrite 2>/dev/null || true
DEPLOYER_ADDRESS=$(stellar keys address deployer)
echo "▸ Deployer: $DEPLOYER_ADDRESS"

# ── 3. Upload the WASM to Testnet ─────────────────────────────────────────────
echo "▸ Uploading WASM to Testnet..."
WASM_HASH=$(stellar contract upload \
  --wasm "$WASM_PATH" \
  --source deployer \
  --network "$NETWORK" \
  --rpc-url "$RPC_URL" \
  --network-passphrase "$NETWORK_PASSPHRASE")
echo "  ✓ WASM hash: $WASM_HASH"

# ── 4. Deploy the contract ────────────────────────────────────────────────────
echo "▸ Deploying contract to Testnet..."
CONTRACT_ID=$(stellar contract deploy \
  --wasm-hash "$WASM_HASH" \
  --source deployer \
  --network "$NETWORK" \
  --rpc-url "$RPC_URL" \
  --network-passphrase "$NETWORK_PASSPHRASE")
echo "  ✓ Contract ID: $CONTRACT_ID"

# ── 5. Persist contract ID for reference ─────────────────────────────────────
mkdir -p deployments
cat > deployments/testnet.json <<EOF
{
  "network": "testnet",
  "rpc_url": "${RPC_URL}",
  "contract_id": "${CONTRACT_ID}",
  "wasm_hash": "${WASM_HASH}",
  "deployer": "${DEPLOYER_ADDRESS}",
  "deployed_at": "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
}
EOF
echo "  ✓ Deployment saved to deployments/testnet.json"

echo ""
echo "════════════════════════════════════════════════════════"
echo "  SplitShorty deployed to Stellar Testnet"
echo "  Contract ID : $CONTRACT_ID"
echo "  Explorer    : https://testnet.steexp.com/contract/$CONTRACT_ID"
echo "════════════════════════════════════════════════════════"
