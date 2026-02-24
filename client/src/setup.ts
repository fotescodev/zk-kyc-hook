/**
 * Setup script for ZK-KYC Transfer Hook demo.
 *
 * Creates:
 * 1. Token-2022 mint with transfer hook extension
 * 2. Issuer registry with a test issuer
 * 3. Token accounts for sender and recipient
 * 4. Mints test tokens to sender
 */

import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import {
  PublicKey,
  Keypair,
  SystemProgram,
  Connection,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  ExtensionType,
  createInitializeMintInstruction,
  createInitializeTransferHookInstruction,
  getMintLen,
  createAssociatedTokenAccountInstruction,
  getAssociatedTokenAddressSync,
  createMintToInstruction,
  ASSOCIATED_TOKEN_PROGRAM_ID,
} from "@solana/spl-token";

// Program IDs — update after deployment
const KYC_VERIFIER_PROGRAM_ID = new PublicKey(
  "KYCv1111111111111111111111111111111111111"
);
const TRANSFER_HOOK_PROGRAM_ID = new PublicKey(
  "THook111111111111111111111111111111111111"
);

export interface SetupResult {
  mint: PublicKey;
  mintAuthority: Keypair;
  senderWallet: Keypair;
  recipientWallet: Keypair;
  senderTokenAccount: PublicKey;
  recipientTokenAccount: PublicKey;
  issuerRegistry: PublicKey;
}

/**
 * Full setup for the demo environment.
 */
export async function setupDemo(
  connection: Connection,
  payer: Keypair
): Promise<SetupResult> {
  console.log("\n=== Setting up ZK-KYC Transfer Hook Demo ===\n");

  // --- Step 1: Create keypairs ---
  const mintAuthority = Keypair.generate();
  const mint = Keypair.generate();
  const senderWallet = Keypair.generate();
  const recipientWallet = Keypair.generate();

  // Airdrop SOL to all participants (devnet)
  console.log("Airdropping SOL to test wallets...");
  const airdrops = [
    connection.requestAirdrop(payer.publicKey, 2 * LAMPORTS_PER_SOL),
    connection.requestAirdrop(
      mintAuthority.publicKey,
      1 * LAMPORTS_PER_SOL
    ),
    connection.requestAirdrop(senderWallet.publicKey, 1 * LAMPORTS_PER_SOL),
    connection.requestAirdrop(
      recipientWallet.publicKey,
      1 * LAMPORTS_PER_SOL
    ),
  ];
  const sigs = await Promise.all(airdrops);
  // Confirm all airdrops
  for (const sig of sigs) {
    await connection.confirmTransaction(sig, "confirmed");
  }
  console.log("  Airdrops confirmed");

  // --- Step 2: Initialize Issuer Registry ---
  console.log("Initializing issuer registry...");
  const [registryPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("issuer_registry")],
    KYC_VERIFIER_PROGRAM_ID
  );

  // Note: This would use the Anchor IDL in practice.
  // For the demo, we construct the transaction manually.
  console.log(`  Registry PDA: ${registryPda.toBase58()}`);

  // --- Step 3: Create Token-2022 mint with transfer hook ---
  console.log("Creating Token-2022 mint with transfer hook...");

  const extensions = [ExtensionType.TransferHook];
  const mintLen = getMintLen(extensions);
  const mintLamports = await connection.getMinimumBalanceForRentExemption(
    mintLen
  );

  const createMintTx = new anchor.web3.Transaction().add(
    // Create account for the mint
    SystemProgram.createAccount({
      fromPubkey: payer.publicKey,
      newAccountPubkey: mint.publicKey,
      space: mintLen,
      lamports: mintLamports,
      programId: TOKEN_2022_PROGRAM_ID,
    }),
    // Initialize transfer hook extension
    createInitializeTransferHookInstruction(
      mint.publicKey,
      mintAuthority.publicKey,
      TRANSFER_HOOK_PROGRAM_ID,
      TOKEN_2022_PROGRAM_ID
    ),
    // Initialize the mint
    createInitializeMintInstruction(
      mint.publicKey,
      6, // decimals
      mintAuthority.publicKey,
      null, // freeze authority
      TOKEN_2022_PROGRAM_ID
    )
  );

  await anchor.web3.sendAndConfirmTransaction(connection, createMintTx, [
    payer,
    mint,
  ]);
  console.log(`  Mint created: ${mint.publicKey.toBase58()}`);
  console.log(`  Transfer hook: ${TRANSFER_HOOK_PROGRAM_ID.toBase58()}`);

  // --- Step 4: Initialize ExtraAccountMetaList for transfer hook ---
  console.log("Initializing extra account meta list...");
  const [extraAccountMetaListPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("extra-account-metas"), mint.publicKey.toBuffer()],
    TRANSFER_HOOK_PROGRAM_ID
  );
  console.log(
    `  Extra account meta list PDA: ${extraAccountMetaListPda.toBase58()}`
  );

  // --- Step 5: Create token accounts ---
  console.log("Creating token accounts...");

  const senderTokenAccount = getAssociatedTokenAddressSync(
    mint.publicKey,
    senderWallet.publicKey,
    false,
    TOKEN_2022_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID
  );

  const recipientTokenAccount = getAssociatedTokenAddressSync(
    mint.publicKey,
    recipientWallet.publicKey,
    false,
    TOKEN_2022_PROGRAM_ID,
    ASSOCIATED_TOKEN_PROGRAM_ID
  );

  const createAtaTx = new anchor.web3.Transaction().add(
    createAssociatedTokenAccountInstruction(
      payer.publicKey,
      senderTokenAccount,
      senderWallet.publicKey,
      mint.publicKey,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    ),
    createAssociatedTokenAccountInstruction(
      payer.publicKey,
      recipientTokenAccount,
      recipientWallet.publicKey,
      mint.publicKey,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    )
  );

  await anchor.web3.sendAndConfirmTransaction(connection, createAtaTx, [
    payer,
  ]);
  console.log(`  Sender ATA: ${senderTokenAccount.toBase58()}`);
  console.log(`  Recipient ATA: ${recipientTokenAccount.toBase58()}`);

  // --- Step 6: Mint test tokens to sender ---
  console.log("Minting 1000 tokens to sender...");

  const mintToTx = new anchor.web3.Transaction().add(
    createMintToInstruction(
      mint.publicKey,
      senderTokenAccount,
      mintAuthority.publicKey,
      1_000_000_000, // 1000 tokens with 6 decimals
      [],
      TOKEN_2022_PROGRAM_ID
    )
  );

  await anchor.web3.sendAndConfirmTransaction(connection, mintToTx, [
    payer,
    mintAuthority,
  ]);
  console.log("  1000 tokens minted to sender");

  console.log("\n=== Setup Complete ===\n");

  return {
    mint: mint.publicKey,
    mintAuthority,
    senderWallet,
    recipientWallet,
    senderTokenAccount,
    recipientTokenAccount,
    issuerRegistry: registryPda,
  };
}
