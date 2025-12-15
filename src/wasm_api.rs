use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};
use log::info;

/// Initialize the WASM module
/// This must be called before any other API functions
/// Sets up panic hook for better error messages in browser console
#[wasm_bindgen(start)]
pub fn init_wasm() {
    // Set panic hook for better error messages in browser console
    #[cfg(feature = "console_error_panic_hook")]
    {
        console_error_panic_hook::set_once();
    }
    
    // Initialize logger
    console_log::init_with_level(log::Level::Debug).expect("Failed to initialize logger");
    
    info!("WASM module initialized");
}

/// Alternative manual initialization if automatic start doesn't work
#[wasm_bindgen]
pub fn initialize() {
    init_wasm();
}

// ============================================================================
// Error Handling
// ============================================================================

/// Convert Rust errors to JavaScript-friendly strings
fn map_err<E: std::fmt::Display>(e: E) -> JsValue {
    JsValue::from_str(&format!("Error: {}", e))
}

// ============================================================================
// Type Conversions - Use these for complex types that need to cross WASM boundary
// ============================================================================

/// Example: Wrapper for serializable types
/// Use this pattern for complex return types
#[wasm_bindgen]
#[derive(Serialize, Deserialize)]
pub struct WasmResult {
    success: bool,
    data: String,
    error: Option<String>,
}

#[wasm_bindgen]
impl WasmResult {
    #[wasm_bindgen(getter)]
    pub fn success(&self) -> bool {
        self.success
    }
    
    #[wasm_bindgen(getter)]
    pub fn data(&self) -> String {
        self.data.clone()
    }
    
    #[wasm_bindgen(getter)]
    pub fn error(&self) -> Option<String> {
        self.error.clone()
    }
}

// ============================================================================
// API Methods - Add your methods below
// ============================================================================

/// Example: Simple validation function
/// Shows pattern for sync functions with simple types
#[wasm_bindgen]
pub fn validate_address(address: String) -> bool {
    crate::api::validate::validate_address(address)
}

/// Example: Async function template
/// Shows pattern for async functions that return Result
#[wasm_bindgen]
pub async fn get_chain_height(blindbit_url: String) -> Result<u32, JsValue> {
    crate::api::chain::get_chain_height(blindbit_url)
        .await
        .map_err(map_err)
}

// ============================================================================
// WALLET CREATION & SETUP
// ============================================================================

/// Response type for wallet creation
/// Contains the mnemonic (for backup) and the encoded wallet (to store)
#[wasm_bindgen]
#[derive(Serialize, Deserialize)]
pub struct WalletCreationResult {
    mnemonic: String,
    encoded_wallet: String,
    fingerprint: String,
}

#[wasm_bindgen]
impl WalletCreationResult {
    #[wasm_bindgen(getter)]
    pub fn mnemonic(&self) -> String {
        self.mnemonic.clone()
    }
    
    #[wasm_bindgen(getter)]
    pub fn encoded_wallet(&self) -> String {
        self.encoded_wallet.clone()
    }
    
    #[wasm_bindgen(getter)]
    pub fn fingerprint(&self) -> String {
        self.fingerprint.clone()
    }
}

/// Create a brand new wallet with a randomly generated mnemonic
/// 
/// # Parameters
/// - `network`: "mainnet", "testnet", "regtest", or "signet"
/// - `birthday`: Block height when wallet was created (for faster scanning)
///   Use current block height if creating now
/// 
/// # Returns
/// JSON string with: { mnemonic, encoded_wallet, fingerprint }
/// - mnemonic: 12-word phrase the user MUST backup
/// - encoded_wallet: Serialized wallet to store in your app
/// - fingerprint: Unique wallet identifier
/// 
/// # Example
/// ```javascript
/// const result = await create_new_wallet("mainnet", 850000);
/// const data = JSON.parse(result);
/// 
/// // Show mnemonic to user for backup
/// alert("BACKUP THIS: " + data.mnemonic);
/// 
/// // Store encoded_wallet in IndexedDB/localStorage
/// localStorage.setItem('wallet', data.encoded_wallet);
/// ```
#[wasm_bindgen]
pub fn create_new_wallet(network: String, birthday: u32) -> Result<String, JsValue> {
    use crate::api::wallet::{SpWallet, setup::{WalletSetupArgs, WalletSetupType}};
    
    // Step 1: Generate keys and mnemonic
    let setup_result = SpWallet::setup_wallet(WalletSetupArgs {
        setup_type: WalletSetupType::NewWallet,
        network: network.clone(),
    })
    .map_err(map_err)?;
    
    let mnemonic = setup_result.mnemonic
        .ok_or_else(|| JsValue::from_str("Failed to generate mnemonic"))?;
    
    // Step 2: Create wallet instance
    let wallet = SpWallet::new(
        setup_result.scan_key,
        setup_result.spend_key,
        network,
        birthday,
    )
    .map_err(map_err)?;
    
    // Step 3: Encode wallet for storage
    let encoded_wallet = wallet.encode().map_err(map_err)?;
    
    // Step 4: Get fingerprint for identification
    let fingerprint = format!("{:?}", wallet.get_scan_key());
    
    // Step 5: Create result
    let result = WalletCreationResult {
        mnemonic,
        encoded_wallet,
        fingerprint,
    };
    
    // Return as JSON string
    serde_json::to_string(&result).map_err(map_err)
}

/// Restore wallet from existing BIP39 mnemonic phrase
/// 
/// # Parameters
/// - `mnemonic`: 12-word BIP39 mnemonic phrase
/// - `network`: "mainnet", "testnet", "regtest", or "signet"
/// - `birthday`: Block height to start scanning from (0 for full scan)
/// 
/// # Returns
/// JSON string with: { mnemonic, encoded_wallet, fingerprint }
/// 
/// # Example
/// ```javascript
/// const result = await restore_wallet_from_mnemonic(
///     "word1 word2 word3 ... word12",
///     "mainnet",
///     800000  // Start scanning from this height
/// );
/// const data = JSON.parse(result);
/// localStorage.setItem('wallet', data.encoded_wallet);
/// ```
#[wasm_bindgen]
pub fn restore_wallet_from_mnemonic(
    mnemonic: String,
    network: String,
    birthday: u32,
) -> Result<String, JsValue> {
    use crate::api::wallet::{SpWallet, setup::{WalletSetupArgs, WalletSetupType}};
    
    // Step 1: Restore keys from mnemonic
    let setup_result = SpWallet::setup_wallet(WalletSetupArgs {
        setup_type: WalletSetupType::Mnemonic(mnemonic.clone()),
        network: network.clone(),
    })
    .map_err(map_err)?;
    
    // Step 2: Create wallet instance
    let wallet = SpWallet::new(
        setup_result.scan_key,
        setup_result.spend_key,
        network,
        birthday,
    )
    .map_err(map_err)?;
    
    // Step 3: Encode wallet
    let encoded_wallet = wallet.encode().map_err(map_err)?;
    let fingerprint = format!("{:?}", wallet.get_scan_key());
    
    let result = WalletCreationResult {
        mnemonic,
        encoded_wallet,
        fingerprint,
    };
    
    serde_json::to_string(&result).map_err(map_err)
}

/// Restore wallet from raw scan and spend secret keys (hex format)
/// Advanced use - most users should use mnemonic instead
/// 
/// # Parameters
/// - `scan_key_hex`: Scan secret key as hex string
/// - `spend_key_hex`: Spend secret key as hex string
/// - `network`: "mainnet", "testnet", "regtest", or "signet"
/// - `birthday`: Block height to start scanning from
/// 
/// # Returns
/// JSON string with: { encoded_wallet, fingerprint }
/// (No mnemonic since restoring from raw keys)
#[wasm_bindgen]
pub fn restore_wallet_from_keys(
    scan_key_hex: String,
    spend_key_hex: String,
    network: String,
    birthday: u32,
) -> Result<String, JsValue> {
    use crate::api::wallet::{SpWallet, setup::{WalletSetupArgs, WalletSetupType}};
    
    let setup_result = SpWallet::setup_wallet(WalletSetupArgs {
        setup_type: WalletSetupType::Full(scan_key_hex, spend_key_hex),
        network: network.clone(),
    })
    .map_err(map_err)?;
    
    let wallet = SpWallet::new(
        setup_result.scan_key,
        setup_result.spend_key,
        network,
        birthday,
    )
    .map_err(map_err)?;
    
    let encoded_wallet = wallet.encode().map_err(map_err)?;
    let fingerprint = format!("{:?}", wallet.get_scan_key());
    
    // No mnemonic for key-based restoration
    let result = serde_json::json!({
        "encoded_wallet": encoded_wallet,
        "fingerprint": fingerprint,
    });
    
    serde_json::to_string(&result).map_err(map_err)
}

/// Load an existing wallet from encoded JSON string
/// Use this to restore a wallet from localStorage/IndexedDB
/// 
/// # Parameters
/// - `encoded_wallet`: The JSON string from create_new_wallet or restore_wallet_from_mnemonic
/// 
/// # Returns
/// The same encoded_wallet (validates it can be loaded)
/// 
/// # Example
/// ```javascript
/// const stored = localStorage.getItem('wallet');
/// const validated = await load_wallet(stored);
/// // If this doesn't throw, wallet is valid
/// ```
#[wasm_bindgen]
pub fn load_wallet(encoded_wallet: String) -> Result<String, JsValue> {
    use crate::api::wallet::SpWallet;
    
    // Decode to validate
    let _wallet = SpWallet::decode(encoded_wallet.clone()).map_err(map_err)?;
    
    // Return the encoded wallet if valid
    Ok(encoded_wallet)
}

