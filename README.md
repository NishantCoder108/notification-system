# Notification System

Rust workspace implementing an incremental notification pipeline:

1. Client places an order with the backend.
2. Backend stores the order in memory and publishes `order.created` into Redis Streams.
3. Worker consumes the order event and simulates delivery through `websocket` and `email`.
4. Worker publishes `notification.processed` into Redis Streams.
5. Backend consumes that event, updates in-memory notification state, and broadcasts it over WebSocket.

## Services

- `backend`: HTTP API and WebSocket server
- `worker`: Redis Streams consumer/notification processor
- `redis`: message queue transport

## Run locally

Start Redis:

```bash
docker compose up -d
```

Run backend:

```bash
cargo run -p backend
```

Run worker in a second terminal:

```bash
cargo run -p worker
```

## API

Health check:

```bash
curl http://127.0.0.1:8080/health
```

Create order:

```bash
curl -X POST http://127.0.0.1:8080/orders \
  -H "content-type: application/json" \
  -d '{
    "customer_id": "customer-001",
    "customer_email": "customer@example.com",
    "item_name": "Mechanical Keyboard",
    "quantity": 1
  }'
```

Get order:

```bash
curl http://127.0.0.1:8080/orders/<order_id>
```

Get notification status:

```bash
curl http://127.0.0.1:8080/notifications/<order_id>
```

WebSocket endpoint:

```text
ws://127.0.0.1:8080/ws/notifications
```

Expected flow:

- `POST /orders` returns `201` with the order and an initial `pending` notification.
- After the worker processes the event, `GET /notifications/{order_id}` returns `delivered`.
- Any connected WebSocket client receives the processed notification event as JSON.

## Environment variables

- `REDIS_URL` default: `redis://127.0.0.1:6379`
- `BACKEND_HOST` default: `0.0.0.0`
- `BACKEND_PORT` default: `8080`
- `WORKER_NAME` default: random UUID-based worker name
