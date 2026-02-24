#!/bin/bash
# ==============================================================
# ZK-KYC Circuit Setup Script
#
# Compiles the circom circuit and runs the Groth16 trusted setup.
# Generates: WASM, R1CS, proving key (zkey), verification key.
#
# Prerequisites:
#   - circom: npm install -g circom  (or cargo install circom)
#   - snarkjs: npm install -g snarkjs
#   - Node.js 18+
#
# Usage: bash scripts/setup-circuit.sh
# ==============================================================

set -e

CIRCUIT_DIR="circuits"
BUILD_DIR="$CIRCUIT_DIR/build"

echo "=== ZK-KYC Circuit Setup ==="
echo ""

# Step 0: Install circomlib dependencies
echo "[0/6] Installing circomlib..."
cd "$CIRCUIT_DIR"
npm install
cd ..

# Step 1: Create build directory
echo "[1/6] Creating build directory..."
mkdir -p "$BUILD_DIR"

# Step 2: Compile the circuit
echo "[2/6] Compiling circom circuit..."
circom "$CIRCUIT_DIR/kyc_proof.circom" \
  --r1cs \
  --wasm \
  --sym \
  -l "$CIRCUIT_DIR/node_modules" \
  -o "$BUILD_DIR"

echo "  Constraints: $(snarkjs r1cs info "$BUILD_DIR/kyc_proof.r1cs" 2>&1 | grep 'Constraints' || echo 'check manually')"

# Step 3: Download Powers of Tau (use pre-existing ceremony for testing)
echo "[3/6] Downloading Powers of Tau..."
PTAU_FILE="$BUILD_DIR/powersOfTau28_hez_final_14.ptau"
if [ ! -f "$PTAU_FILE" ]; then
  # Use Hermez ceremony (trusted, widely used)
  # tau_14 supports up to 16384 constraints — plenty for our circuit
  curl -L -o "$PTAU_FILE" \
    "https://storage.googleapis.com/zkevm/ptau/powersOfTau28_hez_final_14.ptau"
fi

# Step 4: Generate the proving key (zkey)
echo "[4/6] Generating proving key (Phase 2 setup)..."
snarkjs groth16 setup \
  "$BUILD_DIR/kyc_proof.r1cs" \
  "$PTAU_FILE" \
  "$BUILD_DIR/kyc_proof_0000.zkey"

# Contribute to the ceremony (for testing, use random entropy)
echo "test_entropy_not_for_production" | snarkjs zkey contribute \
  "$BUILD_DIR/kyc_proof_0000.zkey" \
  "$BUILD_DIR/kyc_proof_final.zkey" \
  --name="zk-kyc-hook-test" \
  -v

# Step 5: Export verification key
echo "[5/6] Exporting verification key..."
snarkjs zkey export verificationkey \
  "$BUILD_DIR/kyc_proof_final.zkey" \
  "$BUILD_DIR/verification_key.json"

# Step 6: Generate a test proof to validate everything works
echo "[6/6] Generating test proof..."
cat > "$BUILD_DIR/test_input.json" << 'EOF'
{
  "kyc_secret": "12345678901234567890",
  "expiry": "1800000000",
  "credential_commitment": "0",
  "issuer_id": "1",
  "wallet_address": "9876543210",
  "current_timestamp": "1700000000"
}
EOF

echo ""
echo "NOTE: Test proof generation requires computing the correct"
echo "Poseidon hash for credential_commitment. Use the prover.ts"
echo "script for proper proof generation:"
echo ""
echo "  npx ts-node client/src/prover.ts"
echo ""
echo "=== Circuit Setup Complete ==="
echo ""
echo "Artifacts:"
echo "  WASM:      $BUILD_DIR/kyc_proof_js/kyc_proof.wasm"
echo "  R1CS:      $BUILD_DIR/kyc_proof.r1cs"
echo "  Zkey:      $BUILD_DIR/kyc_proof_final.zkey"
echo "  VK:        $BUILD_DIR/verification_key.json"
echo ""
echo "Next: Run scripts/convert-vk.ts to generate Rust constants"
echo "      for the KYC verifier program."
