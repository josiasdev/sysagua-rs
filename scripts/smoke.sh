#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

export POSTGRES_PASSWORD="${POSTGRES_PASSWORD:-$(openssl rand -hex 16)}"
export JWT_SECRET="${JWT_SECRET:-$(openssl rand -hex 32)}"
export API_PORT="${API_PORT:-8080}"
export WEB_PORT="${WEB_PORT:-4200}"

API_URL="http://localhost:${API_PORT}"
WEB_URL="http://localhost:${WEB_PORT}"

cleanup() {
  docker compose logs api || true
  docker compose down -v --remove-orphans || true
}
trap cleanup EXIT

docker compose up -d --build

echo "waiting for ${API_URL}/health"
for _ in $(seq 1 90); do
  if curl -sf "${API_URL}/health" >/dev/null; then
    break
  fi
  sleep 2
done

curl -sf "${API_URL}/health"
echo

EMAIL="smoke-$(date +%s)-${RANDOM}@example.test"
PASSWORD="$(openssl rand -hex 16)"

curl -sf -X POST "${API_URL}/api/auth/register" \
  -H 'Content-Type: application/json' \
  --data "{\"name\":\"Smoke\",\"email\":\"${EMAIL}\",\"password\":\"${PASSWORD}\",\"access\":\"OWNER\"}" >/dev/null

TOKEN="$(curl -sf -X POST "${API_URL}/api/auth/login" \
  -H 'Content-Type: application/json' \
  --data "{\"email\":\"${EMAIL}\",\"password\":\"${PASSWORD}\"}" \
  | python3 -c 'import json,sys; print(json.load(sys.stdin)["token"])')"

curl -sf "${API_URL}/api/users/me" -H "Authorization: Bearer ${TOKEN}" >/dev/null

curl -sf "${API_URL}/api/dashboard/summary" -H "Authorization: Bearer ${TOKEN}" >/dev/null

echo "waiting for ${WEB_URL}/"
for _ in $(seq 1 60); do
  if curl -sf "${WEB_URL}/" >/dev/null; then
    break
  fi
  sleep 2
done
curl -sf "${WEB_URL}/" >/dev/null

echo "smoke ok"
