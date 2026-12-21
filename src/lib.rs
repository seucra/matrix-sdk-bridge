mod auth;
mod dm;
mod media;
mod messaging;
mod notification;
mod rooms;
mod timeline;
mod types;

use async_lock::Mutex;
use matrix_sdk::{Client, config::SyncSettings, ruma::OwnedEventId};
use matrix_sdk_ui::timeline::Timeline;

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
};

use types::JsSyncStatus;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::console;

#[wasm_bindgen]
pub struct MatrixBridge {
    pub(crate) client: Client,
    pub(crate) timelines: Arc<Mutex<HashMap<String, Arc<Timeline>>>>,
    pub(crate) exposed_history: Arc<Mutex<HashMap<String, HashSet<OwnedEventId>>>>,
    pub(crate) sync_running: Rc<Cell<bool>>,
    pub(crate) initial_sync_complete: Rc<Cell<bool>>,
    pub(crate) sync_status_callback: Rc<RefCell<Option<js_sys::Function>>>,
}

#[wasm_bindgen]
impl MatrixBridge {
    pub(crate) fn js_error<E: std::fmt::Display>(err: E) -> JsValue {
        JsValue::from_str(&err.to_string())
    }

    pub(crate) fn emit_sync_status(
        callback: &RefCell<Option<js_sys::Function>>,
        status: &str,
        initial_sync_complete: bool,
        error: Option<String>,
    ) {
        if let Some(cb) = callback.borrow().as_ref() {
            let payload = JsSyncStatus {
                status: status.to_string(),
                initial_sync_complete,
                error,
            };

            if let Ok(json) = serde_json::to_string(&payload) {
                let _ = cb.call1(&JsValue::NULL, &JsValue::from_str(&json));
            }
        }
    }

    #[wasm_bindgen]
    pub async fn init(homeserver_url: &str) -> Result<MatrixBridge, JsValue> {
        Self::init_with_store(homeserver_url, "matrix-sdk-bridge").await
    }

    #[wasm_bindgen]
    pub async fn init_with_store(
        homeserver_url: &str,
        store_name: &str,
    ) -> Result<MatrixBridge, JsValue> {
        let client = Client::builder()
            .homeserver_url(homeserver_url)
            .indexeddb_store(store_name, None)
            .build()
            .await
            .map_err(Self::js_error)?;

        Ok(MatrixBridge {
            client,
            timelines: Arc::new(Mutex::new(HashMap::new())),
            exposed_history: Arc::new(Mutex::new(HashMap::new())),
            sync_running: Rc::new(Cell::new(false)),
            initial_sync_complete: Rc::new(Cell::new(false)),
            sync_status_callback: Rc::new(RefCell::new(None)),
        })
    }

    #[wasm_bindgen]
    pub fn is_initial_sync_complete(&self) -> bool {
        self.initial_sync_complete.get()
    }

    #[wasm_bindgen]
    pub fn on_sync_status(&self, callback: js_sys::Function) {
        *self.sync_status_callback.borrow_mut() = Some(callback);
    }

    // -------------------------
    // Start sync
    // -------------------------

    #[wasm_bindgen]
    pub fn start_sync(&self) -> Result<(), JsValue> {
        if self.sync_running.get() {
            return Err(JsValue::from_str("Sync is already running"));
        }

        self.sync_running.set(true);
        self.initial_sync_complete.set(false);
        Self::emit_sync_status(&self.sync_status_callback, "initializing", false, None);

        let client = self.client.clone();
        let sync_running = self.sync_running.clone();
        let initial_sync_complete = self.initial_sync_complete.clone();
        let sync_status_callback = self.sync_status_callback.clone();

        spawn_local(async move {
            // first sync establishes current state
            if let Err(error) = client.sync_once(SyncSettings::default()).await {
                sync_running.set(false);
                let msg = format!("Initial Sync failed: {error}");
                console::error_1(&JsValue::from_str(&msg));
                Self::emit_sync_status(&sync_status_callback, "error", false, Some(msg));
                return;
            }

            initial_sync_complete.set(true);
            Self::emit_sync_status(&sync_status_callback, "connected", true, None);

            // continuous sync
            let loop_sync_running = sync_running.clone();
            let loop_status_cb = sync_status_callback.clone();
            if let Err(error) = client
                .sync_with_callback(SyncSettings::default(), move |_| {
                    let sync_running = loop_sync_running.clone();
                    let status_cb = loop_status_cb.clone();

                    async move {
                        if sync_running.get() {
                            Self::emit_sync_status(&status_cb, "connected", true, None);
                            matrix_sdk::LoopCtrl::Continue
                        } else {
                            Self::emit_sync_status(&status_cb, "disconnected", false, None);
                            matrix_sdk::LoopCtrl::Break
                        }
                    }
                })
                .await
            {
                sync_running.set(false);
                let msg = format!("Sync failed: {error}");
                console::error_1(&JsValue::from_str(&msg));
                Self::emit_sync_status(
                    &sync_status_callback,
                    "error",
                    initial_sync_complete.get(),
                    Some(msg),
                );
            }
        });

        Ok(())
    }

    #[wasm_bindgen]
    pub fn stop_sync(&self) {
        self.sync_running.set(false);
        self.initial_sync_complete.set(false);
        Self::emit_sync_status(&self.sync_status_callback, "disconnected", false, None);
    }
}
