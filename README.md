# Silent Payments WASM Library

A WebAssembly library for Silent Payments wallet functionality, enabling privacy-preserving Bitcoin transactions in web applications.

## Overview

This Rust library compiles to WebAssembly and provides a complete Silent Payments wallet implementation for JavaScript/TypeScript applications (React, Vue, Svelte, etc.). It handles wallet creation, blockchain scanning, transaction management, and more.

## Features

- ✅ WASM-compatible (uses `backend-blindbit-wasm`)
- ✅ Wallet creation with BIP39 mnemonic generation
- ✅ Wallet restoration from mnemonic or raw keys
- ✅ Address validation
- ✅ Chain height querying
- 🚧 Blockchain scanning (API ready, WASM binding needed)
- 🚧 Transaction creation (API ready, WASM binding needed)
- 🚧 Balance queries (API ready, WASM binding needed)

## Prerequisites

```bash
# Install wasm-pack
cargo install wasm-pack

# Or with npm
npm install -g wasm-pack
```

## Building

### Development Build (faster, with debug symbols)
```bash
wasm-pack build --target bundler --dev --out-dir pkg
```

### Release Build (optimized, smaller size)
```bash
wasm-pack build --target bundler --release --out-dir pkg
```

### Build Targets

- `--target bundler` - For webpack, Vite, etc. (recommended for React)
- `--target web` - For direct browser use with ES modules
- `--target nodejs` - For Node.js applications

### Generated Files

After building, the `pkg/` directory contains:
```
pkg/
├── rust_lib_danawallet_bg.wasm   # WASM binary
├── rust_lib_danawallet.js         # JavaScript glue code
├── rust_lib_danawallet.d.ts       # TypeScript definitions
└── package.json                    # NPM package metadata
```

## Installation in Your Project

### Option 1: Local Development
```bash
cd your-react-app
npm install ../path/to/sp-web/pkg
```

### Option 2: package.json Reference
```json
{
  "dependencies": {
    "rust_lib_danawallet": "file:../sp-web/pkg"
  }
}
```

### Vite Configuration

If using Vite, add WASM support:

```bash
npm install -D vite-plugin-wasm vite-plugin-top-level-await
```

```typescript
// vite.config.ts
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import wasm from 'vite-plugin-wasm';
import topLevelAwait from 'vite-plugin-top-level-await';

export default defineConfig({
  plugins: [react(), wasm(), topLevelAwait()]
});
```

## API Reference

### Initialization

```typescript
import init, { initialize } from 'rust_lib_danawallet';

// Initialize WASM module (call once on app startup)
await init();
initialize(); // Optional: manual initialization
```

### Wallet Creation

#### `create_new_wallet(network: string, birthday: number): string`

Creates a new wallet with a randomly generated 12-word mnemonic.

**Parameters:**
- `network`: `"mainnet"` | `"testnet"` | `"regtest"` | `"signet"`
- `birthday`: Block height when wallet was created (use current height)

**Returns:** JSON string
```typescript
{
  mnemonic: string;        // 12 words - USER MUST BACKUP
  encoded_wallet: string;  // Store this in localStorage/IndexedDB
  fingerprint: string;     // Wallet identifier
}
```

**Example:**
```typescript
const resultJson = create_new_wallet("mainnet", 850000);
const { mnemonic, encoded_wallet } = JSON.parse(resultJson);

// Show mnemonic to user for backup
console.log("Backup this mnemonic:", mnemonic);

// Store wallet
localStorage.setItem('wallet', encoded_wallet);
```

#### `restore_wallet_from_mnemonic(mnemonic: string, network: string, birthday: number): string`

Restores wallet from BIP39 mnemonic phrase.

**Parameters:**
- `mnemonic`: 12-word BIP39 phrase
- `network`: Network type
- `birthday`: Block height to start scanning from (0 for full scan)

**Example:**
```typescript
const mnemonic = "word1 word2 word3 ... word12";
const resultJson = restore_wallet_from_mnemonic(mnemonic, "mainnet", 800000);
const { encoded_wallet } = JSON.parse(resultJson);
```

#### `restore_wallet_from_keys(scan_key_hex: string, spend_key_hex: string, network: string, birthday: number): string`

Advanced: Restore from raw secret keys (hex format).

#### `load_wallet(encoded_wallet: string): string`

Validates and loads wallet from encoded JSON string.

```typescript
const stored = localStorage.getItem('wallet');
const validated = load_wallet(stored); // Throws if invalid
```

### Validation

#### `validate_address(address: string): boolean`

Validates a Bitcoin address (supports both legacy and Silent Payment addresses).

```typescript
const isValid = validate_address("bc1q...");
```

### Chain Operations

#### `get_chain_height(blindbit_url: string): Promise<number>`

Fetches current blockchain height from Blindbit server.

```typescript
const height = await get_chain_height("https://your-blindbit-server");
```

## React Example

```typescript
import React, { useEffect, useState } from 'react';
import init, { 
  initialize,
  create_new_wallet,
  validate_address 
} from 'rust_lib_danawallet';

function WalletApp() {
  const [ready, setReady] = useState(false);
  const [wallet, setWallet] = useState(null);

  useEffect(() => {
    init().then(() => {
      initialize();
      setReady(true);
    });
  }, []);

  const handleCreateWallet = () => {
    const result = create_new_wallet("mainnet", 850000);
    const data = JSON.parse(result);
    
    alert(`Backup your mnemonic: ${data.mnemonic}`);
    localStorage.setItem('wallet', data.encoded_wallet);
    setWallet(data);
  };

  if (!ready) return <div>Loading WASM...</div>;

  return (
    <div>
      <h1>Silent Payment Wallet</h1>
      {!wallet ? (
        <button onClick={handleCreateWallet}>Create Wallet</button>
      ) : (
        <div>Wallet: {wallet.fingerprint}</div>
      )}
    </div>
  );
}
```

See `examples/react/WalletCreation.tsx` for a complete implementation.

## Storage Recommendations

### Browser localStorage (Simple)
```typescript
localStorage.setItem('wallet', encoded_wallet);
const wallet = localStorage.getItem('wallet');
```

**Limitations:** Not encrypted, cleared if user clears browser data, ~5-10MB limit

### IndexedDB (Recommended)
```typescript
import { openDB } from 'idb';

const db = await openDB('wallet-db', 1, {
  upgrade(db) {
    db.createObjectStore('wallets');
  }
});

await db.put('wallets', encoded_wallet, 'main-wallet');
const wallet = await db.get('wallets', 'main-wallet');
```

**Benefits:** Better performance, larger storage, more control

### Encrypted Storage (Production)
```typescript
// Encrypt before storing
const encrypted = await encryptWallet(encoded_wallet, userPassword);
localStorage.setItem('wallet', encrypted);

// Decrypt when loading
const decrypted = await decryptWallet(encrypted, userPassword);
```

## Security Best Practices

### ✅ DO
- Display mnemonic clearly during wallet creation
- Require user confirmation of mnemonic backup
- Use HTTPS exclusively
- Validate mnemonic input during restoration
- Consider encrypting stored wallet data
- Clear sensitive data from memory after use

### ❌ DON'T
- Never send mnemonic to a server
- Never log mnemonic in production
- Don't auto-save mnemonic anywhere
- Don't store mnemonic in plain text
- Don't share wallet data across origins

## Development

### Project Structure
```
src/
├── lib.rs              # Module exports
├── wasm_api.rs         # ⭐ WASM API - Add new bindings here
├── api/                # Internal Rust API
│   ├── chain.rs
│   ├── wallet.rs
│   ├── validate.rs
│   └── ...
├── state/              # Wallet state management
└── ...
```

### Adding New WASM Functions

Open `src/wasm_api.rs` and follow these patterns:

**Pattern 1: Sync function**
```rust
#[wasm_bindgen]
pub fn my_function(param: String) -> bool {
    crate::api::module::function(param)
}
```

**Pattern 2: Async function**
```rust
#[wasm_bindgen]
pub async fn my_async_function(param: String) -> Result<u32, JsValue> {
    crate::api::module::function(param)
        .await
        .map_err(map_err)
}
```

**Pattern 3: Complex return types (use JSON)**
```rust
#[wasm_bindgen]
pub async fn get_data(param: String) -> Result<String, JsValue> {
    let result = crate::api::module::function(param)
        .await
        .map_err(map_err)?;
    serde_json::to_string(&result).map_err(map_err)
}
```

### Testing

```bash
# Check compilation for WASM target
cargo check --target wasm32-unknown-unknown

# Build and test in browser
wasm-pack build --target bundler --dev --out-dir pkg
cd examples/react && npm install && npm run dev
```

## Error Handling

All functions return `Result<T, JsValue>`. Handle errors in JavaScript:

```typescript
try {
  const result = create_new_wallet("mainnet", 850000);
  // Success
} catch (error) {
  console.error("Error:", error);
  
  // Show user-friendly message
  if (error.includes("network")) {
    alert("Invalid network specified");
  }
}
```

**Common errors:**
- Invalid network name
- Invalid birthday height
- Malformed mnemonic
- Invalid hex keys
- Corrupted wallet data

## Network Types

| Network | Description | Use Case |
|---------|-------------|----------|
| `mainnet` | Bitcoin mainnet | Real transactions |
| `testnet` | Bitcoin testnet | Testing with free coins |
| `signet` | Bitcoin signet | More reliable testing |
| `regtest` | Regression test | Local development |

## Birthday Height

The birthday is the block height when the wallet was created, used to optimize blockchain scanning.

**Guidelines:**
- **New wallet**: Use current block height
- **Restored (known date)**: Use height from creation date
- **Restored (unknown)**: Use 0 for full scan (slower)

**Get current height:**
```typescript
const height = await get_chain_height("https://your-blindbit-url");
```

Or check a block explorer:
- Mainnet: https://blockstream.info
- Testnet: https://blockstream.info/testnet

## Troubleshooting

### "Cannot find module" error
- Ensure `wasm-pack build` completed successfully
- Check the path in package.json
- Try `npm install --force`

### "WebAssembly module is included in initial chunk"
- For Next.js, use `--target web` instead of `bundler`
- Add proper webpack configuration

### Module not initialized errors
- Always call `init()` before using WASM functions
- Ensure initialization completes before rendering UI

## Roadmap

- [ ] Transaction history API
- [ ] Balance queries
- [ ] Send/receive transactions
- [ ] Multiple wallet support
- [ ] Hardware wallet integration
- [ ] Advanced coin selection

## Contributing

1. Make changes to `src/wasm_api.rs` for new WASM functions
2. Test with `cargo check --target wasm32-unknown-unknown`
3. Build with `wasm-pack build --target bundler --out-dir pkg`
4. Update this README with new API documentation

## License

[Your License Here]

## Support

[Your Support Information Here]

