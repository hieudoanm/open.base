# WebSockets API

Concepts: [Realtime](../concepts/realtime.md)

The socket itself is **not** under `/api` — it upgrades at `GET /ws`.
Connection/message audit endpoints below are REST and require normal API auth.

## `GET /ws` — connect

Realtime record subscriptions are authenticated. Because browser clients cannot
set an `Authorization` header during upgrade, authenticate with an ordered first
frame after the socket opens:

```js
const ws = new WebSocket('ws://localhost:8080/ws');
ws.addEventListener('open', () => {
  ws.send(JSON.stringify({ action: 'auth', token: accessToken }));
});
```

Native clients may instead authenticate immediately after connecting:

```json
{ "action": "auth", "token": "eyJhbGciOi..." }
```

Successful frame auth returns `{ "type": "auth", "status": "ok" }`. Tokens are
validated against the server-side session store, so revoked sessions stop
passing authorization checks. Connecting anonymously is still possible, but
record subscriptions and private channels are rejected.

Every connection and inbound frame is recorded in `ws_connections` /
`ws_messages` for audit.

## Authorized record subscriptions

```json
{ "action": "subscribe", "collection": "posts" }
{ "action": "subscribe", "collection": "*" }
{ "action": "subscribe", "collection": "posts", "filter": "views > 50" }
{ "action": "unsubscribe", "collection": "posts" }
```

Rules enforced before delivery:

1. the socket must be authenticated;
2. the user needs `viewer` permission on the collection;
3. the collection `list_rule`/`view_rule` is evaluated per recipient and row;
4. schema field `read_rule`s remove protected fields from the per-recipient
   payload;
5. the subscription `filter` is evaluated with `@request.auth` populated;
6. for update/delete events both the new and old row must be visible.

Events use this shape:

```json
{
  "type": "record",
  "action": "create",
  "collection": "posts",
  "record": { "id": "...", "data": {} }
}
```

`action` is `create`, `update` or `delete`; update/delete events also carry
`oldRecord` with the same field-level masking applied.

Errors are sent as frames instead of closing the socket:

```json
{ "type": "error", "action": "subscribe", "error": "insufficient permissions" }
```

## Presence and channels

```json
{ "action": "presence_join", "channel": "room-1" }
{ "action": "presence", "channel": "room-1", "state": { "cursor": { "x": 10 } } }
{ "action": "presence_leave", "channel": "room-1" }
```

Members receive `{ "type": "presence", "action": "join"|"state"|"leave" }`.
Disconnects broadcast `leave` automatically.

Channel broadcast frames require channel membership:

```json
{ "action": "broadcast", "channel": "room-1", "data": { "text": "hello" } }
```

Members receive `{ "type": "broadcast", "channel", "client", "data" }`.

Channels beginning with `private:` require an authenticated socket for presence
and broadcast. Public channels remain available for collaborative ephemeral
data; never place sensitive record payloads in public channels.

## REST audit/control endpoints

### `GET /api/websockets`

List active and recently closed connections with remote metadata, timestamps and
`is_active`.

### `GET /api/websockets/{id}` / `DELETE /api/websockets/{id}`

Fetch or disconnect/remove one connection record.

### `POST /api/websockets/{id}/send`

Push a text frame to one active connection:

```json
{ "content": "hello client" }
```

### `POST /api/websockets/broadcast`

Push a raw text frame to every connected client. This is an administrative
control-plane operation and is separate from authorized record broadcasts.

### `GET /api/websockets/{id}/messages`

Message history for one connection.

### `GET /api/websockets/messages`

Global message history across all connections.
