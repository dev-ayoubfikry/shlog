#!/bin/bash

set -e

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${YELLOW}Building shlog...${NC}"
cargo build --release

echo -e "${YELLOW}Installing binary to /usr/local/bin...${NC}"
# Check if /usr/local/bin exists, if not create it
if [ ! -d "/usr/local/bin" ]; then
    sudo mkdir -p /usr/local/bin
fi
sudo install -m 755 target/release/shlog /usr/local/bin/shlog

# Detect the user's shell
USER_SHELL=$(basename "$SHELL")

if [ "$USER_SHELL" = "zsh" ]; then
    RC_FILE="$HOME/.zshrc"
    HOOK_STRING='eval "$(shlog init zsh)"'
elif [ "$USER_SHELL" = "bash" ]; then
    RC_FILE="$HOME/.bashrc"
    HOOK_STRING='eval "$(shlog init bash)"'
else
    echo -e "${RED}Unsupported shell: $USER_SHELL.${NC}"
    echo "Please add the hook to your shell config manually."
    exit 0
fi

# Check if the hook is already in the config file to prevent duplicates
if grep -qF "$HOOK_STRING" "$RC_FILE"; then
    echo -e "${YELLOW}Hook already exists in $RC_FILE. Skipping injection.${NC}"
else
    echo -e "${YELLOW}Adding hook to $RC_FILE...${NC}"
    echo "" >> "$RC_FILE"
    echo "# shlog (shell-logger) hook" >> "$RC_FILE"
    echo "$HOOK_STRING" >> "$RC_FILE"
    echo -e "${GREEN}Hook added successfully.${NC}"
fi

echo ""
echo -e "${GREEN}✅ Installation complete!${NC}"
echo -e "Please restart your terminal or run: ${YELLOW}source $RC_FILE${NC}"
