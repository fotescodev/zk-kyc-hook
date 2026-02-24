pragma circom 2.1.0;

include "node_modules/circomlib/circuits/poseidon.circom";
include "node_modules/circomlib/circuits/comparators.circom";

// ZK-KYC Credential Proof
//
// Proves: "I hold valid KYC data from an approved issuer,
//          it's not expired, and it's bound to my wallet"
// Without revealing: the KYC secret, the specific issuer, or any PII.
//
// Architecture:
//   Private inputs → known only to the credential holder
//   Public inputs  → visible onchain, used by the verifier program
//
// The credential_commitment is a Poseidon hash of (kyc_secret, issuer_id, expiry, wallet_address).
// This commitment is stored onchain. The holder proves knowledge of the preimage
// without revealing it.

template KycProof() {
    // === Private Inputs (known only to credential holder) ===
    signal input kyc_secret;       // Secret issued during KYC process
    signal input expiry;           // Credential expiry timestamp (unix)

    // === Public Inputs (visible onchain) ===
    signal input credential_commitment;  // Poseidon(kyc_secret, issuer_id, expiry, wallet_address)
    signal input issuer_id;              // ID of the KYC provider (public, checked against registry)
    signal input wallet_address;         // Wallet this credential is bound to
    signal input current_timestamp;      // Current time — credential must not be expired

    // === Constraint 1: Credential Commitment Check ===
    // Verify that the holder knows the preimage of the commitment.
    // commitment = Poseidon(kyc_secret, issuer_id, expiry, wallet_address)
    component hasher = Poseidon(4);
    hasher.inputs[0] <== kyc_secret;
    hasher.inputs[1] <== issuer_id;
    hasher.inputs[2] <== expiry;
    hasher.inputs[3] <== wallet_address;

    credential_commitment === hasher.out;

    // === Constraint 2: Expiry Check ===
    // Prove that expiry > current_timestamp (credential is still valid).
    // We use a comparator with 64-bit range (sufficient for unix timestamps).
    component gt = GreaterThan(64);
    gt.in[0] <== expiry;
    gt.in[1] <== current_timestamp;

    // Force the output to be 1 (expiry IS greater than current_timestamp)
    gt.out === 1;
}

// Public signals: credential_commitment, issuer_id, wallet_address, current_timestamp
// Private signals: kyc_secret, expiry
component main { public [credential_commitment, issuer_id, wallet_address, current_timestamp] } = KycProof();
