#!/bin/bash
# ==============================================================
# Deploy ZK-KYC programs to Solana devnet
#
# Prerequisites:
#   - Rust + Solana CLI + Anchor installed
#   - Circuit setup completed (scripts/setup-circuit.sh)
#   - VK constants updated in kyc-verifier (scripts/convert-vk.ts)
#   - Solana keypair configured: solana-keygen new (if needed)
#   - Devnet SOL: solana airdrop 2 --url devnet
#
# Usage: bash scripts/deploy.sh
# ==============================================================

set -e

echo "=== Deploying ZK-KYC Programs to Devnet ==="
echo ""

# Check prerequisites
echo "[1/5] Checking prerequisites..."
command -v anchor >/dev/null 2>&1 || { echo "Anchor not installed. Run: cargo install --git https://github.com/coral-xyz/anchor anchor-cli --locked"; exit 1; }
command -v solana >/dev/null 2>&1 || { echo "Solana CLI not installed. Run: sh -c \"\$(curl -sSfL https://release.solana.com/v1.18.0/install)\""; exit 1; }

# Set cluster to devnet
echo "[2/5] Configuring for devnet..."
solana config set --url devnet

# Check balance
BALANCE=$(solana balance 2>/dev/null | awk '{print $1}')
echo "  Wallet balance: $BALANCE SOL"
if (( $(echo "$BALANCE < 1" | bc -l) )); then
  echo "  Requesting airdrop..."
  solana airdrop 2
fi

# Build programs
echo "[3/5] Building programs..."
anchor build

# Get program IDs from keypairs
echo "[4/5] Extracting program IDs..."
KYC_VERIFIER_ID=$(solana-keygen pubkey target/deploy/kyc_verifier-keypair.json 2>/dev/null || echo "not found")
TRANSFER_HOOK_ID=$(solana-keygen pubkey target/deploy/transfer_hook-keypair.json 2>/dev/null || echo "not found")

echo "  KYC Verifier: $KYC_VERIFIER_ID"
echo "  Transfer Hook: $TRANSFER_HOOK_ID"

echo ""
echo "IMPORTANT: Update these program IDs in:"
echo "  1. programs/kyc-verifier/src/lib.rs   → declare_id!()"
echo "  2. programs/transfer-hook/src/lib.rs  → declare_id!()"
echo "  3. client/src/client.ts               → KYC_VERIFIER_PROGRAM_ID"
echo "  4. client/src/setup.ts                → Both PROGRAM_IDs"
echo "  5. Anchor.toml                        → [programs.devnet]"
echo ""
read -p "Have you updated the program IDs? (y/n) " -n 1 -r
echo ""

if [[ $REPLY =~ ^[Yy]$ ]]; then
  # Rebuild with correct IDs
  echo "  Rebuilding with correct program IDs..."
  anchor build

  # Deploy
  echo "[5/5] Deploying to devnet..."
  anchor deploy --provider.cluster devnet

  echo ""
  echo "=== Deployment Complete ==="
  echo ""
  echo "KYC Verifier: $KYC_VERIFIER_ID"
  echo "Transfer Hook: $TRANSFER_HOOK_ID"
  echo ""
  echo "Next: Run the demo"
  echo "  cd client && npx ts-node src/client.ts"
else
  echo "  Skipping deployment. Update IDs and run again."
fi
