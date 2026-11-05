use crate::MatrixBridge;
use crate::types::{JsMessage, JsTypingNotice, extract_message_content};

use matrix_sdk::ruma::{
    EventId, RoomId,
    api::client::receipt::create_receipt::v3::ReceiptType,
    events::{
        AnySyncMessageLikeEvent, AnySyncTimelineEvent, receipt::ReceiptThread,
        room::message::RoomMessageEventContent, typing::SyncTypingEvent,
    },
};

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl MatrixBridge {
    // -------------------------
    // Send text message
    // -------------------------

    #[wasm_bindgen]
    pub async fn send_message(&self, room_id_str: &str, message: &str) -> Result<String, JsValue> {
        let room_id = <&RoomId>::try_from(room_id_str).map_err(Self::js_error)?;

        let room = self
            .client
            .get_room(room_id)
            .ok_or_else(|| JsValue::from_str("Room not found or user is not a member!"))?;

        let content = RoomMessageEventContent::text_plain(message);

        let response = room.send(content).await.map_err(Self::js_error)?;

        Ok(format!(
            "Message sent! Event ID: {}",
            response.response.event_id
        ))
    }

    // -------------------------
    // typing indication
    // -------------------------

    #[wasm_bindgen]
    pub async fn send_typing_notice(&self, room_id_str: &str, typing: bool) -> Result<(), JsValue> {
        let room_id = <&RoomId>::try_from(room_id_str).map_err(Self::js_error)?;

        let room = self
            .client
            .get_room(room_id)
            .ok_or_else(|| JsValue::from_str("Room not found or user is not a member!"))?;

        room.typing_notice(typing).await.map_err(Self::js_error)?;

        Ok(())
    }

    // -------------------------
    // Incoming message callback
    // -------------------------

    pub fn on_message(&self, callback: js_sys::Function) {
        self.client.add_event_handler(
            move |event: AnySyncTimelineEvent, room: matrix_sdk::Room| async move {
                if let AnySyncTimelineEvent::MessageLike(AnySyncMessageLikeEvent::RoomMessage(
                    message_event,
                )) = event
                    && let Some(original_event) = message_event.as_original()
                {
                    let Some(content) = extract_message_content(&original_event.content.msgtype)
                    else {
                        return;
                    };

                    let payload = JsMessage {
                        event_id: Some(original_event.event_id.to_string()),
                        room_id: room.room_id().to_string(),
                        sender: original_event.sender.to_string(),
                        body: content.body,
                        timestamp: original_event.origin_server_ts.get().into(),
                        message_type: content.message_type,
                        message_uri: content.message_uri,
                        mime_type: content.mime_type,
                        media_source: content.media_source,
                    };

                    if let Ok(json) = serde_json::to_string(&payload) {
                        let this = JsValue::null();
                        let argument = JsValue::from_str(&json);
                        let _ = callback.call1(&this, &argument);
                    }
                }
            },
        );
    }

    #[wasm_bindgen]
    pub fn on_typing(&self, callback: js_sys::Function) {
        self.client.add_event_handler(
            move |event: SyncTypingEvent, room: matrix_sdk::Room| async move {
                let user_ids: Vec<String> = event
                    .content
                    .user_ids
                    .iter()
                    .map(|id| id.to_string())
                    .collect();

                let payload = JsTypingNotice {
                    room_id: room.room_id().to_string(),
                    user_ids,
                };

                if let Ok(json) = serde_json::to_string(&payload) {
                    let this = JsValue::null();
                    let argument = JsValue::from_str(&json);
                    let _ = callback.call1(&this, &argument);
                }
            },
        );
    }

    // --------------------------
    // mark read message as read
    // --------------------------

    #[wasm_bindgen]
    pub async fn mark_as_read(&self, room_id_str: &str, event_id_str: &str) -> Result<(), JsValue> {
        let room_id = <&RoomId>::try_from(room_id_str).map_err(Self::js_error)?;
        let event_id = <&EventId>::try_from(event_id_str).map_err(Self::js_error)?;

        let room = self
            .client
            .get_room(room_id)
            .ok_or_else(|| JsValue::from_str("Room not found or user is not a member!"))?;

        room.send_single_receipt(
            ReceiptType::Read,
            ReceiptThread::Unthreaded,
            event_id.to_owned(),
        )
        .await
        .map_err(Self::js_error)?;

        Ok(())
    }
}
