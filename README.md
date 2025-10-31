# Ticket Office - Soroban Smart Contract

This is a Soroban (Stellar) implementation of a ticketing system, converted from the original Solidity/EVM contract.

## Overview

This contract implements a decentralized event ticketing platform with the following features:

- **Event Creation**: Create events with multiple ticket types, pricing, and capacities
- **Ticket Sales**: Purchase tickets using USDC with automatic balance tracking
- **Complimentary Tickets**: Issue free ticket vouchers to specific users
- **Refund System**: Full refund capability when events are cancelled/locked
- **Fund Management**: Automated withdrawal with 5% platform fee
- **Access Control**: Owner and treasurer authorization for admin functions

## Key Differences from Solidity Version

### 1. **Token Standard**
- **Solidity**: Uses ERC1155 multi-token standard with dynamic contract creation
- **Soroban**: Uses a single contract with internal balance tracking per user/event/ticket-type
- Soroban's token standards work differently - this implementation uses the native token interface for USDC transfers

### 2. **Storage Architecture**
- **Solidity**: Uses nested mappings and creates separate ERC1155 contracts per event
- **Soroban**: Uses a key-value storage model with composite keys for efficient lookups
- Storage keys are defined as enums for type safety

### 3. **Authorization**
- **Solidity**: Uses `msg.sender` and `require()` statements
- **Soroban**: Uses `require_auth()` which integrates with Stellar accounts and supports advanced authorization like account abstraction

### 4. **Data Types**
- String handling is different - Soroban uses its own `String` type
- Amounts use `i128` instead of `uint256`
- Arrays are `Vec<T>` instead of dynamic arrays

### 5. **Reentrancy Protection**
- **Solidity**: Uses OpenZeppelin's ReentrancyGuard
- **Soroban**: Built-in protection at the protocol level, though best practices still apply

### 6. **Events/Logging**
- **Solidity**: Emits events that are indexed off-chain
- **Soroban**: Uses event publishing (not fully implemented in this version but can be added)

### 7. **Error Handling**
- **Solidity**: Uses `require()` with string messages
- **Soroban**: Uses custom error enums with numeric codes for gas efficiency

## Core Functions

### Initialization
```rust
initialize(contract_owner: Address, usdc_token: Address)
```
Must be called once to set up the contract with the platform owner and USDC token address.

### Event Management
```rust
create_event(
    name: String,
    event_date: u64,
    location: LocationDetails,
    performers: Vec<String>,
    description: String,
    ticket_types: Vec<TicketType>,
) -> u32
```
Creates a new event and returns its ID. Events must be at least 3 days in the future.

### Ticket Sales
```rust
purchase_ticket(
    buyer: Address,
    event_id: u32,
    ticket_type_index: u32,
    quantity: u32,
)
```
Purchases tickets using USDC. Automatically transfers payment and updates balances.

### Complimentary Tickets
```rust
comp_ticket(
    caller: Address,
    event_id: u32,
    recipient: Address,
    ticket_type_index: u32,
)
```
Issues a free ticket voucher (event owner/treasurer only).

```rust
redeem_comp(
    user: Address,
    event_id: u32,
    ticket_type_index: u32,
)
```
Redeems a complimentary ticket voucher.

### Refunds
```rust
issue_refund(user: Address, event_id: u32)
```
Issues a full refund when an event is locked/cancelled. Comped tickets are not eligible.

### Financial Operations
```rust
withdraw_funds(caller: Address, event_id: u32)
```
Withdraws event proceeds (95% to event owner, 5% platform fee). Must be at least 1 day after the event.

### Event Control
```rust
lock_event(caller: Address, event_id: u32)
unlock_event(caller: Address, event_id: u32)
```
Lock/unlock events (prevents sales, enables refunds).

### View Functions
```rust
get_event(event_id: u32) -> EventDetails
get_ticket_balance(user: Address, event_id: u32, ticket_type_index: u32) -> u32
get_event_balance(event_id: u32) -> i128
has_voucher(user: Address, event_id: u32, ticket_type_index: u32) -> bool
```

## Building and Testing

### Prerequisites
- Rust toolchain
- Soroban CLI
- Stellar testnet account

### Build
```bash
cargo build --target wasm32-unknown-unknown --release
```

### Test
```bash
cargo test
```

### Deploy to Testnet
```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/ticket_office.wasm \
  --source alice \
  --network testnet
```

## Usage Example

```bash
# Initialize the contract
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- \
  initialize \
  --contract_owner <OWNER_ADDRESS> \
  --usdc_token <USDC_TOKEN_ADDRESS>

# Create an event
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source alice \
  --network testnet \
  -- \
  create_event \
  --name "Summer Concert" \
  --event_date 1735689600 \
  --location '{"venue":"Stadium","city":"SF","country":"USA"}' \
  --performers '["Artist 1"]' \
  --description "An amazing concert" \
  --ticket_types '[{"name":"GA","price":50000000,"capacity":1000,"sold":0}]'
```

## Storage Structure

The contract uses the following storage pattern:

```
StorageKey::Event(event_id) -> EventDetails
StorageKey::EventBalance(event_id) -> i128
StorageKey::TicketBalance(user, event_id, ticket_type) -> u32
StorageKey::FreeVoucher(user, event_id, ticket_type) -> bool
StorageKey::Treasurer(event_id) -> Address
```

This provides efficient lookups and updates while maintaining data integrity.

## Security Considerations

1. **Authorization**: All sensitive functions require caller authentication via `require_auth()`
2. **Event Locking**: Prevents ticket sales after cancellation
3. **Refund Eligibility**: Tracks comped tickets separately to prevent refund abuse
4. **Time Locks**: Events must be created 3 days in advance, withdrawals 1 day after
5. **Balance Tracking**: All financial operations update balances atomically

## Limitations & Future Improvements

1. **Batch Operations**: Could add batch ticket purchasing
2. **Event Editing**: Limited editing capabilities (could be expanded)
3. **Secondary Market**: No transfer/resale functionality yet
4. **Events**: Could add comprehensive event publishing for off-chain indexing
5. **Dynamic URI**: Metadata/URI management could be enhanced
6. **Ticket Revocation**: Admin revoke function not yet implemented

## License

MIT

## Notes

This is a educational conversion demonstrating Soroban smart contract patterns. For production use:
- Add comprehensive error handling
- Implement full event system
- Add thorough testing including edge cases
- Conduct security audit
- Add access control for office open/close
- Implement proper metadata/URI management
