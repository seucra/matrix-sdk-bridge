use crate::{
    MatrixBridge,
    types::{Notification, extract_message_content},
};

use matrix_sdk::{
    Room,
    ruma::events::{AnySyncMessageLikeEvent, AnySyncTimelineEvent},
};

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl MatrixBridge {
    #[wasm_bindgen]
    pub fn on_notification(&self, callback: js_sys::Function) {
        let client = self.client.clone();

        self.client
            .add_event_handler(move |event: AnySyncTimelineEvent, room: Room| {
                let client = client.clone();
                let callback = callback.clone();

                async move {
                    let AnySyncTimelineEvent::MessageLike(AnySyncMessageLikeEvent::RoomMessage(
                        message_event,
                    )) = event
                    else {
                        return;
                    };

                    let Some(original_event) = message_event.as_original() else {
                        return;
                    };

                    // dont notify user about own message (resolved dynamically after login/restore)
                    if client
                        .user_id()
                        .is_some_and(|id| id == original_event.sender)
                    {
                        return;
                    }

                    let Some(content) = extract_message_content(&original_event.content.msgtype)
                    else {
                        return;
                    };

                    let notification = Notification {
                        event_type: content.message_type,
                        room_id: room.room_id().to_string(),
                        sender: original_event.sender.to_string(),
                        body: content.body,
                    };

                    if let Ok(json) = serde_json::to_string(&notification) {
                        let _ = callback.call1(&JsValue::NULL, &JsValue::from_str(&json));
                    }
                }
            });
    }
}
