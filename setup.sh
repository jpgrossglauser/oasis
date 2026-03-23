#!/usr/bin/env bash
# setup.sh — OASIS environment setup and reset
#
# Stops and removes all SIS containers, wipes all runtime data,
# rebuilds and starts fresh, then registers system accounts.
#
# Usage:
#   ./setup.sh              — full reset of all three SIS
#   ./setup.sh --sis 1      — reset only SIS 1
#   ./setup.sh --no-build   — skip docker compose build (faster)

set -euo pipefail

# ─── Colour helpers ───────────────────────────────────────────────────────────
RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'
CYAN='\033[0;36m'; BOLD='\033[1m'; RESET='\033[0m'

ok()     { echo -e "  ${GREEN}✓${RESET} $*"; }
info()   { echo -e "  ${CYAN}·${RESET} $*"; }
warn()   { echo -e "  ${YELLOW}!${RESET} $*"; }
die()    { echo -e "  ${RED}✗${RESET} $*" >&2; exit 1; }
header() { echo -e "\n${BOLD}── $* ${RESET}"; }

# ─── Argument parsing ─────────────────────────────────────────────────────────
BUILD=true
TARGET_SIS=()

while [[ $# -gt 0 ]]; do
  case "$1" in
    --no-build) BUILD=false; shift ;;
    --sis)      shift; TARGET_SIS+=("$1"); shift ;;
    -h|--help)  echo "Usage: $0 [--sis 1|2|3] [--no-build]"; exit 0 ;;
    *)          die "Unknown argument: $1" ;;
  esac
done

[[ ${#TARGET_SIS[@]} -eq 0 ]] && TARGET_SIS=(1 2 3)

# ─── Environment ──────────────────────────────────────────────────────────────
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ENV_FILE="${SCRIPT_DIR}/.env"

if [[ -f "$ENV_FILE" ]]; then
  set -o allexport; source "$ENV_FILE"; set +o allexport
  ok "Loaded .env"
else
  warn ".env not found — copy .env.example to .env and set your passwords."
fi

ADMIN_USERNAME="${OASIS_ADMIN_USERNAME:-root}"
ADMIN_PASSWORD="${OASIS_ADMIN_PASSWORD:-}"
DEFAULT_PASSWORD="${OASIS_DEFAULT_PASSWORD:-}"

[[ -z "$ADMIN_PASSWORD"  || "$ADMIN_PASSWORD"  == "changeme" ]] && \
  die "OASIS_ADMIN_PASSWORD is not set or is still 'changeme'. Edit .env first."
[[ -z "$DEFAULT_PASSWORD" || "$DEFAULT_PASSWORD" == "changeme" ]] && \
  die "OASIS_DEFAULT_PASSWORD is not set or is still 'changeme'. Edit .env first."

# ─── Dependency check ─────────────────────────────────────────────────────────
command -v docker >/dev/null 2>&1 || die "docker not found in PATH."
ok "Docker $(docker version --format '{{.Server.Version}}' 2>/dev/null) found."

# ─── SIS definitions ──────────────────────────────────────────────────────────
declare -A SIS_DIR SIS_HOSTNAME SIS_PORT
SIS_DIR[1]="${SCRIPT_DIR}/docker/sis1.oasis.local"
SIS_DIR[2]="${SCRIPT_DIR}/docker/sis2.oasis.local"
SIS_DIR[3]="${SCRIPT_DIR}/docker/sis3.oasis.local"
SIS_HOSTNAME[1]="sis1.oasis.local"
SIS_HOSTNAME[2]="sis2.oasis.local"
SIS_HOSTNAME[3]="sis3.oasis.local"
SIS_PORT[1]=8000
SIS_PORT[2]=8080
SIS_PORT[3]=8888

SYSTEM_ACCOUNTS=("alertagent" "testagent" "monitoringagent")

# ─── SIS reset ────────────────────────────────────────────────────────────────
reset_sis() {
  local n="$1"
  local dir="${SIS_DIR[$n]}"
  local hostname="${SIS_HOSTNAME[$n]}"
  local data_dir="${dir}/data"
  local container="synapse.${hostname}"

  header "Resetting SIS ${n} (${hostname})"
  [[ -d "$dir" ]] || die "SIS ${n} directory not found: ${dir}"

  # ── 1. Tear down containers ────────────────────────────────────────────────
  # Kill by explicit container name first — guarantees they are stopped and
  # removed even if the compose project state is stale or inconsistent.
  # `docker stop` blocks until the process exits, ensuring Synapse has
  # fully flushed its database before we wipe the data directory.
  info "Stopping and removing containers…"
  docker stop  "synapse.${hostname}" 2>/dev/null || true
  docker stop  "${hostname}"         2>/dev/null || true
  docker rm -f "synapse.${hostname}" 2>/dev/null || true
  docker rm -f "${hostname}"         2>/dev/null || true
  docker compose -f "${dir}/docker-compose.yaml" down --remove-orphans 2>/dev/null || true

  # ── 2. Wipe Synapse runtime data ───────────────────────────────────────────
  # These files live on the host as bind mounts — Docker never removes them.
  # Use Docker to delete them so we never hit permission issues from files
  # written by the Synapse user inside the container.
  info "Wiping runtime data…"
  docker run --rm --user root \
    -v "${data_dir}:/data" \
    alpine:latest \
    sh -c "chown -R root:root /data && rm -f /data/homeserver.db /data/homeserver.db-shm /data/homeserver.db-wal \
                 /data/homeserver.pid /data/*.signing.key /data/*.log.config \
           && rm -rf /data/media_store \
           && mkdir -p /data/media_store \
           && chmod -R 777 /data"
  ok "Data directory clean."

  # ── 3. Build images ────────────────────────────────────────────────────────
  if [[ "$BUILD" == true ]]; then
    info "Building images…"
    docker compose -f "${dir}/docker-compose.yaml" build --quiet
  fi

  # ── 4. Start containers ────────────────────────────────────────────────────
  info "Starting containers…"
  docker compose -f "${dir}/docker-compose.yaml" up -d --remove-orphans

  # ── 5. Wait for Synapse to be healthy ──────────────────────────────────────
  info "Waiting for Synapse to become healthy…"
  local attempts=0
  until docker inspect --format='{{.State.Health.Status}}' "$container" 2>/dev/null \
        | grep -q "healthy"; do
    attempts=$((attempts + 1))
    [[ $attempts -ge 30 ]] && die "Synapse on SIS ${n} did not become healthy after 60s."
    sleep 2
  done
  ok "Synapse healthy."

  # ── 6. Register accounts ───────────────────────────────────────────────────
  info "Registering admin account (${ADMIN_USERNAME})…"
  docker exec "$container" \
    register_new_matrix_user \
      -c /data/homeserver.yaml \
      "http://localhost:8008" \
      -u "$ADMIN_USERNAME" \
      -p "$ADMIN_PASSWORD" \
      --admin \
    && ok "Admin account registered." \
    || die "Failed to register admin account on SIS ${n}."

  # Exempt the admin and all system accounts from Synapse rate limiting.
  # The token-bucket limiter persists across requests; the override API
  # sets hard unlimited rates (0 = unlimited in Synapse's model).
  info "Disabling rate limits for all OASIS accounts…"
  local admin_token
  admin_token=$(curl -sf -X POST \
    "http://localhost:${SIS_PORT[$n]}/_matrix/client/v3/login" \
    -H "Content-Type: application/json" \
    -d "{\"type\":\"m.login.password\",\"user\":\"${ADMIN_USERNAME}\",\"password\":\"${ADMIN_PASSWORD}\"}" \
    | grep -o '"access_token":"[^"]*"' | cut -d'"' -f4 || true)
  if [[ -n "$admin_token" ]]; then
    for u in "$ADMIN_USERNAME" "${SYSTEM_ACCOUNTS[@]}"; do
      curl -s -X POST \
        "http://localhost:${SIS_PORT[$n]}/_synapse/admin/v1/users/@${u}:${hostname}/override_ratelimit" \
        -H "Authorization: Bearer ${admin_token}" \
        -H "Content-Type: application/json" \
        -d '{"messages_per_second": 0, "burst_count": 0}' >/dev/null
    done
    ok "Rate limiting disabled for all OASIS accounts."
  else
    warn "Could not obtain admin token to disable rate limits — skipping."
  fi

  for account in "${SYSTEM_ACCOUNTS[@]}"; do
    info "Registering ${account}…"
    docker exec "$container" \
      register_new_matrix_user \
        -c /data/homeserver.yaml \
        "http://localhost:8008" \
        -u "$account" \
        -p "$DEFAULT_PASSWORD" \
        --no-admin \
      && ok "${account} registered." \
      || die "Failed to register ${account} on SIS ${n}."

  done

  ok "SIS ${n} ready at http://${hostname}:${SIS_PORT[$n]}"
}

# ─── Main ─────────────────────────────────────────────────────────────────────
echo -e "\n${BOLD}OASIS — Environment Setup${RESET}"
echo -e "SIS targets: ${TARGET_SIS[*]}"

# ── Pre-flight check ──────────────────────────────────────────────────────────
# Detect any existing OASIS containers or the oasis network.
# Refuse to proceed — require explicit cleanup first.
preflight_ok=true
existing_containers=()

for n in "${TARGET_SIS[@]}"; do
  hostname="${SIS_HOSTNAME[$n]}"
  docker inspect "synapse.${hostname}" &>/dev/null && \
    existing_containers+=("synapse.${hostname}")
  docker inspect "${hostname}" &>/dev/null && \
    existing_containers+=("${hostname}")
done

if docker network inspect oasis &>/dev/null; then
  existing_containers+=("[network] oasis")
fi

if [[ ${#existing_containers[@]} -gt 0 ]]; then
  echo ""
  echo -e "  ${RED}${BOLD}✗ Existing OASIS resources detected:${RESET}"
  for item in "${existing_containers[@]}"; do
    echo -e "      • ${item}"
  done
  echo ""
  echo "  setup.sh will not overwrite a running environment."
  echo "  Remove existing resources first:"
  echo ""
  echo -e "      ${BOLD}./uninstall.sh${RESET}               — remove everything"
  echo -e "      ${BOLD}./uninstall.sh --keep-data${RESET}   — remove everything except runtime data"
  echo ""
  echo "  Or to remove only specific containers:"
  for item in "${existing_containers[@]}"; do
    [[ "$item" == "[network]"* ]] && continue
    echo -e "      ${BOLD}docker rm -f ${item}${RESET}"
  done
  echo ""
  exit 1
fi

for n in "${TARGET_SIS[@]}"; do
  reset_sis "$n"
done

header "Done"
echo ""
echo -e "  ${GREEN}${BOLD}All SIS nodes are ready.${RESET}"
echo ""
echo "  Run a simulation:"
echo "    oasis-sim --scenario zone"
echo "    oasis-sim --scenario system"
echo "    oasis-sim --scenario federated"
echo "    oasis-sim --scenario open"
echo ""
echo "  Or authenticate manually:"
echo "    oasis-cli login --url http://sis1.oasis.local:8000 --username ${ADMIN_USERNAME}"
echo ""
