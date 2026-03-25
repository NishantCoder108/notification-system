# Notification System with Redis Queue

This is a Rust-based notification system that uses Redis as a message queue for processing orders asynchronously.

## Architecture

- **API Server**: Handles HTTP requests and pushes orders to Redis queue
- **Redis Queue**: Stores orders for asynchronous processing  
- **Worker**: Separate process that processes orders from the queue

## Setup

### Prerequisites

1. Redis server running locally or accessible
2. Rust toolchain installed

### Environment Variables

- `REDIS_URL`: Redis connection URL (default: `redis://127.0.0.1:6379`)

### Running the System

1. **Start Redis** (if not already running):
   ```bash
   redis-server
   ```

2. **Run the API Server**:
   ```bash
   cargo run -p api
   ```
   The server will start on `http://127.0.0.1:3000`

3. **Run the Worker** (in a separate terminal):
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
  "payment": "COMPLETED"
}
```

### Health Check
```bash
GET /health
```

## How It Works

1. When an order is created via the API, it's:
   - Stored in the in-memory database
   - Pushed to the Redis queue (`order_queue`)

2. The worker process (running separately) continuously:
   - Pops orders from the queue
   - Processes them (simulated with a 2-second delay)
   - Logs the processing result

## Queue Operations

The Redis queue implementation provides:

- `push_order(order)`: Add an order to the queue
- `pop_order()`: Remove and return the next order from the queue
- `get_queue_length()`: Get the current queue size

## Example Usage

1. Create an order:
   ```bash
   curl -X POST http://127.0.0.1:3000/orders \
     -H "Content-Type: application/json" \
     -d '{
       "user_id": "user123",
       "product_id": "product456", 
       "quantity": 1,
       "payment": "COMPLETED"
     }'
   ```

2. Watch the worker terminal to see the order being processed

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
redis-cli LLEN order_queue

# View all items in queue
redis-cli LRANGE order_queue 0 -1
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
