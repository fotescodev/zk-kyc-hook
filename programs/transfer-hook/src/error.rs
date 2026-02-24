use anchor_lang::prelude::*;

#[error_code]
pub enum TransferHookError {
    #[msg("Recipient does not have a valid KYC credential")]
    RecipientNotVerified,

    #[msg("Recipient's KYC credential has expired")]
    CredentialExpired,

    #[msg("Sender does not have a valid KYC credential")]
    SenderNotVerified,

    #[msg("Sender's KYC credential has expired")]
    SenderCredentialExpired,
}
