#!/bin/bash
set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

info() { echo -e "${GREEN}[INFO]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }
error() { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

# Check requirements
command -v cargo >/dev/null 2>&1 || error "Rust/Cargo not found. Install from https://rustup.rs"

INSTALL_DIR="${INSTALL_DIR:-$HOME/bin}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

info "Building perplexity-cli..."

# Build
if [ -f "$SCRIPT_DIR/Cargo.toml" ]; then
    cd "$SCRIPT_DIR"
    cargo build --release
    BINARY="$SCRIPT_DIR/target/release/perplexity-cli"
    SKILL_SOURCE="$SCRIPT_DIR/.claude/skills/perplexity-cli"
else
    error "Cargo.toml not found. Run from repository root."
fi

# Install binary
mkdir -p "$INSTALL_DIR"
cp "$BINARY" "$INSTALL_DIR/"
chmod +x "$INSTALL_DIR/perplexity-cli"

info "Binary installed to $INSTALL_DIR/perplexity-cli"

# Check PATH
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    warn "$INSTALL_DIR is not in PATH"
    echo ""
    echo "Add to your shell config:"
    echo "  export PATH=\"\$HOME/bin:\$PATH\""
    echo ""
fi

# Install Claude Skill
if [ -d "$SKILL_SOURCE" ]; then
    echo ""
    echo -e "${BLUE}Claude Code Skill Installation${NC}"
    echo ""
    echo "Where to install the perplexity-cli skill?"
    echo "  1) Global  (~/.claude/skills/) - Available in all projects"
    echo "  2) Local   (.claude/skills/)   - Current project only"
    echo "  3) Skip    - Don't install skill"
    echo ""
    read -p "Choice [1/2/3]: " -n 1 -r SKILL_CHOICE
    echo ""

    case $SKILL_CHOICE in
        1)
            SKILL_DEST="$HOME/.claude/skills/perplexity-cli"
            mkdir -p "$SKILL_DEST"
            cp -r "$SKILL_SOURCE/"* "$SKILL_DEST/"
            info "Skill installed globally: $SKILL_DEST"
            ;;
        2)
            SKILL_DEST=".claude/skills/perplexity-cli"
            mkdir -p "$SKILL_DEST"
            cp -r "$SKILL_SOURCE/"* "$SKILL_DEST/"
            info "Skill installed locally: $SKILL_DEST"
            ;;
        *)
            info "Skipped skill installation"
            ;;
    esac
fi

# Setup config
if [ -z "$PERPLEXITY_API_KEY" ] && [ ! -f "$HOME/Library/Application Support/perplexity-cli/config.toml" ] && [ ! -f "$HOME/.config/perplexity-cli/config.toml" ]; then
    echo ""
    read -p "Initialize API config now? [y/N] " -n 1 -r
    echo ""
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        "$INSTALL_DIR/perplexity-cli" config init
    else
        info "Run 'perplexity-cli config init' to configure"
    fi
fi

echo ""
info "Installation complete!"
echo ""
echo "Usage:"
echo "  perplexity-cli ask \"What is AI?\""
echo "  perplexity-cli search \"latest news\" --recency week"
echo "  perplexity-cli --help"
