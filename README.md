# Notification System with Redis Queue

This is a Rust-based notification system that accepts order requests through an API, pushes email jobs into Redis, and lets a worker send real emails asynchronously over SMTP.

![Architecture Diagram](./architecture.png)

## Architecture

- **API Server**: Accepts order requests, validates input, and creates email jobs
- **Redis Queue**: Stores email jobs for asynchronous processing
- **Worker**: Pops email jobs from Redis and sends them through SMTP

## Setup

### Prerequisites

1. Redis server running locally or accessible
2. Rust toolchain installed

### Environment Variables

- `REDIS_URL`: Redis connection URL (default: `redis://127.0.0.1:6379`)
- `SMTP_HOST`: SMTP server hostname used by the worker
- `SMTP_PORT`: SMTP server port used by the worker
- `SMTP_USERNAME`: SMTP username for authentication
- `SMTP_PASSWORD`: SMTP password for authentication
- `SMTP_FROM_EMAIL`: Sender email address used by the worker
- `SMTP_FROM_NAME`: Optional sender display name

### Local Configuration

This project loads variables automatically from a root `.env` file using `dotenvy`.

1. Copy `.env.example` to `.env` if needed.
2. Fill in your SMTP credentials.
3. Start the API and worker normally with `cargo run`.

### Running the System

1. **Start Redis** (if not already running):

   ```bash
   redis-server
   ```

2. **Configure `.env`**:

   ```bash
   REDIS_URL=redis://127.0.0.1:6379

   SMTP_HOST=sandbox.smtp.mailtrap.io
   SMTP_PORT=587
   SMTP_USERNAME=your-smtp-username
   SMTP_PASSWORD=your-smtp-password
   SMTP_FROM_EMAIL=orders@example.com
   SMTP_FROM_NAME=Order Bot
   ```

3. **Run the API Server**:

   ```bash
   cargo run -p api
   ```

   The server will start on `http://127.0.0.1:3000`

4. **Run the Worker** (in a separate terminal):
   ```bash
   cargo run -p worker
   ```

## Project Structure

```
notification-system/
├── api/                    # API server package
│   ├── src/
│   │   ├── lib.rs         # Library exports
│   │   ├── main.rs        # API server entry point
│   │   ├── handlers/      # HTTP request handlers
│   │   └── queue.rs       # Redis queue implementation
│   └── Cargo.toml
├── worker/                 # Worker process package
│   ├── src/
│   │   └── main.rs        # Worker entry point
│   └── Cargo.toml
├── shared/                 # Shared code (if needed)
├── Cargo.toml             # Workspace configuration
└── README.md
```

## API Endpoints

### Create Order

```bash
POST /orders
Content-Type: application/json

{
  "user_id": "user123",
  "product_id": "product456",
  "quantity": 2,
  "payment": "COMPLETED",
  "email": "customer@example.com"
}
```

### Health Check

```bash
GET /health
```

## How It Works

1. A client sends `POST /orders` with order details and the recipient email address.
2. The API validates the request and stores it in the in-memory database.
3. The API converts the order into an `EmailJob` and pushes it to the Redis queue `email_queue`.
4. The worker blocks on Redis, pops the next email job, and builds an SMTP message.
5. The worker sends the email to the client-provided address and logs the result.

## Queue Operations

The Redis queue implementation provides:

- `push_email_job(job)`: Add an email job to the queue

## Example Usage

1. Create an order:

   ```bash
   curl -X POST http://127.0.0.1:3000/orders \
     -H "Content-Type: application/json" \
     -d '{
       "user_id": "user123",
       "product_id": "product456",
       "quantity": 1,
       "payment": "COMPLETED",
       "email": "customer@example.com"
     }'
   ```

2. Watch the worker terminal to see the email job being delivered.

### Example Email Notification

The worker currently sends an order confirmation email in this format:

```text
Hello ketu101,

Your order has been created successfully.

Order ID: 853a0135-4bef-438f-923e-0e19dbe3b4cc
Product ID: 245kj452k35j2k3
Quantity: 1
Payment Status: INITIATED
```

## Testing Real Email Delivery

1. Put valid SMTP credentials into `.env`.
2. Start Redis with `redis-server`.
3. Run the worker with `cargo run -p worker`.
4. Run the API with `cargo run -p api`.
5. Send a `POST /orders` request using a real email address you control.
6. Confirm two things:
   - The worker logs `Email sent`
   - The email arrives in the inbox

For safe end-to-end testing, Mailtrap is a good first option because it captures real SMTP traffic without sending to external inboxes. Once that works, switch the same `.env` fields to your real provider credentials and test with an actual recipient address.

## Development

### Building Individual Packages

```bash
# Build API server
cargo build -p api

# Build worker
cargo build -p worker

# Build all packages
cargo build
```

### Testing

```bash
# Test API server
cargo test -p api

# Test worker
cargo test -p worker

# Test the whole workspace
cargo test
```

### Adding New Queue Types

To add new types to the queue:

1. Ensure the type implements `Serialize` and `Deserialize`
2. Add appropriate queue methods in `api/src/queue.rs`
3. Update the worker logic in `worker/src/main.rs` to handle the new type

### Monitoring

You can monitor the queue using Redis CLI:

```bash
# Check queue length
redis-cli LLEN email_queue

# View all items in queue
redis-cli LRANGE email_queue 0 -1
```

## Benefits of Separate Worker Process

1. **Scalability**: Worker can be scaled independently from the API
2. **Reliability**: If the worker crashes, the API continues accepting requests
3. **Resource Isolation**: Worker can be resource-intensive without affecting API performance
4. **Independent Deployment**: Worker can be deployed on separate machines

## Future Enhancements

- Add database persistence
- Implement retry logic for failed orders
- Add metrics and monitoring
- Support multiple queue types
- Add order status tracking
- Implement dead letter queue
- Add worker health checks
- Support multiple worker instances
