use crate::MatrixBridge;
use crate::types::{JsInvitedRoom, JsRoom};

use matrix_sdk::ruma::{
    RoomId, RoomOrAliasId, UserId,
    api::client::room::create_room::v3::Request as CreateRoomRequest,
    events::{InitialStateEvent, room::encryption::RoomEncryptionEventContent},
};
use wasm_bindgen::prelude::*;

pub(crate) async fn room_is_encrypted(room: &matrix_sdk::Room) -> bool {
    room.latest_encryption_state()
        .await
        .map(|state| state.is_encrypted())
        .unwrap_or(false)
}

#[wasm_bindgen]
impl MatrixBridge {
    // -------------------------
    // Create room
    // -------------------------

    #[wasm_bindgen]
    pub async fn create_room(&self, name: &str) -> Result<String, JsValue> {
        let mut request = CreateRoomRequest::new();

        request.name = Some(name.to_string());

        let room = self
            .client
            .create_room(request)
            .await
            .map_err(Self::js_error)?;

        Ok(room.room_id().to_string())
    }

    // -------------------------
    // Create encrypted room (atomic m.room.encryption initial_state)
    // -------------------------

    #[wasm_bindgen]
    pub async fn create_room_encrypted(&self, name: &str) -> Result<String, JsValue> {
        let mut request = CreateRoomRequest::new();
        request.name = Some(name.to_string());
        request.initial_state = vec![
            InitialStateEvent::with_empty_state_key(
                RoomEncryptionEventContent::with_recommended_defaults(),
            )
            .to_raw_any(),
        ];

        let room = self
            .client
            .create_room(request)
            .await
            .map_err(Self::js_error)?;

        Ok(room.room_id().to_string())
    }

    // -------------------------
    // Room encryption state
    // -------------------------

    #[wasm_bindgen]
    pub async fn is_room_encrypted(&self, room_id_str: &str) -> Result<bool, JsValue> {
        let room_id = <&RoomId>::try_from(room_id_str).map_err(Self::js_error)?;

        let Some(room) = self.client.get_room(room_id) else {
            return Ok(false);
        };

        Ok(room_is_encrypted(&room).await)
    }

    #[wasm_bindgen]
    pub async fn get_room_encryption_algorithm(
        &self,
        room_id_str: &str,
    ) -> Result<Option<String>, JsValue> {
        let room_id = <&RoomId>::try_from(room_id_str).map_err(Self::js_error)?;

        let Some(room) = self.client.get_room(room_id) else {
            return Ok(None);
        };

        if let Some(event) = room
            .get_state_event_static::<RoomEncryptionEventContent>()
            .await
            .ok()
            .flatten()
            && let Ok(deserialized) = event.deserialize()
        {
            return Ok(match deserialized {
                matrix_sdk::deserialized_responses::SyncOrStrippedState::Sync(ev) => ev
                    .as_original()
                    .map(|orig| orig.content.algorithm.to_string()),
                matrix_sdk::deserialized_responses::SyncOrStrippedState::Stripped(ev) => {
                    ev.content.algorithm.map(|alg| alg.to_string())
                }
            });
        }

        Ok(None)
    }

    // -------------------------
    // Join room
    // -------------------------

    #[wasm_bindgen]
    pub async fn join_room(&self, room_id_or_alias: &str) -> Result<String, JsValue> {
        let parsed = <&RoomOrAliasId>::try_from(room_id_or_alias).map_err(Self::js_error)?;

        let room = self
            .client
            .join_room_by_id_or_alias(parsed, &[])
            .await
            .map_err(Self::js_error)?;

        Ok(format!("Successfully joined: {}", room.room_id()))
    }

    // -------------------------
    // List joined rooms
    // -------------------------

    #[wasm_bindgen]
    pub async fn list_joined_rooms(&self) -> Result<String, JsValue> {
        let rooms = self.client.joined_rooms();

        let mut result = Vec::with_capacity(rooms.len());

        for room in rooms {
            result.push(JsRoom {
                room_id: room.room_id().to_string(),

                name: room
                    .display_name()
                    .await
                    .map_err(Self::js_error)?
                    .to_string(),
                is_encrypted: room_is_encrypted(&room).await,
            });
        }

        serde_json::to_string(&result).map_err(Self::js_error)
    }

    // -------------------------
    // List invited rooms
    // -------------------------

    #[wasm_bindgen]
    pub async fn list_invited_rooms(&self) -> Result<String, JsValue> {
        let rooms = self.client.invited_rooms();

        let mut result = Vec::with_capacity(rooms.len());

        for room in rooms {
            let invite_details = room.invite_details().await.ok();
            let inviter = invite_details
                .as_ref()
                .and_then(|details| details.inviter.as_ref())
                .map(|member| member.user_id().to_string());

            result.push(JsInvitedRoom {
                room_id: room.room_id().to_string(),
                name: room
                    .display_name()
                    .await
                    .map_err(Self::js_error)?
                    .to_string(),
                inviter,
                is_direct: room.is_direct().await.unwrap_or(false),
                is_encrypted: room_is_encrypted(&room).await,
            });
        }

        serde_json::to_string(&result).map_err(Self::js_error)
    }

    //
    // invite someone else
    //
    #[wasm_bindgen]
    pub async fn invite_user(
        &self,
        room_id_str: &str,
        user_id_str: &str,
    ) -> Result<String, JsValue> {
        let room_id = <&RoomId>::try_from(room_id_str).map_err(Self::js_error)?;

        let user_id = <&UserId>::try_from(user_id_str).map_err(Self::js_error)?;

        let room = self
            .client
            .get_room(room_id)
            .ok_or_else(|| JsValue::from_str("Room not found"))?;

        room.invite_user_by_id(user_id)
            .await
            .map_err(Self::js_error)?;

        Ok(format!("Invited {} to {}", user_id_str, room_id_str))
    }

    // -------------------------
    // Leave room
    // -------------------------

    #[wasm_bindgen]
    pub async fn leave_room(&self, room_id_str: &str) -> Result<String, JsValue> {
        let room_id = <&RoomId>::try_from(room_id_str).map_err(Self::js_error)?;

        let room = self
            .client
            .get_room(room_id)
            .ok_or_else(|| JsValue::from_str("Room not found"))?;

        room.leave().await.map_err(Self::js_error)?;

        Ok(format!("Successfully left room: {}", room_id_str))
    }
}
