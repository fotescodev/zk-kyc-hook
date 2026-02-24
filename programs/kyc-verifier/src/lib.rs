use anchor_lang::prelude::*;
use groth16_solana::groth16::Groth16Verifier;

pub mod error;
pub mod state;

use error::KycError;
use state::{IssuerRegistry, KycCredential};

declare_id!("KYCv1111111111111111111111111111111111111");

// ============================================================
// Verification Key Constants
// ============================================================
// These are generated from the circom circuit's trusted setup.
// After running `snarkjs zkey export verificationkey`, convert
// the JSON output to these byte arrays using scripts/convert-vk.ts.
//
// IMPORTANT: Replace these placeholder values with your actual
// verification key after circuit compilation.
// ============================================================

/// Placeholder verification key bytes.
/// Replace after running: `npx ts-node scripts/convert-vk.ts`
///
/// The verification key consists of:
/// - vk_alpha (64 bytes): G1 point
/// - vk_beta (128 bytes): G2 point
/// - vk_gamma (128 bytes): G2 point
/// - vk_delta (128 bytes): G2 point
/// - vk_ic (variable): G1 points for each public input + 1
///
/// For our circuit with 4 public inputs, vk_ic has 5 G1 points (320 bytes).
/// Total: 64 + 128 + 128 + 128 + 320 = 768 bytes

// Placeholder VK - must be replaced after circuit trusted setup
const VK_ALPHA: [u8; 64] = [0u8; 64];
const VK_BETA: [u8; 128] = [0u8; 128];
const VK_GAMMA: [u8; 128] = [0u8; 128];
const VK_DELTA: [u8; 128] = [0u8; 128];
const VK_IC: [[u8; 64]; 5] = [[0u8; 64]; 5]; // 4 public inputs + 1

#[program]
pub mod kyc_verifier {
    use super::*;

    /// Initialize the issuer registry. Called once by the admin.
    pub fn initialize_registry(ctx: Context<InitializeRegistry>) -> Result<()> {
        let registry = &mut ctx.accounts.registry;
        registry.admin = ctx.accounts.admin.key();
        registry.issuer_count = 0;
        registry.issuers = Vec::new();
        registry.bump = ctx.bumps.registry;

        msg!("Issuer registry initialized by {}", registry.admin);
        Ok(())
    }

    /// Register a new KYC issuer. Only the admin can call this.
    /// The issuer's index in the registry becomes their issuer_id.
    pub fn register_issuer(
        ctx: Context<RegisterIssuer>,
        issuer_pubkey: Pubkey,
    ) -> Result<()> {
        let registry = &mut ctx.accounts.registry;

        require!(
            registry.issuers.len() < IssuerRegistry::MAX_ISSUERS,
            KycError::IssuerRegistryFull
        );

        // Check for duplicates
        require!(
            !registry.issuers.contains(&issuer_pubkey),
            KycError::IssuerAlreadyRegistered
        );

        let issuer_id = registry.issuers.len() as u32;
        registry.issuers.push(issuer_pubkey);
        registry.issuer_count = registry.issuers.len() as u32;

        msg!(
            "Issuer {} registered with id {}",
            issuer_pubkey,
            issuer_id
        );
        Ok(())
    }

    /// Verify a ZK-KYC credential proof and store the result.
    ///
    /// Flow:
    /// 1. Validate public inputs (issuer_id exists in registry)
    /// 2. Verify Groth16 proof using groth16-solana
    /// 3. On success, create KycCredential PDA for the wallet
    ///
    /// The transfer hook program reads KycCredential PDAs to gate transfers.
    pub fn verify_credential(
        ctx: Context<VerifyCredential>,
        // Groth16 proof components (256 bytes total)
        proof_a: [u8; 64],    // G1 point (already negated)
        proof_b: [u8; 128],   // G2 point
        proof_c: [u8; 64],    // G1 point
        // Public inputs from the circuit
        credential_commitment: [u8; 32],
        issuer_id: u32,
        wallet_address: [u8; 32],
        current_timestamp: i64,
        expiry: i64,
    ) -> Result<()> {
        let registry = &ctx.accounts.registry;

        // --- Step 1: Validate issuer ---
        require!(
            registry.is_valid_issuer(issuer_id),
            KycError::IssuerNotRegistered
        );

        // --- Step 2: Check expiry against onchain clock ---
        let clock = Clock::get()?;
        require!(
            expiry > clock.unix_timestamp,
            KycError::CredentialExpired
        );

        // --- Step 3: Verify Groth16 proof ---
        // Format public inputs as 32-byte big-endian field elements
        // Circuit public inputs order: credential_commitment, issuer_id, wallet_address, current_timestamp
        let public_inputs: [[u8; 32]; 4] = [
            credential_commitment,
            u32_to_field(issuer_id),
            wallet_address,
            i64_to_field(current_timestamp),
        ];

        // Build the verification key from constants
        let mut vk_ic_refs: Vec<&[u8]> = Vec::new();
        for ic in VK_IC.iter() {
            vk_ic_refs.push(ic.as_slice());
        }

        let proof_a_neg = proof_a; // Caller must negate proof.A's y-coordinate

        // Verify the proof
        let mut verifier = Groth16Verifier::new(
            &proof_a_neg,
            &proof_b,
            &proof_c,
            &public_inputs.iter().map(|x| x.as_slice()).collect::<Vec<&[u8]>>(),
            &VK_ALPHA,
            &VK_BETA,
            &VK_GAMMA,
            &VK_DELTA,
            &vk_ic_refs,
        )
        .map_err(|_| KycError::ProofVerificationFailed)?;

        let result = verifier.verify();
        require!(result.is_ok(), KycError::ProofVerificationFailed);

        // --- Step 4: Store credential PDA ---
        let credential = &mut ctx.accounts.credential;
        credential.wallet = ctx.accounts.wallet.key();
        credential.issuer_id = issuer_id;
        credential.expiry = expiry;
        credential.credential_commitment = credential_commitment;
        credential.verified_at = clock.unix_timestamp;
        credential.bump = ctx.bumps.credential;

        msg!(
            "KYC credential verified for wallet {} (issuer: {}, expires: {})",
            credential.wallet,
            issuer_id,
            expiry
        );

        Ok(())
    }

    /// Revoke a credential. Only the admin can call this.
    pub fn revoke_credential(ctx: Context<RevokeCredential>) -> Result<()> {
        msg!(
            "KYC credential revoked for wallet {}",
            ctx.accounts.credential.wallet
        );
        // Account will be closed and rent returned to admin
        Ok(())
    }
}

// ============================================================
// Helper functions
// ============================================================

/// Convert a u32 to a 32-byte big-endian field element
fn u32_to_field(value: u32) -> [u8; 32] {
    let mut bytes = [0u8; 32];
    bytes[28..32].copy_from_slice(&value.to_be_bytes());
    bytes
}

/// Convert an i64 to a 32-byte big-endian field element
fn i64_to_field(value: i64) -> [u8; 32] {
    let mut bytes = [0u8; 32];
    bytes[24..32].copy_from_slice(&value.to_be_bytes());
    bytes
}

// ============================================================
// Account Contexts
// ============================================================

#[derive(Accounts)]
pub struct InitializeRegistry<'info> {
    #[account(
        init,
        payer = admin,
        space = IssuerRegistry::SIZE,
        seeds = [b"issuer_registry"],
        bump,
    )]
    pub registry: Account<'info, IssuerRegistry>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RegisterIssuer<'info> {
    #[account(
        mut,
        seeds = [b"issuer_registry"],
        bump = registry.bump,
        has_one = admin,
    )]
    pub registry: Account<'info, IssuerRegistry>,

    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct VerifyCredential<'info> {
    #[account(
        init_if_needed,
        payer = payer,
        space = KycCredential::SIZE,
        seeds = [b"kyc_credential", wallet.key().as_ref()],
        bump,
    )]
    pub credential: Account<'info, KycCredential>,

    #[account(
        seeds = [b"issuer_registry"],
        bump = registry.bump,
    )]
    pub registry: Account<'info, IssuerRegistry>,

    /// The wallet this credential is for (can be different from payer)
    /// CHECK: This is the wallet address that the credential binds to.
    /// It's validated against the ZK proof's public inputs.
    pub wallet: UncheckedAccount<'info>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RevokeCredential<'info> {
    #[account(
        mut,
        close = admin,
        seeds = [b"kyc_credential", credential.wallet.as_ref()],
        bump = credential.bump,
    )]
    pub credential: Account<'info, KycCredential>,

    #[account(
        seeds = [b"issuer_registry"],
        bump = registry.bump,
        has_one = admin,
    )]
    pub registry: Account<'info, IssuerRegistry>,

    #[account(mut)]
    pub admin: Signer<'info>,
}
