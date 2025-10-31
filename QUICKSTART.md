# Quick Start Guide - Soroban Ticket Office

## Setup (5 minutes)

### 1. Install Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add wasm target
rustup target add wasm32-unknown-unknown

# Install Stellar CLI
cargo install --locked stellar-cli --features opt
```

### 2. Create Testnet Identity

```bash
# Generate a new identity
stellar keys generate alice --network testnet

# Fund the account
stellar keys fund alice --network testnet
```

### 3. Build the Contract

```bash
cd ticket_office

# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Optimize the wasm (optional)
stellar contract optimize \
  --wasm target/wasm32-unknown-unknown/release/ticket_office.wasm
```

## Deploy (2 minutes)

```bash
# Deploy to testnet
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/ticket_office.wasm \
  --source alice \
  --network testnet \
  --alias ticket_office

# Save the contract ID that's printed
# Example: CBGT2UJIHRRTPYZUEG3R7YWZO3CQQWJWFWX5FMQXPPF2QKIW6XYKFNBP
```

## Initialize (1 minute)

You'll need a USDC token address on testnet. For this guide, we'll use the testnet USDC:

```bash
# Initialize the contract
stellar contract invoke \
  --id ticket_office \
  --source alice \
  --network testnet \
  -- \
  initialize \
  --contract_owner <YOUR_ALICE_ADDRESS> \
  --usdc_token <TESTNET_USDC_ADDRESS>
```

## Create Your First Event (2 minutes)

```bash
# Create an event happening in 7 days
stellar contract invoke \
  --id ticket_office \
  --source alice \
  --network testnet \
  -- \
  create_event \
  --name "Summer Music Festival" \
  --event_date $(($(date +%s) + 604800)) \
  --location '{"venue":"Golden Gate Park","city":"San Francisco","country":"USA"}' \
  --performers '["The Starlights","DJ Nova","Acoustic Souls"]' \
  --description "A three-day music festival featuring local and international artists" \
  --ticket_types '[
    {"name":"Early Bird","price":75000000,"capacity":500,"sold":0},
    {"name":"General Admission","price":100000000,"capacity":2000,"sold":0},
    {"name":"VIP","price":250000000,"capacity":100,"sold":0}
  ]'
```

This creates an event with:
- Early Bird: $75 USDC (500 tickets)
- General Admission: $100 USDC (2000 tickets)  
- VIP: $250 USDC (100 tickets)

## View Event Details

```bash
# Get event details (event_id 0 for first event)
stellar contract invoke \
  --id ticket_office \
  --source alice \
  --network testnet \
  -- \
  get_event \
  --event_id 0
```

## Purchase Tickets

```bash
# First, approve USDC spending (if needed)
stellar contract invoke \
  --id <USDC_TOKEN> \
  --source bob \
  --network testnet \
  -- \
  approve \
  --from <BOB_ADDRESS> \
  --spender <CONTRACT_ADDRESS> \
  --amount 100000000

# Purchase 1 General Admission ticket (ticket_type_index 1)
stellar contract invoke \
  --id ticket_office \
  --source bob \
  --network testnet \
  -- \
  purchase_ticket \
  --buyer <BOB_ADDRESS> \
  --event_id 0 \
  --ticket_type_index 1 \
  --quantity 1

# Check balance
stellar contract invoke \
  --id ticket_office \
  --source bob \
  --network testnet \
  -- \
  get_ticket_balance \
  --user <BOB_ADDRESS> \
  --event_id 0 \
  --ticket_type_index 1
```

## Issue Complimentary Tickets

```bash
# Give a free VIP ticket to a special guest
stellar contract invoke \
  --id ticket_office \
  --source alice \
  --network testnet \
  -- \
  comp_ticket \
  --caller <ALICE_ADDRESS> \
  --event_id 0 \
  --recipient <GUEST_ADDRESS> \
  --ticket_type_index 2
```

## Cancel Event & Issue Refunds

```bash
# Lock the event (prevents sales, enables refunds)
stellar contract invoke \
  --id ticket_office \
  --source alice \
  --network testnet \
  -- \
  lock_event \
  --caller <ALICE_ADDRESS> \
  --event_id 0

# Users can now request refunds
stellar contract invoke \
  --id ticket_office \
  --source bob \
  --network testnet \
  -- \
  issue_refund \
  --user <BOB_ADDRESS> \
  --event_id 0
```

## Withdraw Funds (After Event)

```bash
# Wait until 1 day after the event, then:
stellar contract invoke \
  --id ticket_office \
  --source alice \
  --network testnet \
  -- \
  withdraw_funds \
  --caller <ALICE_ADDRESS> \
  --event_id 0
```

This automatically:
- Transfers 95% of proceeds to event owner
- Takes 5% platform fee
- Locks the event

## Common Commands

### Check Event Counter
```bash
stellar contract invoke \
  --id ticket_office \
  --source alice \
  --network testnet \
  -- \
  get_event_counter
```

### Check Event Balance
```bash
stellar contract invoke \
  --id ticket_office \
  --source alice \
  --network testnet \
  -- \
  get_event_balance \
  --event_id 0
```

### Check Comp Voucher
```bash
stellar contract invoke \
  --id ticket_office \
  --source alice \
  --network testnet \
  -- \
  has_voucher \
  --user <USER_ADDRESS> \
  --event_id 0 \
  --ticket_type_index 2
```

## Testing Locally

```bash
# Run the test suite
cd ticket_office
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_create_event -- --nocapture
```

## Troubleshooting

### "Already initialized" error
Contract was already initialized. Each contract can only be initialized once.

### "Ticket office is closed" error  
The contract owner has closed the ticket office. Contact the platform admin.

### "Event must be created at least 3 days in advance"
Your event_date is too soon. Use a timestamp at least 3 days (259200 seconds) in the future.

### "Sold out" error
The ticket type has reached capacity. Try a different ticket type.

### "Unauthorized" error
You're not the event owner or treasurer for this operation.

## Price Calculations

USDC uses 6 decimals, so:
- $1 USDC = 1_000_000
- $50 USDC = 50_000_000
- $100 USDC = 100_000_000
- $250 USDC = 250_000_000

## Next Steps

1. **Frontend Integration**: Build a web UI using @stellar/stellar-sdk
2. **Event Discovery**: Create an indexer to list all events
3. **Notifications**: Send email/SMS when tickets purchased
4. **QR Codes**: Generate QR codes for ticket verification
5. **Analytics**: Track sales, popular ticket types, revenue

## Resources

- [Soroban Documentation](https://developers.stellar.org/docs/build/smart-contracts)
- [Stellar CLI Reference](https://developers.stellar.org/docs/tools/stellar-cli)
- [Soroban Examples](https://github.com/stellar/soroban-examples)
- [Stellar Discord](https://discord.gg/stellardev)

Happy ticketing! 🎫
