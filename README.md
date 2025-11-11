# Simple RFQ System

A simple Request for Quote (RFQ) system built in Rust with HTTP API

## Description

RFQ system allows clients to request quotes from market makers and execute trades at the best prices

### What this application does

- Create RFQ requests with instrument, side, and quantity
- Receive quotes from market makers
- Automatic best quote selection
- Trade execution
- RFQ and trade history tracking

## Running

```bash
cargo run
```

Server will start on `http://127.0.0.1:3000`

## API Endpoints

### 1. Create RFQ Request
**POST** `/rfq`

Request:
```json
{
  "instrument": "BTC/USDC",
  "side": "Buy",
  "quantity": 1
}
```

Response:
```json
{
  "rfq": {
    "id": "f47ac10b-58cc-4372-a567-0e02b2c3d479",
    "instrument": "BTC/USDC",
    "side": "Buy",
    "quantity": 1,
    "status": "Open"
  }
}
```

### 2. Get Open RFQs
**GET** `/rfq/open`

Returns list of all open RFQs awaiting quotes or execution

### 3. Get Specific RFQ
**GET** `/rfq/{rfq_id}`

Retrieve details of a specific RFQ by ID

### 4. Add Quote from Market Maker
**POST** `/rfq/{rfq_id}/quote`

Request:
```json
{
  "market_maker_id": "MM1",
  "price": 105200,
  "quantity": 1
}
```

### 5. Get All Quotes for RFQ
**GET** `/rfq/{rfq_id}/quotes`

Response includes all quotes and the best one:
```json
{
  "quotes": [...],
  "best_quote": {
    "id": "...",
    "rfq_id": "...",
    "market_maker_id": "MM2",
    "price": 105150,
    "quantity": 1
  }
}
```

### 6. Execute RFQ with Selected Quote
**POST** `/rfq/{rfq_id}/execute`

Request:
```json
{
  "quote_id": "e47ac10b-58cc-4372-a567-0e02b2c3d488"
}
```

### 7. Cancel RFQ
**POST** `/rfq/{rfq_id}/cancel`

Cancel an open RFQ before execution

### 8. Get All Trades
**GET** `/trades`

Returns all executed trades across all RFQs

### 9. Get Trades for Specific RFQ
**GET** `/rfq/{rfq_id}/trades`

Returns trades for a specific RFQ

## Example Workflow

### Typical RFQ Flow

1. **Client creates RFQ**
   - Request to buy 1 BTC for USDC (~$105,000)
   - POST `/rfq` with instrument, side, and quantity
   - Receives RFQ ID and status

2. **Market makers submit quotes**
   - MM1 quotes 105,200 USDC per BTC
   - MM2 quotes 105,150 USDC per BTC (better price)
   - MM3 quotes 105,300 USDC per BTC
   - POST `/rfq/{id}/quote` with their prices

3. **Client reviews quotes**
   - GET `/rfq/{id}/quotes` to see all quotes
   - System automatically identifies best quote (MM2 at 105,150)

4. **Client executes trade**
   - POST `/rfq/{id}/execute` with selected quote ID
   - Trade is created and RFQ is closed
   - Final trade: 1 BTC at 105,150 USDC

5. **Trade history**
   - GET `/trades` to view all executed trades
   - GET `/rfq/{id}/trades` for specific RFQ trades

## Testing

```bash
cargo test
```

The project includes unit tests for core RfqEngine logic:
- Creating and retrieving RFQs
- Adding quotes
- Selecting best quote for buy/sell
- Trade execution
- RFQ cancellation
- Error handling (closed RFQs, non-existent quotes, etc.)

## Technologies

- **Rust** - Systems programming language
- **Tokio** - Async runtime
- **Axum** - Web framework
- **Serde** - Serialization/deserialization
- **UUID** - Unique identifier generation
- **Tracing** - Structured logging

## Implementation Details

- Thread-safe state storage using `Arc<Mutex<>>`
- Automatic best quote selection (minimum price for buy, maximum for sell)
- RFQ status management (Open, Executed, Cancelled, Expired)
- Quote validation against RFQ
- Graceful shutdown on SIGINT/SIGTERM
- Comprehensive error handling with logging
- No panics in production code
