# Pub/Sub API

Concepts: [Realtime](../concepts/realtime.md)

Base: `/api/pubsub` — REST routes and topic streams require a JWT.

## Topics

### `GET /api/pubsub/topics`

List topics: `[{id, name, created_at}]`.

### `POST /api/pubsub/topics`

**Body** `{"name": "orders"}` → `201` with the `PubSubTopic`. Fires
`pubsub.topic.create`.

### `GET /api/pubsub/topics/{name}`

Fetch one topic by name. `404` if missing.

### `DELETE /api/pubsub/topics/{name}`

`204`. Fires `pubsub.topic.delete`.

## Messages

### `GET /api/pubsub/topics/{name}/messages`

Message history for a topic (array of `PubSubMessage`, newest first):

```json
{ "id": "...", "topic_id": "...", "body": "...", "created_at": "..." }
```

### `POST /api/pubsub/topics/{name}/messages`

Publish.

**Body** `{"body": "order #123 shipped"}` — `body` required (`400` if empty).

**Response `201`** — the `PubSubMessage`. Broadcasts to authenticated SSE
clients subscribed to that topic and fires `pubsub.message.create`.

## `GET /api/pubsub/{name}/stream` — SSE

Authenticated server-sent stream scoped to topic `{name}`. The topic must exist
(`404` otherwise), and messages published to that topic arrive as:

```text
data: {"id":"...","topic_id":"...","body":"...","created_at":"..."}
```

> The `{name}` path segment selects the topic. Messages for other topics are not
> sent on this stream; use `topic_id` in the payload when a client consumes
> multiple topic streams.
