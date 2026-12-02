use serde::{Deserialize, Serialize};
use tauri::command;

use super::{clear_doc_cache as remove_doc_cache, render_changed_blocks, render_full, RenderedBlock};

#[derive(Debug, Serialize, Deserialize)]
pub struct RenderRequest {
    pub doc_id: String,
    pub source: String,
    pub version: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RenderResponse {
    pub doc_id: String,
    pub version: u64,
    pub blocks: Vec<RenderedBlock>,
    pub full: bool,
}

#[command]
pub async fn render_markdown(req: RenderRequest) -> Result<RenderResponse, String> {
    tokio::task::spawn_blocking(move || {
        let blocks = render_full(&req.doc_id, &req.source);
        RenderResponse {
            doc_id: req.doc_id,
            version: req.version,
            blocks,
            full: true,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[command]
pub async fn render_blocks(req: RenderRequest) -> Result<RenderResponse, String> {
    tokio::task::spawn_blocking(move || {
        let blocks = render_changed_blocks(&req.doc_id, &req.source);
        RenderResponse {
            doc_id: req.doc_id,
            version: req.version,
            blocks,
            full: false,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[command]
pub fn clear_doc_cache(doc_id: String) {
    remove_doc_cache(&doc_id);
}
