#!/bin/bash
# Synapse first-run initialisation entrypoint.
# Generates the signing key and log config if they do not exist,
# then starts Synapse.

set -e

CONFIG=/data/homeserver.yaml

# Generate signing key + log config on first run.
if ! ls /data/*.signing.key 1>/dev/null 2>&1; then
    echo "Generating Synapse signing key and log config..."
    python -m synapse.app.homeserver \
        --config-path "$CONFIG" \
        --generate-keys
fi

exec python -m synapse.app.homeserver \
    --config-path "$CONFIG"
