use log::warn;
use spdk_core::{bitcoin::Network, ChainBackend};
use backend_blindbit_wasm::{BlindbitBackend, BlindbitClient};
use crate::http_client::ReqwestClient;

// WASM-compatible sleep using JavaScript setTimeout
async fn sleep_ms(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    wasm_bindgen_futures::JsFuture::from(promise).await.unwrap();
}

pub async fn get_chain_height(blindbit_url: String) -> anyhow::Result<u32> {
    let http_client = ReqwestClient::new()?;
    let backend = BlindbitBackend::new(blindbit_url, http_client)?;

    match backend.block_height() {
        Ok(res) => Ok(res.to_consensus_u32()),
        Err(e) => {
            if e.root_cause()
                .to_string()
                .starts_with("operation timed out")
            {
                warn!("Got timeout fetching block height, retrying");

                // sleep for 1 second
                sleep_ms(1000).await;

                Ok(backend.block_height()?.to_consensus_u32())
            } else {
                Err(e)
            }
        }
    }
}

pub async fn check_network(blindbit_url: String, network: String) -> anyhow::Result<bool> {
    let network = Network::from_core_arg(&network)?;
    let http_client = ReqwestClient::new()?;
    let client = BlindbitClient::new(blindbit_url, http_client)?;

    let blindbit_network = client.info().await?.network;

    Ok(network == blindbit_network)
}
