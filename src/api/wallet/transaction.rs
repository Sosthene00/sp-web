use std::{collections::HashMap, str::FromStr};

use crate::api::structs::ApiOwnedOutput;
use crate::api::structs::ApiRecipient;
use crate::api::structs::ApiSilentPaymentUnsignedTransaction;
use crate::http_client::ReqwestClient;
use anyhow::Result;
use backend_blindbit_wasm::BlindbitClient;
use bip39::rand::{thread_rng, RngCore};
use spdk_core::{
    bitcoin::{consensus::serialize, hex::DisplayHex, Network, OutPoint},
    FeeRate, OwnedOutput, Recipient, RecipientAddress, SpClient,
};

use super::SpWallet;

impl SpWallet {
    pub fn create_new_transaction(
        &self,
        api_outputs: HashMap<String, ApiOwnedOutput>,
        api_recipients: Vec<ApiRecipient>,
        feerate: f32,
        network: String,
    ) -> Result<ApiSilentPaymentUnsignedTransaction> {
        let client = &self.client;
        let available_utxos: Result<Vec<(OutPoint, OwnedOutput)>> = api_outputs
            .into_iter()
            .map(|(string, output)| {
                let outpoint = OutPoint::from_str(&string)?;
                Ok((outpoint, output.into()))
            })
            .collect();
        let recipients: Vec<Recipient> = api_recipients
            .into_iter()
            .map(|r| r.try_into().unwrap())
            .collect();
        let core_network = Network::from_core_arg(&network)?;
        let res = client.create_new_transaction(
            available_utxos?,
            recipients,
            FeeRate::from_sat_per_vb(feerate),
            core_network,
        )?;

        Ok(res.into())
    }

    pub fn create_drain_transaction(
        &self,
        api_outputs: HashMap<String, ApiOwnedOutput>,
        wipe_address: String,
        feerate: f32,
        network: String,
    ) -> Result<ApiSilentPaymentUnsignedTransaction> {
        let client = &self.client;
        let available_utxos: Result<Vec<(OutPoint, OwnedOutput)>> = api_outputs
            .into_iter()
            .map(|(string, output)| {
                let outpoint = OutPoint::from_str(&string)?;
                Ok((outpoint, output.into()))
            })
            .collect();

        let recipient_address: RecipientAddress = RecipientAddress::try_from(wipe_address)?;
        let core_network = Network::from_core_arg(&network)?;
        let res = client.create_drain_transaction(
            available_utxos?,
            recipient_address,
            FeeRate::from_sat_per_vb(feerate),
            core_network,
        )?;

        Ok(res.into())
    }

    pub fn sign_transaction(
        &self,
        unsigned_transaction: ApiSilentPaymentUnsignedTransaction,
    ) -> Result<String> {
        let mut aux_rand = [0u8; 32];

        let mut rng = thread_rng();
        rng.fill_bytes(&mut aux_rand);

        let client = &self.client;
        let tx = client.sign_transaction(unsigned_transaction.into(), &aux_rand)?;
        Ok(serialize(&tx).to_lower_hex_string())
    }

    pub fn finalize_transaction(
        unsigned_transaction: ApiSilentPaymentUnsignedTransaction,
    ) -> Result<ApiSilentPaymentUnsignedTransaction> {
        let res = SpClient::finalize_transaction(unsigned_transaction.into())?;
        Ok(res.into())
    }

    // note: should only be used when using regtest, else there is privacy loss!
    pub async fn broadcast_using_blindbit(blindbit_url: String, tx: String) -> Result<String> {
        let http_client = ReqwestClient::new()?;
        let blindbit_client = BlindbitClient::new(blindbit_url, http_client)?;

        let res = blindbit_client.forward_tx(tx).await?;

        Ok(res.to_string())
    }

    // NOTE: broadcast_tx is not available in WASM builds
    // P2P/Tor networking is not supported in browser environments
    // Use broadcast_using_blindbit() instead for WASM targets
    /*
    pub async fn broadcast_tx(tx: String, network: String) -> Result<String> {
        // This function requires pushtx and tokio multi-threading
        // which are not available in WASM
        Err(anyhow::Error::msg(
            "broadcast_tx is not supported in WASM. Use broadcast_using_blindbit instead."
        ))
    }
    */
}
