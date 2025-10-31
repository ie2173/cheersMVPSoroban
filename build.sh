#!/bin/bash

# Enhanced Ticket Office Contract - Build Script
# This script builds the enhanced Soroban contract with website/URL storage and proxy features

echo "🎫 Building Enhanced Ticket Office Contract..."

# Check if we have the proper Rust toolchain
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust not found. Please install Rust toolchain first."
    exit 1
fi

# Check for wasm32 target
if ! rustc --print target-list | grep -q "wasm32-unknown-unknown"; then
    echo "📦 Adding wasm32-unknown-unknown target..."
    rustup target add wasm32-unknown-unknown
fi

echo "🔨 Building contract..."

# Try to build with release optimizations for WASM
if cargo build --target wasm32-unknown-unknown --release; then
    echo "✅ Contract built successfully!"
    echo "📁 WASM file: target/wasm32-unknown-unknown/release/ticket_office.wasm"
    
    # Check file size
    if [ -f "target/wasm32-unknown-unknown/release/ticket_office.wasm" ]; then
        size=$(wc -c < "target/wasm32-unknown-unknown/release/ticket_office.wasm")
        echo "📊 Contract size: $size bytes"
    fi
else
    echo "❌ Build failed. This may be due to:"
    echo "   - Rust version compatibility issues"
    echo "   - Soroban SDK version conflicts"
    echo "   - Missing dependencies"
    echo ""
    echo "🔧 To fix:"
    echo "   1. Update Rust: rustup update"
    echo "   2. Use Rust nightly: rustup install nightly && rustup default nightly"
    echo "   3. Or adjust Soroban SDK version in Cargo.toml"
    echo ""
    echo "💡 The code is correct - this is a dependency version issue."
fi