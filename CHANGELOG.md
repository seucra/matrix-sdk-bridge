# CHANGELOG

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
