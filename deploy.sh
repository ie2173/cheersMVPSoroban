#!/bin/bash

# Soroban Ticket Office Deployment Script
# Usage: ./deploy.sh <network> <identity>
# Example: ./deploy.sh testnet alice

set -e

NETWORK=${1:-testnet}
IDENTITY=${2:-alice}

echo "🎫 Deploying Ticket Office to $NETWORK using identity $IDENTITY"
echo ""

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Step 1: Build
echo -e "${BLUE}📦 Building contract...${NC}"
cargo build --target wasm32-unknown-unknown --release
echo -e "${GREEN}✓ Build complete${NC}"
echo ""

# Step 2: Deploy
echo -e "${BLUE}🚀 Deploying to $NETWORK...${NC}"
CONTRACT_ID=$(stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/ticket_office.wasm \
  --source $IDENTITY \
  --network $NETWORK)

echo -e "${GREEN}✓ Contract deployed!${NC}"
echo -e "Contract ID: ${YELLOW}$CONTRACT_ID${NC}"
echo ""

# Save contract ID to file
echo $CONTRACT_ID > .contract_id
echo "Contract ID saved to .contract_id"
echo ""

# Step 3: Get addresses
echo -e "${BLUE}📋 Getting account information...${NC}"
OWNER_ADDRESS=$(stellar keys address $IDENTITY)
echo -e "Owner Address: ${YELLOW}$OWNER_ADDRESS${NC}"
echo ""

# Step 4: Initialize (you'll need to provide USDC address)
echo -e "${YELLOW}⚠️  Manual initialization required${NC}"
echo ""
echo "To initialize the contract, run:"
echo ""
echo -e "${BLUE}stellar contract invoke \\"
echo "  --id $CONTRACT_ID \\"
echo "  --source $IDENTITY \\"
echo "  --network $NETWORK \\"
echo "  -- \\"
echo "  initialize \\"
echo "  --contract_owner $OWNER_ADDRESS \\"
echo "  --usdc_token <USDC_TOKEN_ADDRESS>${NC}"
echo ""

# For testnet, provide the testnet USDC address
if [ "$NETWORK" = "testnet" ]; then
    echo "Testnet USDC token: CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA"
    echo ""
    echo "Or run this command directly:"
    echo ""
    echo -e "${GREEN}stellar contract invoke \\"
    echo "  --id $CONTRACT_ID \\"
    echo "  --source $IDENTITY \\"
    echo "  --network testnet \\"
    echo "  -- \\"
    echo "  initialize \\"
    echo "  --contract_owner $OWNER_ADDRESS \\"
    echo "  --usdc_token CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA${NC}"
fi

echo ""
echo -e "${GREEN}✨ Deployment complete!${NC}"
echo ""
echo "Next steps:"
echo "1. Initialize the contract (see command above)"
echo "2. Create your first event"
echo "3. See QUICKSTART.md for detailed usage"
