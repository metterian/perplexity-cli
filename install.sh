#!/bin/bash
set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

info() { echo -e "${GREEN}[INFO]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
error() { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

# Check requirements
command -v cargo >/dev/null 2>&1 || error "Rust/Cargo not found. Install from https://rustup.rs"

INSTALL_DIR="${INSTALL_DIR:-$HOME/bin}"
REPO_URL="https://github.com/$(git config user.name 2>/dev/null || echo 'user')/perplexity-cli"

info "Building perplexity-cli..."

# Build
if [ -f "Cargo.toml" ]; then
    cargo build --release
    BINARY="target/release/perplexity-cli"
else
    # Clone and build if not in repo
    TEMP_DIR=$(mktemp -d)
    trap "rm -rf $TEMP_DIR" EXIT
    git clone "$REPO_URL" "$TEMP_DIR"
    cd "$TEMP_DIR"
    cargo build --release
    BINARY="target/release/perplexity-cli"
fi

# Install
mkdir -p "$INSTALL_DIR"
cp "$BINARY" "$INSTALL_DIR/"
chmod +x "$INSTALL_DIR/perplexity-cli"

info "Installed to $INSTALL_DIR/perplexity-cli"

# Check PATH
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    warn "$INSTALL_DIR is not in PATH"
    echo ""
    echo "Add to your shell config:"
    echo "  export PATH=\"\$HOME/bin:\$PATH\""
    echo ""
fi

# Setup config
if [ -z "$PERPLEXITY_API_KEY" ] && [ ! -f "$HOME/Library/Application Support/perplexity-cli/config.toml" ] && [ ! -f "$HOME/.config/perplexity-cli/config.toml" ]; then
    echo ""
    read -p "Initialize config now? [y/N] " -n 1 -r
    echo ""
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        "$INSTALL_DIR/perplexity-cli" config init
    else
        info "Run 'perplexity-cli config init' to configure"
    fi
fi

info "Installation complete!"
echo ""
echo "Usage:"
echo "  perplexity-cli ask \"What is AI?\""
echo "  perplexity-cli search \"latest news\" --recency week"
echo "  perplexity-cli --help"
