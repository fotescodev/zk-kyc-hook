/**
 * ZK-KYC Transfer Hook — End-to-End Demo
 *
 * Demonstrates the full flow:
 * 1. Setup: Create Token-2022 mint with transfer hook, register issuer
 * 2. Prove: Generate ZK proof of KYC credential for sender and recipient
 * 3. Verify: Submit proofs onchain → KYC Verifier creates credential PDAs
 * 4. Transfer: Token transfer succeeds (both parties have valid credentials)
 * 5. Fail: Attempt transfer to unverified wallet → blocked by hook
 *
 * Usage: npx ts-node client/src/client.ts
 */

import * as anchor from "@coral-xyz/anchor";
import {
  Connection,
  Keypair,
  PublicKey,
  clusterApiUrl,
} from "@solana/web3.js";
import {
  TOKEN_2022_PROGRAM_ID,
  transferChecked,
} from "@solana/spl-token";
import { generateProof, computeCommitment, CredentialInput } from "./prover";

// Configuration
const CLUSTER = "devnet";
const KYC_VERIFIER_PROGRAM_ID = new PublicKey(
  "KYCv1111111111111111111111111111111111111"
);
const TRANSFER_HOOK_PROGRAM_ID = new PublicKey(
  "THook111111111111111111111111111111111111"
);

async function main() {
  console.log("╔══════════════════════════════════════════════╗");
  console.log("║   ZK-KYC Transfer Hook — Solana Demo        ║");
  console.log("╚══════════════════════════════════════════════╝\n");

  // Connect to devnet
  const connection = new Connection(clusterApiUrl(CLUSTER), "confirmed");
  console.log(`Connected to ${CLUSTER}`);

  // Load payer from local keypair
  // In production, use wallet adapter
  const payer = Keypair.generate(); // Replace with actual keypair for devnet

  // ============================================================
  // Step 1: Generate KYC credentials and ZK proofs
  // ============================================================
  console.log("\n--- Step 1: Generate ZK Proofs ---\n");

  const currentTimestamp = Math.floor(Date.now() / 1000);
  const expiryTimestamp = currentTimestamp + 365 * 24 * 60 * 60; // 1 year

  // Sender's credential
  const senderInput: CredentialInput = {
    kycSecret: BigInt(
      "123456789012345678901234567890123456789012345678901234567890"
    ),
    issuerId: 0,
    expiry: expiryTimestamp,
    walletAddress: BigInt("0x" + Buffer.from(payer.publicKey.toBytes()).toString("hex")),
  };

  console.log("Generating sender proof...");
  const senderProof = await generateProof(senderInput, currentTimestamp);
  console.log("  ✓ Sender proof generated");

  // Recipient's credential
  const recipientWallet = Keypair.generate();
  const recipientInput: CredentialInput = {
    kycSecret: BigInt(
      "987654321098765432109876543210987654321098765432109876543210"
    ),
    issuerId: 0,
    expiry: expiryTimestamp,
    walletAddress: BigInt(
      "0x" + Buffer.from(recipientWallet.publicKey.toBytes()).toString("hex")
    ),
  };

  console.log("Generating recipient proof...");
  const recipientProof = await generateProof(recipientInput, currentTimestamp);
  console.log("  ✓ Recipient proof generated");

  // ============================================================
  // Step 2: Submit proofs to KYC Verifier program
  // ============================================================
  console.log("\n--- Step 2: Verify Credentials Onchain ---\n");

  // Derive credential PDAs
  const [senderCredentialPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("kyc_credential"), payer.publicKey.toBuffer()],
    KYC_VERIFIER_PROGRAM_ID
  );
  console.log(`  Sender credential PDA: ${senderCredentialPda.toBase58()}`);

  const [recipientCredentialPda] = PublicKey.findProgramAddressSync(
    [
      Buffer.from("kyc_credential"),
      recipientWallet.publicKey.toBuffer(),
    ],
    KYC_VERIFIER_PROGRAM_ID
  );
  console.log(
    `  Recipient credential PDA: ${recipientCredentialPda.toBase58()}`
  );

  // TODO: Submit verify_credential transactions using Anchor IDL
  // This requires the programs to be deployed first.
  //
  // const kycProgram = new Program(KYC_VERIFIER_IDL, KYC_VERIFIER_PROGRAM_ID, provider);
  //
  // await kycProgram.methods
  //   .verifyCredential(
  //     Array.from(senderProof.proofA),
  //     Array.from(senderProof.proofB),
  //     Array.from(senderProof.proofC),
  //     Array.from(senderProof.credentialCommitment),
  //     senderProof.issuerId,
  //     Array.from(senderProof.walletAddress),
  //     senderProof.currentTimestamp,
  //     senderInput.expiry,
  //   )
  //   .accounts({
  //     credential: senderCredentialPda,
  //     registry: registryPda,
  //     wallet: payer.publicKey,
  //     payer: payer.publicKey,
  //     systemProgram: SystemProgram.programId,
  //   })
  //   .signers([payer])
  //   .rpc();

  console.log(
    "  ⏳ Credential verification requires deployed programs."
  );
  console.log(
    "     Run `anchor deploy` first, then uncomment the tx code above."
  );

  // ============================================================
  // Step 3: Attempt token transfer (should succeed)
  // ============================================================
  console.log("\n--- Step 3: Token Transfer (Both Verified) ---\n");

  // TODO: After credential verification succeeds:
  //
  // const txSig = await transferChecked(
  //   connection,
  //   payer,                    // fee payer
  //   senderTokenAccount,       // source
  //   mint,                     // mint
  //   recipientTokenAccount,    // destination
  //   senderWallet,             // owner
  //   100_000_000,              // amount (100 tokens)
  //   6,                        // decimals
  //   [],                       // additional signers
  //   undefined,                // confirm options
  //   TOKEN_2022_PROGRAM_ID     // Token-2022
  // );
  //
  // console.log(`  ✓ Transfer succeeded: ${txSig}`);

  console.log(
    "  ⏳ Transfer demo requires deployed programs + verified credentials."
  );

  // ============================================================
  // Step 4: Attempt transfer to unverified wallet (should fail)
  // ============================================================
  console.log(
    "\n--- Step 4: Token Transfer (Unverified Recipient) ---\n"
  );

  const unverifiedWallet = Keypair.generate();
  console.log(
    `  Unverified wallet: ${unverifiedWallet.publicKey.toBase58()}`
  );

  // TODO: This transfer should fail with TransferHookError::RecipientNotVerified
  //
  // try {
  //   await transferChecked(
  //     connection, payer,
  //     senderTokenAccount, mint, unverifiedTokenAccount,
  //     senderWallet, 50_000_000, 6, [], undefined,
  //     TOKEN_2022_PROGRAM_ID
  //   );
  //   console.log("  ✗ Transfer should have failed!");
  // } catch (e) {
  //   console.log("  ✓ Transfer correctly blocked: RecipientNotVerified");
  // }

  console.log(
    "  ⏳ Negative test requires deployed programs."
  );

  // ============================================================
  // Summary
  // ============================================================
  console.log("\n╔══════════════════════════════════════════════╗");
  console.log("║   Demo Summary                              ║");
  console.log("╠══════════════════════════════════════════════╣");
  console.log("║ ✓ ZK proofs generated (Groth16/Poseidon)    ║");
  console.log("║ ⏳ Onchain verification (needs deployment)  ║");
  console.log("║ ⏳ Transfer hook enforcement (needs deploy) ║");
  console.log("╚══════════════════════════════════════════════╝\n");
  console.log("Next steps:");
  console.log("  1. Install Rust, Solana CLI, Anchor");
  console.log("  2. Run: npm run setup-circuit");
  console.log("  3. Run: anchor build && anchor deploy");
  console.log("  4. Update program IDs in this file");
  console.log("  5. Uncomment the transaction code above");
  console.log("  6. Run: npm run demo");
}

main().catch(console.error);
