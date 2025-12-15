// Browser WASM: Stream API removed
// For browser usage, use JavaScript callbacks via wasm-bindgen
// or listen to console logs

use crate::stream::StateUpdate;

impl StateUpdate {
    pub fn get_height(&self) -> u32 {
        match self {
            StateUpdate::Update { blkheight, .. } => blkheight.to_consensus_u32(),
            StateUpdate::NoUpdate { blkheight } => blkheight.to_consensus_u32(),
        }
    }
}
