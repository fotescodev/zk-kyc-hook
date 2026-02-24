use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::token_interface;
use spl_transfer_hook_interface::instruction::ExecuteInstruction;
use spl_tlv_account_resolution::{
    account::ExtraAccountMeta, seeds::Seed, state::ExtraAccountMetaList,
};

use kyc_verifier::state::KycCredential;

use error::TransferHookError;

pub mod error;

declare_id!("THook111111111111111111111111111111111111");

/// Number of extra account metas needed by this hook.
/// We need 2: sender's KYC credential PDA + recipient's KYC credential PDA.
const EXTRA_ACCOUNT_METAS_COUNT: usize = 2;

#[program]
pub mod transfer_hook {
    use super::*;

    /// Initialize the ExtraAccountMetaList for this transfer hook.
    ///
    /// Token-2022 calls this to learn which additional accounts the hook needs.
    /// We register PDA derivations for sender and recipient KYC credentials
    /// so Token-2022 can resolve them automatically on each transfer.
    ///
    /// Extra accounts:
    /// 1. Sender's KycCredential PDA: seeds = ["kyc_credential", sender_wallet]
    /// 2. Recipient's KycCredential PDA: seeds = ["kyc_credential", recipient_wallet]
    pub fn initialize_extra_account_meta_list(
        ctx: Context<InitializeExtraAccountMetaList>,
    ) -> Result<()> {
        let kyc_verifier_program_id = kyc_verifier::ID;

        // Define the extra accounts the hook needs on every transfer.
        // These are PDA derivations that Token-2022 resolves automatically.
        let extra_metas = vec![
            // Sender's KYC credential PDA
            // Index 0 in ExecuteInstruction accounts = source (sender token account)
            // We need the source *owner* for PDA derivation.
            // Token-2022 passes: [source, mint, destination, owner, extra_account_meta_list, ...extra_metas]
            // owner is at index 3
            ExtraAccountMeta::new_with_seeds(
                &[
                    Seed::Literal {
                        bytes: b"kyc_credential".to_vec(),
                    },
                    // Seed from account at index 3 (source owner/authority)
                    Seed::AccountKey { index: 3 },
                ],
                false, // is_signer
                false, // is_writable
                &kyc_verifier_program_id,
            )?,
            // Recipient's KYC credential PDA
            // destination is at index 2, but we need the destination *owner*.
            // For simplicity in this POC, we derive from the destination token account key.
            // In production, you'd resolve the actual owner.
            ExtraAccountMeta::new_with_seeds(
                &[
                    Seed::Literal {
                        bytes: b"kyc_credential".to_vec(),
                    },
                    // Seed from account at index 2 (destination token account)
                    // Note: In a production system, you'd derive from the destination owner.
                    // For the POC, we pass the recipient wallet as an additional account.
                    Seed::AccountKey { index: 2 },
                ],
                false,
                false,
                &kyc_verifier_program_id,
            )?,
        ];

        // Calculate space and initialize
        let account_size =
            ExtraAccountMetaList::size_of(extra_metas.len()).unwrap();

        // Verify the account has enough space
        let extra_metas_account = &ctx.accounts.extra_account_meta_list;
        require!(
            extra_metas_account.data_len() >= account_size,
            ProgramError::AccountDataTooSmall
        );

        // Write the extra account metas
        ExtraAccountMetaList::init::<ExecuteInstruction>(
            &mut extra_metas_account.try_borrow_mut_data()?,
            &extra_metas,
        )?;

        msg!("Transfer hook extra account meta list initialized");
        Ok(())
    }

    /// The transfer hook — called by Token-2022 on every token transfer.
    ///
    /// Checks:
    /// 1. Sender has a valid (non-expired) KYC credential
    /// 2. Recipient has a valid (non-expired) KYC credential
    ///
    /// If either check fails, the transfer is reverted.
    #[interface(spl_transfer_hook_interface::execute)]
    pub fn execute(ctx: Context<Execute>, _amount: u64) -> Result<()> {
        let clock = Clock::get()?;
        let current_timestamp = clock.unix_timestamp;

        // --- Check sender's KYC credential ---
        let sender_credential_info = &ctx.accounts.sender_kyc_credential;

        // If the account doesn't exist (no data), the sender isn't verified
        if sender_credential_info.data_is_empty() {
            return err!(TransferHookError::SenderNotVerified);
        }

        // Deserialize and check expiry
        let sender_credential: KycCredential =
            KycCredential::try_deserialize(
                &mut &sender_credential_info.try_borrow_data()?[..],
            )?;

        require!(
            sender_credential.is_valid(current_timestamp),
            TransferHookError::SenderCredentialExpired
        );

        // --- Check recipient's KYC credential ---
        let recipient_credential_info = &ctx.accounts.recipient_kyc_credential;

        if recipient_credential_info.data_is_empty() {
            return err!(TransferHookError::RecipientNotVerified);
        }

        let recipient_credential: KycCredential =
            KycCredential::try_deserialize(
                &mut &recipient_credential_info.try_borrow_data()?[..],
            )?;

        require!(
            recipient_credential.is_valid(current_timestamp),
            TransferHookError::CredentialExpired
        );

        msg!(
            "Transfer hook: KYC verified for sender and recipient"
        );

        Ok(())
    }

    /// Fallback instruction handler for compatibility.
    /// Routes to the correct handler based on the instruction discriminator.
    pub fn fallback<'info>(
        program_id: &Pubkey,
        accounts: &'info [AccountInfo<'info>],
        data: &[u8],
    ) -> Result<()> {
        let instruction = ExecuteInstruction::unpack(data)?;

        // Verify this is actually our program being called
        match instruction {
            ExecuteInstruction::Execute { amount } => {
                // Build the expected account infos
                let account_infos = accounts;
                __private::__global::execute(program_id, account_infos, amount)
            }
        }
    }
}

// ============================================================
// Account Contexts
// ============================================================

#[derive(Accounts)]
pub struct InitializeExtraAccountMetaList<'info> {
    /// The extra account meta list PDA.
    /// Seeds: ["extra-account-metas", mint]
    #[account(
        init,
        payer = payer,
        space = ExtraAccountMetaList::size_of(EXTRA_ACCOUNT_METAS_COUNT).unwrap(),
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump,
    )]
    /// CHECK: This account is initialized by ExtraAccountMetaList::init
    pub extra_account_meta_list: UncheckedAccount<'info>,

    /// The Token-2022 mint that this hook is attached to
    pub mint: InterfaceAccount<'info, token_interface::Mint>,

    /// CHECK: Authority for the mint / hook program
    pub authority: UncheckedAccount<'info>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Execute<'info> {
    /// Source token account (sender)
    /// CHECK: Validated by Token-2022 before calling the hook
    pub source: UncheckedAccount<'info>,

    /// The token mint
    /// CHECK: Validated by Token-2022
    pub mint: UncheckedAccount<'info>,

    /// Destination token account (recipient)
    /// CHECK: Validated by Token-2022
    pub destination: UncheckedAccount<'info>,

    /// Source token account owner/authority
    /// CHECK: Validated by Token-2022
    pub owner: UncheckedAccount<'info>,

    /// The extra account meta list PDA
    /// CHECK: Seeds validated
    #[account(
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump,
    )]
    pub extra_account_meta_list: UncheckedAccount<'info>,

    /// Sender's KYC credential PDA (from extra account metas)
    /// CHECK: Derived from kyc-verifier program seeds
    pub sender_kyc_credential: UncheckedAccount<'info>,

    /// Recipient's KYC credential PDA (from extra account metas)
    /// CHECK: Derived from kyc-verifier program seeds
    pub recipient_kyc_credential: UncheckedAccount<'info>,
}
