#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

export POSTGRES_PASSWORD="${POSTGRES_PASSWORD:-$(openssl rand -hex 16)}"
export JWT_SECRET="${JWT_SECRET:-$(openssl rand -hex 32)}"
export API_PORT="${API_PORT:-8080}"

BASE_URL="http://localhost:${API_PORT}"

cleanup() {
  docker compose logs api || true
  docker compose down -v --remove-orphans || true
}
trap cleanup EXIT

docker compose up -d --build

echo "waiting for ${BASE_URL}/health"
for _ in $(seq 1 90); do
  if curl -sf "${BASE_URL}/health" >/dev/null; then
    break
  fi
  sleep 2
done

curl -sf "${BASE_URL}/health"
echo

EMAIL="smoke-$(date +%s)-${RANDOM}@example.test"
PASSWORD="$(openssl rand -hex 16)"

curl -sf -X POST "${BASE_URL}/api/auth/register" \
  -H 'Content-Type: application/json' \
  --data "{\"name\":\"Smoke\",\"email\":\"${EMAIL}\",\"password\":\"${PASSWORD}\",\"access\":\"OWNER\"}" >/dev/null

TOKEN="$(curl -sf -X POST "${BASE_URL}/api/auth/login" \
  -H 'Content-Type: application/json' \
  --data "{\"email\":\"${EMAIL}\",\"password\":\"${PASSWORD}\"}" \
  | python3 -c 'import json,sys; print(json.load(sys.stdin)["token"])')"

curl -sf "${BASE_URL}/api/users/me" -H "Authorization: Bearer ${TOKEN}" >/dev/null

curl -sf "${BASE_URL}/api/dashboard/summary" -H "Authorization: Bearer ${TOKEN}" >/dev/null

echo "smoke ok"
