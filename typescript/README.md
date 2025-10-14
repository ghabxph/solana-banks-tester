## @ghabxph/solana-banks-tester

Minimal TypeScript package and CLI scaffold for Solana banks testing.

### Install

```bash
npm install @ghabxph/solana-banks-tester
```

### Build

```bash
npm run build --workspace typescript
```

### CLI

```bash
npx solana-banks-tester --rpc-url=http://127.0.0.1:8899
```

### API

```ts
import createBanksTester from "@ghabxph/solana-banks-tester";

const tester = createBanksTester({ rpcUrl: "http://127.0.0.1:8899" });
console.log(tester.getRpcUrl());
```

