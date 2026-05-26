//wasm\wasm-mini-server\src\db.rs
use rexie::{ObjectStore, Rexie};
use wasm_bindgen::JsValue;
use crate::ToJsResult;

pub async fn init_db() -> Result<Rexie, JsValue> {
    Rexie::builder("ZhivoglasLocalDB")
        .version(1)
        .add_object_store(ObjectStore::new("offline_messages").key_path("id"))
        .add_object_store(ObjectStore::new("user_notes").key_path("id"))
        .build()
        .await
        .to_js()
}