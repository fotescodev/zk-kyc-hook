use anchor_lang::prelude::*;

/// A verified KYC credential stored as a PDA.
/// Seeds: [b"kyc_credential", wallet.key().as_ref()]
///
/// Created after successful Groth16 proof verification.
/// The transfer hook reads this account to gate token transfers.
#[account]
#[derive(Debug)]
pub struct KycCredential {
    /// The wallet this credential belongs to
    pub wallet: Pubkey,

    /// Issuer ID (index into the issuer registry)
    pub issuer_id: u32,

    /// Credential expiry (unix timestamp)
    pub expiry: i64,

    /// The Poseidon hash commitment from the ZK proof
    /// Poseidon(kyc_secret, issuer_id, expiry, wallet_address)
    pub credential_commitment: [u8; 32],

    /// When this credential was verified onchain
    pub verified_at: i64,

    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl KycCredential {
    /// Account size: 8 (discriminator) + 32 + 4 + 8 + 32 + 8 + 1 = 93
    pub const SIZE: usize = 8 + 32 + 4 + 8 + 32 + 8 + 1;

    pub fn is_valid(&self, current_timestamp: i64) -> bool {
        self.expiry > current_timestamp
    }
}

/// Registry of approved KYC issuers.
/// Seeds: [b"issuer_registry"]
///
/// Only the admin can add/remove issuers.
/// The verifier checks that the issuer_id in the proof
/// corresponds to a registered issuer.
#[account]
#[derive(Debug)]
pub struct IssuerRegistry {
    /// Admin who can manage this registry
    pub admin: Pubkey,

    /// Number of registered issuers
    pub issuer_count: u32,

    /// Approved issuer public keys (max 64)
    /// Index in this array = issuer_id used in proofs
    pub issuers: Vec<Pubkey>,

    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl IssuerRegistry {
    pub const MAX_ISSUERS: usize = 64;
    /// Account size: 8 + 32 + 4 + 4 + (32 * 64) + 1 = 2097
    pub const SIZE: usize = 8 + 32 + 4 + 4 + (32 * Self::MAX_ISSUERS) + 1;

    pub fn is_valid_issuer(&self, issuer_id: u32) -> bool {
        (issuer_id as usize) < self.issuers.len()
    }
}
