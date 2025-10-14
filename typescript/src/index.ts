export interface BanksTesterOptions {
  rpcUrl?: string;
}

export function createBanksTester(options: BanksTesterOptions = {}) {
  const { rpcUrl = process.env.SOLANA_RPC_URL ?? "http://127.0.0.1:8899" } = options;
  return {
    getRpcUrl(): string {
      return rpcUrl;
    }
  };
}

export default createBanksTester;

