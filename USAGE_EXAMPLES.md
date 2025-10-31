# Usage Examples - Enhanced Ticket Office Contract

## 🎵 Example 1: Music Tour with Full Media Integration

```bash
# Deploy the contract
CONTRACT_ID=$(stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/ticket_office.wasm \
  --source alice --network testnet)

# Initialize the contract
stellar contract invoke --id $CONTRACT_ID --source alice --network testnet -- \
  initialize \
  --contract_owner GBXYZ...ALICE \
  --usdc_token GDUSD...TOKEN

# Create a concert event with full media
stellar contract invoke --id $CONTRACT_ID --source alice --network testnet -- \
  create_event \
  --name "Summer Rock Festival 2024" \
  --event_date 1735689600 \
  --location '{"venue":"Madison Square Garden","city":"New York","country":"USA"}' \
  --performers '["The Rolling Stones","Foo Fighters","Arctic Monkeys"]' \
  --description "The biggest rock festival of the year featuring legendary performers" \
  --ticket_types '[
    {"name":"VIP","price":500000000,"capacity":100,"sold":0},
    {"name":"General Admission","price":150000000,"capacity":5000,"sold":0},
    {"name":"Balcony","price":75000000,"capacity":2000,"sold":0}
  ]' \
  --media '{
    "website_url":"https://summerrockfest2024.com",
    "image_url":"https://cdn.summerrockfest.com/poster-2024.jpg",
    "video_url":"https://youtube.com/watch?v=festival-trailer-2024",
    "social_links":[
      "https://twitter.com/summerrockfest",
      "https://instagram.com/summerrockfest",
      "https://facebook.com/summerrockfest2024",
      "https://tiktok.com/@summerrockfest"
    ]
  }'
```

## 🎭 Example 2: Theater Production with Updates

```bash
# Initial event creation (minimal media)
EVENT_ID=$(stellar contract invoke --id $CONTRACT_ID --source theater-owner --network testnet -- \
  create_event \
  --name "Hamilton on Broadway" \
  --event_date 1736294400 \
  --location '{"venue":"Richard Rodgers Theatre","city":"New York","country":"USA"}' \
  --performers '["Lin-Manuel Miranda","Phillipa Soo","Christopher Jackson"]' \
  --description "The revolutionary musical about Alexander Hamilton" \
  --ticket_types '[
    {"name":"Orchestra","price":300000000,"capacity":200,"sold":0},
    {"name":"Mezzanine","price":200000000,"capacity":150,"sold":0},
    {"name":"Balcony","price":100000000,"capacity":100,"sold":0}
  ]' \
  --media '{
    "website_url":"https://hamiltonmusical.com",
    "image_url":null,
    "video_url":null,
    "social_links":[]
  }')

# Later: Update with professional photos and videos
stellar contract invoke --id $CONTRACT_ID --source theater-owner --network testnet -- \
  update_event_media \
  --caller GBTHEAT...OWNER \
  --event_id $EVENT_ID \
  --media '{
    "website_url":"https://hamiltonmusical.com/broadway",
    "image_url":"https://assets.hamilton.com/broadway-poster-hires.jpg",
    "video_url":"https://youtube.com/watch?v=hamilton-broadway-preview",
    "social_links":[
      "https://twitter.com/hamiltonmusical",
      "https://instagram.com/hamiltonmusical",
      "https://facebook.com/hamiltonbroadway"
    ]
  }'
```

## 🏪 Example 3: Secondary Market Operations

```bash
# Enable the marketplace (contract owner only)
stellar contract invoke --id $CONTRACT_ID --source alice --network testnet -- \
  set_marketplace_enabled \
  --caller GBXYZ...ALICE \
  --enabled true

# User purchases tickets initially
stellar contract invoke --id $CONTRACT_ID --source bob --network testnet -- \
  purchase_ticket \
  --buyer GBBOB...USER \
  --event_id 0 \
  --ticket_type_index 1 \
  --quantity 2

# Later: Bob lists one ticket for resale
stellar contract invoke --id $CONTRACT_ID --source bob --network testnet -- \
  list_tickets_for_sale \
  --seller GBBOB...USER \
  --event_id 0 \
  --ticket_type_index 1 \
  --quantity 1 \
  --price 200000000  # 200 USDC (higher than original 150 USDC)

# Carol buys the resale ticket
stellar contract invoke --id $CONTRACT_ID --source carol --network testnet -- \
  buy_tickets_from_market \
  --buyer GBCAR...USER \
  --seller GBBOB...USER \
  --event_id 0 \
  --ticket_type_index 1 \
  --quantity 1

# Check if Bob still has tickets for sale
stellar contract invoke --id $CONTRACT_ID --network testnet -- \
  get_ticket_sale \
  --seller GBBOB...USER \
  --event_id 0 \
  --ticket_type_index 1
```

## 🔄 Example 4: Proxy Pattern for Upgrades

```bash
# Initialize the proxy system (contract owner only)
stellar contract invoke --id $CONTRACT_ID --source alice --network testnet -- \
  init_proxy \
  --caller GBXYZ...ALICE \
  --implementation $CONTRACT_ID

# Deploy a new version with additional features
NEW_CONTRACT=$(stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/ticket_office_v2.wasm \
  --source alice --network testnet)

# Upgrade to the new implementation (proxy admin only)
stellar contract invoke --id $CONTRACT_ID --source alice --network testnet -- \
  upgrade_proxy \
  --caller GBXYZ...ALICE \
  --new_implementation $NEW_CONTRACT

# Verify the upgrade
stellar contract invoke --id $CONTRACT_ID --network testnet -- \
  get_proxy_implementation
```

## 🎪 Example 5: Sports Event with Comprehensive Setup

```bash
# Sports stadium event with full setup
EVENT_ID=$(stellar contract invoke --id $CONTRACT_ID --source stadium --network testnet -- \
  create_event \
  --name "Super Bowl LVIII" \
  --event_date 1737408000 \
  --location '{"venue":"Allegiant Stadium","city":"Las Vegas","country":"USA"}' \
  --performers '["Kansas City Chiefs","San Francisco 49ers"]' \
  --description "The biggest game in American football - Super Bowl LVIII" \
  --ticket_types '[
    {"name":"Field Level","price":2000000000,"capacity":500,"sold":0},
    {"name":"Lower Bowl","price":1000000000,"capacity":15000,"sold":0},
    {"name":"Upper Bowl","price":500000000,"capacity":35000,"sold":0},
    {"name":"Standing Room","price":250000000,"capacity":5000,"sold":0}
  ]' \
  --media '{
    "website_url":"https://superbowl.nfl.com/2024",
    "image_url":"https://assets.nfl.com/superbowl-lviii-poster.jpg",
    "video_url":"https://youtube.com/watch?v=superbowl-2024-promo",
    "social_links":[
      "https://twitter.com/superbowl",
      "https://instagram.com/superbowl",
      "https://facebook.com/superbowl",
      "https://tiktok.com/@nfl"
    ]
  }')

# Set a treasurer for financial management
stellar contract invoke --id $CONTRACT_ID --source stadium --network testnet -- \
  set_treasurer \
  --caller GBSTAD...OWNER \
  --event_id $EVENT_ID \
  --treasurer GBFIN...TREASURER

# Issue complimentary tickets to VIPs
stellar contract invoke --id $CONTRACT_ID --source stadium --network testnet -- \
  comp_ticket \
  --caller GBSTAD...OWNER \
  --event_id $EVENT_ID \
  --recipient GBVIP...USER \
  --ticket_type_index 0  # Field Level VIP comp

# User redeems their comp ticket
stellar contract invoke --id $CONTRACT_ID --source vip-user --network testnet -- \
  redeem_comp \
  --user GBVIP...USER \
  --event_id $EVENT_ID \
  --ticket_type_index 0
```

## 🔍 Example 6: Querying Event Information

```bash
# Get complete event details including media
EVENT_DETAILS=$(stellar contract invoke --id $CONTRACT_ID --network testnet -- \
  get_event --event_id 0)

echo "Event Details: $EVENT_DETAILS"

# Get just the media information
EVENT_MEDIA=$(stellar contract invoke --id $CONTRACT_ID --network testnet -- \
  get_event_media --event_id 0)

echo "Media Links: $EVENT_MEDIA"

# Check user's ticket balance
TICKET_BALANCE=$(stellar contract invoke --id $CONTRACT_ID --network testnet -- \
  get_ticket_balance \
  --user GBBOB...USER \
  --event_id 0 \
  --ticket_type_index 1)

echo "User has $TICKET_BALANCE tickets"

# Check if marketplace is enabled
MARKETPLACE_STATUS=$(stellar contract invoke --id $CONTRACT_ID --network testnet -- \
  is_marketplace_enabled)

echo "Marketplace enabled: $MARKETPLACE_STATUS"

# Get event counter (total events created)
TOTAL_EVENTS=$(stellar contract invoke --id $CONTRACT_ID --network testnet -- \
  get_event_counter)

echo "Total events created: $TOTAL_EVENTS"
```

## 🎨 Example 7: Art Gallery Exhibition

```bash
# Art exhibition with rich media content
stellar contract invoke --id $CONTRACT_ID --source gallery --network testnet -- \
  create_event \
  --name "Van Gogh: Immersive Experience" \
  --event_date 1736380800 \
  --location '{"venue":"Modern Art Gallery","city":"Paris","country":"France"}' \
  --performers '["Digital Arts Collective","Van Gogh Estate"]' \
  --description "Step into the world of Vincent van Gogh with cutting-edge immersive technology" \
  --ticket_types '[
    {"name":"VIP Private Tour","price":80000000,"capacity":50,"sold":0},
    {"name":"Standard Entry","price":35000000,"capacity":500,"sold":0},
    {"name":"Student Discount","price":20000000,"capacity":200,"sold":0}
  ]' \
  --media '{
    "website_url":"https://vangogh-immersive.com",
    "image_url":"https://gallery.com/vangogh-experience-poster.jpg",
    "video_url":"https://vimeo.com/vangogh-preview-2024",
    "social_links":[
      "https://twitter.com/vangoghexp",
      "https://instagram.com/vangoghimmersive",
      "https://facebook.com/vangoghexhibition"
    ]
  }'
```

## 📱 Example 8: Mobile Integration Pattern

```javascript
// Example frontend integration (JavaScript/React)
class TicketOfficeService {
  constructor(contractId, network) {
    this.contractId = contractId;
    this.network = network;
  }

  async createEventWithMedia(eventData) {
    return await stellar.contract.invoke({
      id: this.contractId,
      fn: "create_event",
      args: {
        name: eventData.name,
        event_date: eventData.date,
        location: eventData.location,
        performers: eventData.performers,
        description: eventData.description,
        ticket_types: eventData.ticketTypes,
        media: {
          website_url: eventData.websiteUrl || null,
          image_url: eventData.imageUrl || null,
          video_url: eventData.videoUrl || null,
          social_links: eventData.socialLinks || [],
        },
      },
    });
  }

  async getEventWithMedia(eventId) {
    const [event, media] = await Promise.all([
      stellar.contract.invoke({
        id: this.contractId,
        fn: "get_event",
        args: { event_id: eventId },
      }),
      stellar.contract.invoke({
        id: this.contractId,
        fn: "get_event_media",
        args: { event_id: eventId },
      }),
    ]);

    return { ...event, media };
  }

  async listTicketForSale(seller, eventId, ticketType, quantity, price) {
    return await stellar.contract.invoke({
      id: this.contractId,
      fn: "list_tickets_for_sale",
      args: {
        seller,
        event_id: eventId,
        ticket_type_index: ticketType,
        quantity,
        price,
      },
      source: seller,
    });
  }
}
```

## 🚀 Production Deployment Checklist

```bash
# 1. Deploy to testnet first
CONTRACT_ID=$(stellar contract deploy --wasm ticket_office.wasm --source deployer --network testnet)

# 2. Initialize with production settings
stellar contract invoke --id $CONTRACT_ID --source deployer --network testnet -- \
  initialize \
  --contract_owner $PRODUCTION_OWNER \
  --usdc_token $MAINNET_USDC_TOKEN

# 3. Initialize proxy for upgradability
stellar contract invoke --id $CONTRACT_ID --source deployer --network testnet -- \
  init_proxy \
  --caller $PRODUCTION_OWNER \
  --implementation $CONTRACT_ID

# 4. Enable marketplace (optional)
stellar contract invoke --id $CONTRACT_ID --source owner --network testnet -- \
  set_marketplace_enabled \
  --caller $PRODUCTION_OWNER \
  --enabled true

# 5. Test all functions thoroughly
# 6. Deploy to mainnet using same commands with --network mainnet
```

## 📊 Monitoring and Analytics

```bash
# Monitor contract events and transactions
stellar contract events --id $CONTRACT_ID --network testnet

# Check contract storage efficiency
stellar contract storage --id $CONTRACT_ID --network testnet

# Verify contract implementation
stellar contract invoke --id $CONTRACT_ID --network testnet -- get_proxy_implementation
```

These examples demonstrate the full power of the enhanced ticket office contract with media integration, proxy upgradability, and secondary market functionality! 🎫✨
