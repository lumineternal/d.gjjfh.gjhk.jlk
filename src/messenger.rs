use crate::db::init_db;
use crate::ToJsResult;
use rexie::TransactionMode;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub text: String,
    pub created_at: f64,
}

#[wasm_bindgen]
pub async fn save_message_offline(js_message: JsValue) -> Result<(), JsValue> {
    let db = init_db().await?;
    let transaction = db.transaction(&["offline_messages"], TransactionMode::ReadWrite).to_js()?;
    let store = transaction.store("offline_messages").to_js()?;

    store.add(&js_message, None).await.to_js()?;
    transaction.done().await.to_js()?;

    Ok(())
}

#[wasm_bindgen]
pub async fn get_pending_messages() -> Result<JsValue, JsValue> {
    let db = init_db().await?;
    let transaction = db.transaction(&["offline_messages"], TransactionMode::ReadOnly).to_js()?;
    let store = transaction.store("offline_messages").to_js()?;

    // Исправлено: передаем 2 аргумента (query: None, limit: None)
    let messages = store.get_all(None, None).await.to_js()?;

    // Исправлено: messages напрямую собирается в js_sys::Array
    let js_array: js_sys::Array = messages.into_iter().collect();

    Ok(js_array.into())
}

#[wasm_bindgen]
pub async fn delete_synced_message(id: String) -> Result<(), JsValue> {
    let db = init_db().await?;
    let transaction = db.transaction(&["offline_messages"], TransactionMode::ReadWrite).to_js()?;
    let store = transaction.store("offline_messages").to_js()?;

    // Исправлено: delete принимает значение, убираем & перед JsValue::from_str
    store.delete(JsValue::from_str(&id)).await.to_js()?;
    transaction.done().await.to_js()?;

    Ok(())
}