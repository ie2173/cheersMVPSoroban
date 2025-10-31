# Enhanced Ticket Office Contract - New Features Guide

## 🌐 Website & URL Storage Feature

The contract now supports storing website URLs, images, and social media links for events, making it perfect for promoting concerts, tours, and other events.

### New Data Structure: `EventMedia`

```rust
pub struct EventMedia {
    pub website_url: Option<String>,        // Main event/tour website
    pub image_url: Option<String>,          // Event poster/image URL
    pub video_url: Option<String>,          // Promotional video URL
    pub social_links: Vec<String>,          // Social media links array
}
```

### Usage Examples

#### Creating an Event with Media Links

```rust
let media = EventMedia {
    website_url: Some(String::from_str(&env, "https://myconcert.com")),
    image_url: Some(String::from_str(&env, "https://cdn.example.com/poster.jpg")),
    video_url: Some(String::from_str(&env, "https://youtube.com/watch?v=abc123")),
    social_links: vec![
        String::from_str(&env, "https://twitter.com/myband"),
        String::from_str(&env, "https://instagram.com/myband"),
        String::from_str(&env, "https://facebook.com/myband")
    ],
};

let event_id = contract.create_event(
    name,
    event_date,
    location,
    performers,
    description,
    ticket_types,
    media  // 👈 New media parameter
);
```

#### Updating Event Media (Admin Only)

```rust
// Event organizers can update media links
contract.update_event_media(
    caller,
    event_id,
    updated_media
);
```

#### Retrieving Event Media

```rust
let media = contract.get_event_media(event_id);
if let Some(website) = media.website_url {
    // Use the website URL
}
```

### URL Validation

The contract includes built-in URL validation:

- ✅ Must start with `http://` or `https://`
- ✅ Maximum length of 500 characters
- ✅ Prevents spam and malformed URLs
- ❌ Invalid URLs will cause transaction to fail

---

## 🔄 Proxy Pattern Implementation

The contract now implements a proxy pattern that enables:

- **Upgradeable contracts** - Deploy new versions without losing data
- **Secondary marketplace** - Built-in resale functionality
- **Future extensibility** - Add new features without migration

### Proxy Architecture

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   User Calls    │───▶│  Proxy Contract  │───▶│ Implementation  │
│                 │    │                  │    │   Contract      │
└─────────────────┘    └──────────────────┘    └─────────────────┘
                               │
                               ▼
                       ┌──────────────────┐
                       │     Storage      │
                       │                  │
                       └──────────────────┘
```

### Proxy Functions

#### Initialize Proxy (Contract Owner Only)

```rust
contract.init_proxy(caller, implementation_address);
```

#### Upgrade Implementation (Proxy Admin Only)

```rust
contract.upgrade_proxy(admin, new_implementation_address);
```

#### Check Current Implementation

```rust
let impl_address = contract.get_proxy_implementation();
let admin_address = contract.get_proxy_admin();
```

---

## 🏪 Secondary Market Features

The proxy pattern enables a built-in secondary marketplace where users can resell their tickets.

### Market Operations

#### Enable/Disable Marketplace (Contract Owner)

```rust
contract.set_marketplace_enabled(owner, true);  // Enable
contract.set_marketplace_enabled(owner, false); // Disable
```

#### List Tickets for Sale

```rust
contract.list_tickets_for_sale(
    seller,         // Seller's address
    event_id,       // Event ID
    ticket_type_index, // Which ticket type
    quantity,       // How many tickets
    price          // Price in USDC (per ticket)
);
```

#### Buy from Secondary Market

```rust
contract.buy_tickets_from_market(
    buyer,          // Buyer's address
    seller,         // Original seller's address
    event_id,       // Event ID
    ticket_type_index, // Ticket type
    quantity        // How many to buy
);
```

#### Cancel Sale Listing

```rust
contract.cancel_ticket_sale(
    seller,
    event_id,
    ticket_type_index
);
```

#### Check Sale Listings

```rust
let sale_info = contract.get_ticket_sale(seller, event_id, ticket_type_index);
if let Some(sale) = sale_info {
    println!("Price: {}, Quantity: {}", sale.price, sale.quantity);
}
```

### Market Protection Features

- ✅ **No self-trading** - Cannot buy your own tickets
- ✅ **Inventory control** - Tickets reserved when listed
- ✅ **Atomic transfers** - Payment and ticket transfer happen together
- ✅ **Admin control** - Marketplace can be disabled if needed
- ✅ **Price validation** - Prevents zero-price listings

---

## 🎯 Use Cases

### For Event Organizers

1. **Rich Event Pages**: Include website, images, videos
2. **Social Media Integration**: Link all social platforms
3. **Professional Branding**: High-quality poster images
4. **Tour Management**: Link to main tour website

### For Ticket Holders

1. **Secure Resale**: Built-in marketplace with smart contract protection
2. **Fair Pricing**: Market-driven pricing mechanism
3. **Easy Trading**: Simple list/buy/cancel operations
4. **No Intermediaries**: Direct peer-to-peer trading

### For Developers

1. **Future-Proof**: Proxy pattern allows upgrades
2. **Extensible**: Add new features without data migration
3. **Modular**: Secondary market can be enabled/disabled
4. **Clean API**: Simple functions for complex operations

---

## 🔐 Security & Access Control

### Admin Functions (Event Owner/Treasurer Only)

- `update_event_media()` - Update URLs and media links
- `comp_ticket()` - Issue complimentary tickets
- `lock_event()` - Lock/cancel events
- `withdraw_funds()` - Withdraw proceeds

### Contract Owner Functions

- `init_proxy()` - Initialize proxy system
- `set_marketplace_enabled()` - Control secondary market
- `unlock_event()` - Emergency unlock events

### Proxy Admin Functions

- `upgrade_proxy()` - Deploy new contract versions

### Public Functions

- `list_tickets_for_sale()` - List tickets for resale
- `buy_tickets_from_market()` - Buy from secondary market
- `cancel_ticket_sale()` - Cancel sale listings
- `get_event_media()` - View event media links

---

## 📊 Storage Efficiency

The enhanced contract maintains efficient storage:

```rust
// Original storage keys (unchanged)
Event(event_id) -> EventDetails           // Now includes media
EventBalance(event_id) -> i128
TicketBalance(user, event_id, type) -> u32

// New storage keys
ProxyImplementation -> Address            // Current implementation
ProxyAdmin -> Address                     // Proxy admin
MarketplaceEnabled -> bool                // Market toggle
TicketForSale(seller, event_id, type) -> TicketSale  // Sale listings
```

---

## 🚀 Deployment Strategy

### Phase 1: Core Features

Deploy with website/URL storage enabled:

```bash
stellar contract deploy --wasm ticket_office.wasm --source alice --network testnet
```

### Phase 2: Enable Marketplace

Initialize proxy and enable secondary market:

```bash
# Initialize proxy
stellar contract invoke --id CONTRACT_ID -- init_proxy --implementation CONTRACT_ID

# Enable marketplace
stellar contract invoke --id CONTRACT_ID -- set_marketplace_enabled --enabled true
```

### Phase 3: Future Upgrades

Deploy new implementation and upgrade:

```bash
# Deploy new version
NEW_CONTRACT=$(stellar contract deploy --wasm new_version.wasm)

# Upgrade proxy
stellar contract invoke --id ORIGINAL_CONTRACT -- upgrade_proxy --new_implementation $NEW_CONTRACT
```

---

## ⚡ Performance Benefits

- **No Breaking Changes**: Existing functions work unchanged
- **Backward Compatible**: Old events still function normally
- **Efficient Storage**: Media stored as optional fields
- **Gas Optimized**: URL validation prevents expensive operations
- **Scalable Design**: Proxy pattern supports unlimited upgrades

---

## 🧪 Testing

Run the enhanced test suite:

```bash
cargo test
```

Key test scenarios:

- ✅ Event creation with media links
- ✅ Media URL validation (valid/invalid)
- ✅ Secondary market operations
- ✅ Proxy initialization and upgrades
- ✅ Access control for all new functions
- ✅ Backward compatibility with existing events

---

## 🔮 Future Possibilities

With the proxy pattern in place, future upgrades could include:

1. **NFT Integration** - Convert tickets to transferable NFTs
2. **Dynamic Pricing** - Algorithm-based ticket pricing
3. **Loyalty Program** - Reward frequent attendees
4. **Multi-Event Passes** - Season tickets and bundles
5. **Analytics Dashboard** - Event performance metrics
6. **Payment Options** - Support for multiple tokens
7. **Escrow Services** - Protected high-value transactions
8. **Reputation System** - Seller/buyer ratings

All of these can be added through proxy upgrades without disrupting existing functionality!

---

## 📞 API Summary

### New Functions Added

```rust
// Media Management
create_event(..., media: EventMedia) -> u32
update_event_media(caller, event_id, media)
get_event_media(event_id) -> EventMedia

// Proxy Pattern
init_proxy(caller, implementation)
upgrade_proxy(caller, new_implementation)
get_proxy_implementation() -> Option<Address>
get_proxy_admin() -> Option<Address>

// Secondary Market
set_marketplace_enabled(caller, enabled)
list_tickets_for_sale(seller, event_id, ticket_type, quantity, price)
buy_tickets_from_market(buyer, seller, event_id, ticket_type, quantity)
cancel_ticket_sale(seller, event_id, ticket_type)
get_ticket_sale(seller, event_id, ticket_type) -> Option<TicketSale>
is_marketplace_enabled() -> bool
```

This enhanced contract provides a complete foundation for modern event ticketing with built-in media management, upgradability, and secondary market functionality! 🎉
