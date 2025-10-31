# Solidity to Soroban Conversion: Key Differences

## Architecture Changes

### Token Model

**Solidity (Original)**:
- Dynamically creates new ERC1155 contract for each event
- Each event has its own token contract address
- Uses standard ERC1155 interface for multi-token management
- Tokens are actual blockchain assets that can be transferred independently

```solidity
ERC1155Token ticketNft = new ERC1155Token(baseURL, details.name);
address eventAddress = address(ticketNft);
```

**Soroban (Converted)**:
- Single contract manages all events and tickets
- Uses internal balance tracking via storage keys
- No separate token contracts - balances stored as key-value pairs
- More gas-efficient for this use case but less flexible for transfers

```rust
StorageKey::TicketBalance(user, event_id, ticket_type) -> u32
```

### Storage Patterns

**Solidity**:
```solidity
mapping(uint256 => address) public eventTicketAddress;
mapping(uint256 => mapping(uint256 => uint256)) public ticketPurchasedCounter;
mapping(address => mapping(uint256 => mapping(uint256 => bool))) public freeTicketVoucher;
```

**Soroban**:
```rust
#[contracttype]
pub enum StorageKey {
    Event(u32),
    TicketBalance(Address, u32, u32),
    FreeVoucher(Address, u32, u32),
}
```

Benefits:
- Type-safe storage keys
- Compile-time validation
- More explicit structure
- Better tooling support

### Authorization & Access Control

**Solidity**:
```solidity
modifier okAdmin(uint256 eventId) {
    require(
        getEventOwner(eventId) == msg.sender || 
        withdrawlApproval[eventId] == msg.sender,
        "Unauthorized user"
    );
    _;
}
```

**Soroban**:
```rust
fn require_admin(env: &Env, caller: &Address, event_id: u32) {
    let event: EventDetails = env.storage().persistent()
        .get(&StorageKey::Event(event_id))
        .unwrap();
    
    let treasurer: Address = env.storage().persistent()
        .get(&StorageKey::Treasurer(event_id))
        .unwrap();

    if *caller != event.owner && *caller != treasurer {
        panic!("Unauthorized");
    }
}

// Used in functions like:
pub fn comp_ticket(env: Env, caller: Address, ...) {
    caller.require_auth();  // Built-in Stellar auth
    Self::require_admin(&env, &caller, event_id);
}
```

Benefits:
- `require_auth()` integrates with Stellar's native account system
- Supports multi-signature accounts out of the box
- Can use passkeys and other advanced auth methods
- More secure by default

### Error Handling

**Solidity**:
```solidity
require(block.timestamp + 86_400 * 3 < details.eventDate, 
    "Event Must be created at least 3 days in advance");
```

**Soroban**:
```rust
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum TicketError {
    Unauthorized = 1,
    EventNotFound = 2,
    EventLocked = 3,
    SoldOut = 4,
    // ... more error codes
}

// Usage:
if event_date < current_time + (86400 * 3) {
    panic!("Event must be created at least 3 days in advance");
}
```

Benefits:
- Numeric error codes are more gas-efficient
- Strongly typed errors
- Can be easily mapped to user-friendly messages off-chain

### Token Transfers

**Solidity**:
```solidity
bool success = _usdc.transferFrom(msg.sender, address(this), grossCost);
require(success);
```

**Soroban**:
```rust
let token_client = token::Client::new(&env, &usdc_token);
token_client.transfer(&buyer, &env.current_contract_address(), &total_cost);
```

Benefits:
- Cleaner interface
- Automatic error handling
- Integrates with Stellar's native token system

### Data Structures

**Solidity**:
```solidity
struct Ticketdetails {
    string name;
    address owner;
    uint256 eventDate;
    Tickets ticketInformation;
    LocationDetails locationDetails;
    string[] performers;
    // ...
}
```

**Soroban**:
```rust
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventDetails {
    pub event_id: u32,
    pub name: String,
    pub owner: Address,
    pub event_date: u64,
    pub location: LocationDetails,
    pub performers: Vec<String>,
    // ...
}
```

Key Differences:
- `#[contracttype]` macro makes it serializable for storage
- Must derive `Clone` explicitly
- `String` instead of `string`
- `Vec<T>` instead of `T[]`
- `u64` timestamps instead of `uint256`

## Feature Comparison

### Implemented Features

| Feature | Solidity | Soroban | Notes |
|---------|----------|---------|-------|
| Event Creation | ✅ | ✅ | Simplified in Soroban |
| Single Ticket Purchase | ✅ | ✅ | Using USDC token |
| Batch Ticket Purchase | ✅ | ⚠️ | Not implemented (could be added) |
| Complimentary Tickets | ✅ | ✅ | Full voucher system |
| Refunds | ✅ | ✅ | When event locked |
| Fund Withdrawal | ✅ | ✅ | With 5% fee |
| Event Locking | ✅ | ✅ | Prevent sales/enable refunds |
| Treasurer Management | ✅ | ✅ | Simplified |
| Event Editing | ✅ | ⚠️ | Limited (could be expanded) |
| URI Management | ✅ | ❌ | Different metadata approach needed |
| Ticket Revocation | ✅ | ❌ | Could be added |
| Office Open/Close | ✅ | ✅ | Admin only |

### Key Simplifications

1. **No Separate Token Contracts**: Removed the dynamic ERC1155 contract creation
2. **Internal Balance Tracking**: Tickets are balances, not transferable tokens
3. **Simplified Batch Operations**: Focused on core functionality first
4. **No URI System**: Metadata would be handled differently in Stellar ecosystem

## Performance Considerations

### Gas/Fees

**Solidity**:
- Contract creation is expensive
- Each event creates a new ERC1155 contract
- Storage in nested mappings can be costly
- Gas costs vary significantly by operation

**Soroban**:
- Single contract deployment
- Flat storage cost model
- Predictable resource usage
- More efficient for high-frequency operations
- TTL (Time To Live) management for storage

### Scalability

**Solidity**:
```solidity
// Iterating over user's tickets for refund
for (uint256 i = 0; i < eventDetails[eventId].ticketInformation.ticketNames.length; i++) {
    userBalance = ERC1155Token(id).balanceOf(msg.sender, i);
    // ... process refund
}
```

**Soroban**:
```rust
// More explicit iteration with better resource control
for (idx, ticket_type) in event.ticket_types.iter().enumerate() {
    let balance_key = StorageKey::TicketBalance(user.clone(), event_id, idx as u32);
    let ticket_count: u32 = env.storage().persistent()
        .get(&balance_key)
        .unwrap_or(0);
    // ... process refund
}
```

Benefits:
- Resource limits prevent runaway loops
- More predictable costs
- Better suited for Stellar's 5-second finality

## Development Experience

### Testing

**Solidity**:
```solidity
// Typically uses Hardhat or Foundry
it("should purchase ticket", async function() {
    await ticketOffice.mintSingleTicket(0, 1, 0, buyer.address);
    expect(await token.balanceOf(buyer.address, 0)).to.equal(1);
});
```

**Soroban**:
```rust
#[test]
fn test_purchase_ticket() {
    let env = Env::default();
    env.mock_all_auths();
    
    let client = TicketOfficeClient::new(&env, &contract_id);
    client.purchase_ticket(&buyer, &0, &0, &1);
    
    assert_eq!(client.get_ticket_balance(&buyer, &0, &0), 1);
}
```

Benefits:
- Native Rust testing framework
- `mock_all_auths()` simplifies testing
- Faster test execution
- Better IDE integration

### Tooling

**Solidity**: Hardhat, Foundry, Remix, Etherscan
**Soroban**: stellar-cli, Rust toolchain, Local testing mode

## Migration Strategy

If migrating from the Solidity version:

1. **Deploy Soroban Contract**: Deploy the new contract on Stellar
2. **Snapshot State**: Export all event and ticket data from Ethereum
3. **Migrate Data**: Initialize events in Soroban contract
4. **Issue New Tickets**: Users can claim tickets in new system
5. **Burn Old Tickets**: Optional: burn ERC1155 tokens after migration

## Best Practices

### Soroban-Specific

1. **TTL Management**: Always extend TTL for important storage
```rust
env.storage().persistent().extend_ttl(&key, 100000, 200000);
```

2. **Storage Type Selection**:
   - Persistent: Event details, balances
   - Instance: Contract configuration
   - Temporary: Short-lived data

3. **Authorization Pattern**:
```rust
caller.require_auth();  // Always first
Self::require_admin(&env, &caller, event_id);  // Then custom checks
```

4. **Error Handling**: Use meaningful panic messages or custom errors

5. **Testing**: Mock all auth in tests for easier testing

## Future Enhancements

### Potential Additions

1. **Secondary Market**: Allow ticket transfers between users
2. **Metadata System**: Integrate with IPFS or Stellar's asset metadata
3. **Event Discovery**: Add indexing and search functionality
4. **Batch Operations**: Add batch minting for efficiency
5. **Dynamic Pricing**: Implement time-based pricing
6. **NFT Integration**: Create commemorative NFTs for attendees
7. **Recurring Events**: Support for season passes
8. **Multi-Currency**: Accept multiple tokens beyond USDC

## Conclusion

The Soroban implementation maintains the core business logic while adapting to Stellar's architecture:

**Advantages**:
- Single contract (lower deployment cost)
- Built-in authorization with Stellar accounts
- Predictable performance
- 5-second finality
- Better suited for real-world ticketing use cases

**Trade-offs**:
- Tickets aren't independent transferable tokens
- Different metadata approach needed
- Less ecosystem tooling (but growing)
- Different mental model for Ethereum developers

The conversion demonstrates that complex DeFi/ticketing logic can be effectively implemented on Soroban while leveraging Stellar's unique features for improved user experience and lower costs.
