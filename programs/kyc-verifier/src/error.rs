use anchor_lang::prelude::*;

#[error_code]
pub enum KycError {
    #[msg("ZK proof verification failed")]
    ProofVerificationFailed,

    #[msg("Issuer is not registered in the approved registry")]
    IssuerNotRegistered,

    #[msg("Credential has expired")]
    CredentialExpired,

    #[msg("Issuer registry is full (max 64 issuers)")]
    IssuerRegistryFull,

    #[msg("Issuer already registered")]
    IssuerAlreadyRegistered,

    #[msg("Invalid public inputs length")]
    InvalidPublicInputs,
}
