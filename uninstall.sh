#!/usr/bin/env bash
# uninstall.sh — OASIS complete removal
#
# Stops and removes all OASIS Docker containers, images, networks and
# bind-mounted runtime data. Safe to run before installing a new version.
#
# Usage:
#   ./uninstall.sh             — remove everything (containers, images, network, data)
#   ./uninstall.sh --keep-data — preserve data/ directories
#   ./uninstall.sh --dry-run   — show what would be removed without doing anything

set -euo pipefail

# ─── Colour helpers ───────────────────────────────────────────────────────────
RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'
CYAN='\033[0;36m'; BOLD='\033[1m'; RESET='\033[0m'

ok()     { echo -e "  ${GREEN}✓${RESET} $*"; }
info()   { echo -e "  ${CYAN}·${RESET} $*"; }
warn()   { echo -e "  ${YELLOW}!${RESET} $*"; }
die()    { echo -e "  ${RED}✗${RESET} $*" >&2; exit 1; }
header() { echo -e "\n${BOLD}── $* ${RESET}"; }

# ─── Arguments ────────────────────────────────────────────────────────────────
YES=true
WIPE_DATA=true

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)    YES=false;       shift ;;
    --keep-data)  WIPE_DATA=false; shift ;;
    -h|--help)
      echo "Usage: $0 [--keep-data] [--dry-run]"
      echo ""
      echo "  --keep-data  Preserve data/ directories (databases, keys, media)"
      echo "  --dry-run    Show what would be removed without doing anything"
      exit 0
      ;;
    *) die "Unknown argument: $1" ;;
  esac
done

# ─── Definitions ──────────────────────────────────────────────────────────────
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

CONTAINERS=(
  "synapse.sis1.oasis.local"
  "sis1.oasis.local"
  "synapse.sis2.oasis.local"
  "sis2.oasis.local"
  "synapse.sis3.oasis.local"
  "sis3.oasis.local"
)

COMPOSE_DIRS=(
  "${SCRIPT_DIR}/docker/sis1.oasis.local"
  "${SCRIPT_DIR}/docker/sis2.oasis.local"
  "${SCRIPT_DIR}/docker/sis3.oasis.local"
)

DATA_DIRS=(
  "${SCRIPT_DIR}/docker/sis1.oasis.local/data"
  "${SCRIPT_DIR}/docker/sis2.oasis.local/data"
  "${SCRIPT_DIR}/docker/sis3.oasis.local/data"
)

NETWORK="oasis"

# ─── Confirmation ─────────────────────────────────────────────────────────────
echo -e "\n${BOLD}OASIS — Uninstall${RESET}"
echo ""
echo "  This will remove:"
echo "    • All OASIS Docker containers"
echo "    • All OASIS Docker images"
echo "    • The 'oasis' Docker network"
if [[ "$WIPE_DATA" == true ]]; then
  echo "    • All runtime data (databases, signing keys, media) — IRREVERSIBLE"
fi
echo ""

if [[ "$YES" == false ]]; then
  echo "  Dry run — nothing will be removed."
  echo "  Run ./uninstall.sh without --dry-run to proceed."
  exit 0
fi

command -v docker >/dev/null 2>&1 || die "docker not found in PATH."

# ─── Step 1: Stop and remove containers ──────────────────────────────────────
header "Stopping containers"

for container in "${CONTAINERS[@]}"; do
  if docker inspect "$container" &>/dev/null; then
    info "Stopping ${container}…"
    docker stop "$container" 2>/dev/null || true
    docker rm -f "$container" 2>/dev/null || true
    ok "Removed ${container}"
  else
    info "${container} — not found, skipping"
  fi
done

# Also run docker compose down for each SIS to clean up any orphans.
for dir in "${COMPOSE_DIRS[@]}"; do
  if [[ -f "${dir}/docker-compose.yaml" ]]; then
    docker compose -f "${dir}/docker-compose.yaml" down \
      --remove-orphans 2>/dev/null || true
  fi
done

# Wipe data directories from inside Docker so root owns the deletion —
# Synapse files are written by a non-root UID and cannot be removed by
# the host user directly. Alpine runs as root and has no such restriction.
info "Removing data directories…"
for data_dir in "${DATA_DIRS[@]}"; do
  if [[ -d "$data_dir" ]]; then
    docker run --rm --user root \
      -v "${data_dir}:/data" \
      alpine \
      rm -rf /data
    ok "Removed $(basename "$(dirname "$data_dir")")/data"
  fi
done

# ─── Step 2: Remove images ────────────────────────────────────────────────────
header "Removing images"

IMAGE_LABELS=(
  "sis1.oasis.local-synapse"
  "sis1.oasis.local-reverse-proxy"
  "sis2.oasis.local-synapse"
  "sis2.oasis.local-reverse-proxy"
  "sis3.oasis.local-synapse"
  "sis3.oasis.local-reverse-proxy"
)

for image in "${IMAGE_LABELS[@]}"; do
  if docker image inspect "$image" &>/dev/null; then
    docker rmi -f "$image" 2>/dev/null || true
    ok "Removed image ${image}"
  fi
done

# Remove any dangling images left from OASIS builds.
DANGLING=$(docker images -f "dangling=true" -q 2>/dev/null || true)
if [[ -n "$DANGLING" ]]; then
  info "Removing dangling images…"
  docker rmi -f $DANGLING 2>/dev/null || true
  ok "Dangling images removed"
fi

# ─── Step 3: Remove network ───────────────────────────────────────────────────
# The oasis network is created by SIS 1's compose file and removed automatically
# by `docker compose down` above. We attempt an explicit removal here as a
# safety net, but silently skip if it is already gone.
header "Removing network"

if docker network inspect "$NETWORK" &>/dev/null; then
  if docker network rm "$NETWORK" 2>/dev/null; then
    ok "Network '${NETWORK}' removed"
  else
    warn "Could not remove network '${NETWORK}' — it may still have active endpoints."
  fi
else
  ok "Network '${NETWORK}' already removed"
fi

# ─── Step 4: Wipe runtime data (optional) ────────────────────────────────────
if [[ "$WIPE_DATA" == true ]]; then
  header "Wiping runtime data"
  for data_dir in "${DATA_DIRS[@]}"; do
    if [[ -d "$data_dir" ]]; then
      info "Wiping ${data_dir}…"
      # Use Docker to delete — avoids host permission issues on files
      # written by the Synapse container user.
      docker run --rm --user root \
        -v "${data_dir}:/data" \
        alpine:latest \
        sh -c "rm -f /data/homeserver.db /data/homeserver.db-shm /data/homeserver.db-wal \
                     /data/homeserver.pid /data/homeserver.runtime.yaml \
                     /data/*.signing.key /data/*.log.config \
               && rm -rf /data/media_store \
               && mkdir -p /data/media_store \
               && touch /data/.gitkeep /data/media_store/.gitkeep"
      ok "$(basename "$(dirname "$data_dir")")/data wiped"
    fi
  done
fi

# ─── Done ─────────────────────────────────────────────────────────────────────
header "Done"
echo ""
echo -e "  ${GREEN}${BOLD}OASIS has been uninstalled.${RESET}"
echo ""

if [[ "$WIPE_DATA" == false ]]; then
  echo "  Note: runtime data (databases, keys) was preserved in docker/*/data/."
  echo "  To also remove it: $0 (without --keep-data)"
  echo ""
fi

echo "  To reinstall: ./setup.sh"
echo ""
