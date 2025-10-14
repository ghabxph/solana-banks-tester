#!/usr/bin/env node
import { createBanksTester } from "./index.js";

function parseArgs(argv: string[]) {
  const args: Record<string, string | boolean> = {};
  for (let i = 2; i < argv.length; i++) {
    const token = argv[i];
    if (token.startsWith("--")) {
      const [key, value] = token.slice(2).split("=");
      args[key] = value ?? true;
    }
  }
  return args;
}

async function main() {
  const args = parseArgs(process.argv);
  const rpcUrl = (args["rpc-url"] as string) || process.env.SOLANA_RPC_URL;
  const tester = createBanksTester({ rpcUrl });
  // For now, just echo config to verify CLI wiring
  console.log(JSON.stringify({ rpcUrl: tester.getRpcUrl() }, null, 2));
}

main().catch((err) => {
  console.error(err);
  process.exitCode = 1;
});

