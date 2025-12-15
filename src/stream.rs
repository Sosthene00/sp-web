use std::collections::{HashMap, HashSet};

use spdk_core::{
    bitcoin::{absolute::Height, BlockHash, OutPoint},
    OwnedOutput,
};

#[derive(Debug)]
pub enum StateUpdate {
    NoUpdate {
        blkheight: Height,
    },
    Update {
        blkheight: Height,
        blkhash: BlockHash,
        found_outputs: HashMap<OutPoint, OwnedOutput>,
        found_inputs: HashSet<OutPoint>,
    },
}

pub struct ScanProgress {
    pub start: u32,
    pub current: u32,
    pub end: u32,
}

// Browser WASM: Log progress to console instead of streaming
pub(crate) fn send_scan_progress(scan_progress: ScanProgress) {
    log::info!(
        "Scan progress: {}/{} (start: {})",
        scan_progress.current,
        scan_progress.end,
        scan_progress.start
    );
}

pub(crate) fn send_state_update(update: StateUpdate) {
    match update {
        StateUpdate::Update {
            blkheight,
            found_outputs,
            found_inputs,
            ..
        } => {
            log::info!(
                "Block {}: found {} outputs, {} inputs",
                blkheight,
                found_outputs.len(),
                found_inputs.len()
            );
        }
        StateUpdate::NoUpdate { blkheight } => {
            log::debug!("Block {}: no updates", blkheight);
        }
    }
}
