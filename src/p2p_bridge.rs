use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::{ErrorEvent, MessageEvent, WebSocket};

#[derive(Serialize)]
pub struct WsRequest {
    pub action: String,
    pub room_id: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct WsResponse {
    pub r#type: String,
    pub data: serde_json::Value, 
}

#[wasm_bindgen]
pub struct P2pBridge {
    ws: WebSocket,
    _onmessage: Closure<dyn FnMut(MessageEvent)>,
    _onerror: Closure<dyn FnMut(ErrorEvent)>,
    _onopen: Closure<dyn FnMut()>,
}

#[wasm_bindgen]
impl P2pBridge {
    #[wasm_bindgen(constructor)]
    pub fn new(url: &str) -> Result<P2pBridge, JsValue> {
        let ws = WebSocket::new(url)?;

        let onmessage_callback = Closure::<dyn FnMut(_)>::new(move |e: MessageEvent| {
            if let Ok(txt) = e.data().dyn_into::<js_sys::JsString>() {
                let msg_str: String = txt.into();
                
                match serde_json::from_str::<WsResponse>(&msg_str) {
                    Ok(response) => {
                        let js_value = serde_wasm_bindgen::to_value(&response).unwrap();
                        let event_init = web_sys::CustomEventInit::new();
                        event_init.set_detail(&js_value); 
                        let event = web_sys::CustomEvent::new_with_event_init_dict(
                            "p2p_message_received", 
                            &event_init
                        ).unwrap();
                        
                        let window = web_sys::window().unwrap();
                        window.dispatch_event(&event).unwrap();
                    }
                    Err(err) => {
                        web_sys::console::error_1(&format!("Failed to parse JSON: {}", err).into());
                    }
                }
            }
        });
        ws.set_onmessage(Some(onmessage_callback.as_ref().unchecked_ref()));

        let onerror_callback = Closure::<dyn FnMut(_)>::new(move |e: ErrorEvent| {
            web_sys::console::error_1(&format!("WebSocket Error: {:?}", e.message()).into());
        });
        ws.set_onerror(Some(onerror_callback.as_ref().unchecked_ref()));

        let onopen_callback = Closure::<dyn FnMut()>::new(move || {
            web_sys::console::log_1(&"P2P Bridge Connected to Android Core!".into());
        });
        ws.set_onopen(Some(onopen_callback.as_ref().unchecked_ref()));

        Ok(P2pBridge { 
            ws,
            _onmessage: onmessage_callback,
            _onerror: onerror_callback,
            _onopen: onopen_callback,
        })
    }

    #[wasm_bindgen]
    pub fn request_room_data(&self, room_id: &str) -> Result<(), JsValue> {
        let req = WsRequest {
            action: "GET_ROOM".to_string(),
            room_id: room_id.to_string(),
        };

        let json_str = serde_json::to_string(&req).map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.ws.send_with_str(&json_str)
    }
}