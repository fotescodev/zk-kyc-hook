/**
 * Convert snarkjs verification key to Rust byte array constants.
 *
 * Reads: circuits/build/verification_key.json
 * Outputs: Rust constants to paste into programs/kyc-verifier/src/lib.rs
 *
 * Usage: npx ts-node scripts/convert-vk.ts
 */

import * as fs from "fs";
import * as path from "path";

const VK_PATH = path.join(
  __dirname,
  "../circuits/build/verification_key.json"
);

function bigintToBytes(value: string, size: number): number[] {
  const bi = BigInt(value);
  const hex = bi.toString(16).padStart(size * 2, "0");
  const bytes: number[] = [];
  for (let i = 0; i < size; i++) {
    bytes.push(parseInt(hex.slice(i * 2, i * 2 + 2), 16));
  }
  return bytes;
}

function formatG1(point: string[]): number[] {
  return [
    ...bigintToBytes(point[0], 32), // x
    ...bigintToBytes(point[1], 32), // y
  ];
}

function formatG2(point: string[][]): number[] {
  return [
    ...bigintToBytes(point[0][1], 32), // x_imag
    ...bigintToBytes(point[0][0], 32), // x_real
    ...bigintToBytes(point[1][1], 32), // y_imag
    ...bigintToBytes(point[1][0], 32), // y_real
  ];
}

function formatRustArray(name: string, bytes: number[], size: number): string {
  const lines: string[] = [];
  lines.push(`const ${name}: [u8; ${size}] = [`);
  for (let i = 0; i < bytes.length; i += 16) {
    const chunk = bytes.slice(i, Math.min(i + 16, bytes.length));
    lines.push("    " + chunk.map((b) => `0x${b.toString(16).padStart(2, "0")}`).join(", ") + ",");
  }
  lines.push("];");
  return lines.join("\n");
}

function main() {
  if (!fs.existsSync(VK_PATH)) {
    console.error(
      "Verification key not found. Run scripts/setup-circuit.sh first."
    );
    process.exit(1);
  }

  const vk = JSON.parse(fs.readFileSync(VK_PATH, "utf-8"));

  console.log("// ============================================================");
  console.log("// Generated verification key constants");
  console.log("// Paste these into programs/kyc-verifier/src/lib.rs");
  console.log("// replacing the placeholder VK_* constants.");
  console.log("// ============================================================");
  console.log("");

  // VK_ALPHA (G1)
  const alpha = formatG1(vk.vk_alpha_1);
  console.log(formatRustArray("VK_ALPHA", alpha, 64));
  console.log("");

  // VK_BETA (G2)
  const beta = formatG2(vk.vk_beta_2);
  console.log(formatRustArray("VK_BETA", beta, 128));
  console.log("");

  // VK_GAMMA (G2)
  const gamma = formatG2(vk.vk_gamma_2);
  console.log(formatRustArray("VK_GAMMA", gamma, 128));
  console.log("");

  // VK_DELTA (G2)
  const delta = formatG2(vk.vk_delta_2);
  console.log(formatRustArray("VK_DELTA", delta, 128));
  console.log("");

  // VK_IC (array of G1 points)
  const icPoints = vk.IC.map((ic: string[]) => formatG1(ic));
  console.log(`const VK_IC: [[u8; 64]; ${icPoints.length}] = [`);
  for (const ic of icPoints) {
    const formatted = ic
      .map((b: number) => `0x${b.toString(16).padStart(2, "0")}`)
      .join(", ");
    console.log(`    [${formatted}],`);
  }
  console.log("];");
}

main();
