use crate::db::init_db;
use crate::ToJsResult;
use rexie::TransactionMode;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub async fn upsert_note(js_note: JsValue) -> Result<(), JsValue> {
    let db = init_db().await?;
    let transaction = db.transaction(&["user_notes"], TransactionMode::ReadWrite).to_js()?;
    let store = transaction.store("user_notes").to_js()?;

    store.put(&js_note, None).await.to_js()?;
    transaction.done().await.to_js()?;

    Ok(())
}

#[wasm_bindgen]
pub async fn get_all_notes() -> Result<JsValue, JsValue> {
    let db = init_db().await?;
    let transaction = db.transaction(&["user_notes"], TransactionMode::ReadOnly).to_js()?;
    let store = transaction.store("user_notes").to_js()?;

    // Исправлено: передаем 2 аргумента (query: None, limit: None)
    let notes = store.get_all(None, None).await.to_js()?;

    // Исправлено: notes это уже Vec<JsValue>, поэтому .map() не нужен
    let js_array: js_sys::Array = notes.into_iter().collect();

    Ok(js_array.into())
}