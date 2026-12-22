# CHANGELOG

## v0.1.7

- Add `create_room_encrypted(name)` with atomic `m.room.encryption` (`m.megolm.v1.aes-sha2`) `initial_state`.
- Add `create_direct_message_encrypted(user_id)` and `get_or_create_direct_message_encrypted(user_id)` with atomic `m.room.encryption` `initial_state`.
- Add `is_room_encrypted(room_id)` (returns `false` for unknown/left rooms) and `get_room_encryption_algorithm(room_id)`.
- Add `is_encrypted: bool` to `JsRoom`, `JsDirectMessage`, and `JsInvitedRoom`.

## v0.1.6

- Enable IndexedDB persistence via `indexeddb_store` in `MatrixBridge::init` (and add `MatrixBridge::init_with_store(homeserver_url, store_name)` for multi-account/tab store isolation).
- Add `list_invited_rooms()` returning `room_id`, `name`, `inviter`, and `is_direct`.
- Add `user_id()` getter on `MatrixBridge`.
- Add `is_initial_sync_complete()` getter and `on_sync_status(callback)` lifecycle callback (`initializing`, `connected`, `error`, `disconnected`).
- Fix `on_notification()` to resolve `client.user_id()` dynamically inside the event handler.
- Populate `info.mimetype` and `info.size` on `send_image()` and `send_file()`.
- Return only the raw `$event_id` string from `send_message()` (matching `send_image()` / `send_file()`).

## Earlier

- first release
