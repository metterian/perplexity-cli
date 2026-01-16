#!/bin/bash

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

info() { echo -e "${GREEN}[INFO]${NC} $1"; }
warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }

INSTALL_DIR="${INSTALL_DIR:-$HOME/bin}"
BINARY="$INSTALL_DIR/perplexity-cli"

# Config paths
CONFIG_MACOS="$HOME/Library/Application Support/perplexity-cli"
CONFIG_LINUX="$HOME/.config/perplexity-cli"

# Skill paths
SKILL_GLOBAL="$HOME/.claude/skills/perplexity-cli"
SKILL_LOCAL=".claude/skills/perplexity-cli"

echo "perplexity-cli Uninstaller"
echo "=========================="
echo ""

# Remove binary
if [ -f "$BINARY" ]; then
    read -p "Remove binary ($BINARY)? [y/N] " -n 1 -r
    echo ""
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        rm -f "$BINARY"
        info "Removed binary"
    fi
else
    warn "Binary not found: $BINARY"
fi

# Remove config
CONFIG_PATH=""
if [ -d "$CONFIG_MACOS" ]; then
    CONFIG_PATH="$CONFIG_MACOS"
elif [ -d "$CONFIG_LINUX" ]; then
    CONFIG_PATH="$CONFIG_LINUX"
fi

if [ -n "$CONFIG_PATH" ]; then
    echo ""
    read -p "Remove config ($CONFIG_PATH)? [y/N] " -n 1 -r
    echo ""
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        rm -rf "$CONFIG_PATH"
        info "Removed config"
    fi
fi

# Remove global skill
if [ -d "$SKILL_GLOBAL" ]; then
    echo ""
    read -p "Remove global skill ($SKILL_GLOBAL)? [y/N] " -n 1 -r
    echo ""
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        rm -rf "$SKILL_GLOBAL"
        info "Removed global skill"
    fi
fi

# Remove local skill
if [ -d "$SKILL_LOCAL" ]; then
    echo ""
    read -p "Remove local skill ($SKILL_LOCAL)? [y/N] " -n 1 -r
    echo ""
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        rm -rf "$SKILL_LOCAL"
        info "Removed local skill"
    fi
fi

echo ""
info "Uninstall complete!"
