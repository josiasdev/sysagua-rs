# sysagua-rs

Reescrita do SysAgua em Rust (backend) e Angular (frontend), com módulo de pagamentos em cripto (Stellar e Solana).

O projeto é a evolução do sistema de gestão para distribuidoras de água/minerais, com foco em API segura, rastreabilidade de operações e liquidação on-chain.

## Status do projeto

- Concluído: bootstrap do workspace Rust, Docker Compose, migrations e API de saúde.
- Concluído: autenticação (JWT + Argon2), RBAC, CORS, CRUD com paginação e busca.
- Concluído: estoque, compras, pedidos, caixa e entregas com baixa/entrada automática e lançamentos de caixa.
- Concluído: pagamentos cripto (Stellar/Solana) com quote, idempotência e reconciliação.
- Concluído: frontend Angular (Tailwind) com telas de operação e dashboard.
- Concluído: CI (fmt/clippy/test + web lint/test/build) e smoke em Docker Compose.

## Stack

- Backend: Rust (edition 2024), Axum, SQLx, PostgreSQL, JWT (jsonwebtoken), Argon2.
- Infra: Docker Compose, GitHub Actions.
- Frontend: Angular, Tailwind CSS.
- Blockchain: Stellar (Horizon) e Solana (RPC), receive-only.

## Estrutura do repositório

```text
.
├── Cargo.toml
├── Cargo.lock
├── docker-compose.yml
├── .env.example
└── crates/
    └── api/
        ├── Cargo.toml
        ├── Dockerfile
        ├── migrations/
        └── src/
            ├── auth/
            ├── models/
            ├── routes/
            ├── config.rs
            ├── db.rs
            ├── error.rs
            ├── state.rs
            └── main.rs
```

## Pré-requisitos

- Rust estável (cargo/rustc)
- Docker e Docker Compose
- (Opcional) `sqlx-cli` para rodar migrations manualmente

## Configuração de ambiente

1. Copie o arquivo de exemplo:
   ```bash
   cp .env.example .env
   ```
2. Preencha os valores localmente. Não versione o arquivo `.env`.

Variáveis principais:

- `DATABASE_URL` (ou `POSTGRES_*` para o compose)
- `JWT_SECRET`
- `STELLAR_*` e `SOLANA_*` (reservadas para o módulo cripto)

## Execução local

Subir stack completa (db + api + web):

```bash
POSTGRES_PASSWORD=<defina> JWT_SECRET=<defina> docker compose up -d --build
```

- API: `http://localhost:8080`
- Web: `http://localhost:4200` (proxy `/api` e `/health` para a API)

Somente backend (aplica migrations no startup):

```bash
DATABASE_URL=postgres://postgres:<senha>@localhost:5434/sysagua_db JWT_SECRET=<segredo> cargo run -p sysagua-api
```

Frontend em dev:

```bash
cd web && npm ci && npm start
```

## Endpoints (visão geral)

- Auth: `POST /api/auth/register`, `POST /api/auth/login`
- Usuários: `GET /api/users/me`, `GET /api/users`
- Cadastros: `/api/customers`, `/api/products`, `/api/suppliers`, `/api/delivery-persons` (GET/POST/PUT/DELETE)
- Estoque: `/api/stock`, `/api/stock/movements`, `/api/stock/{id}/history`
- Compras: `/api/purchases` (GET/POST/PUT)
- Pedidos: `/api/orders` (GET/POST/PUT)
- Caixa: `/api/transactions`, `/api/cashier`
- Pagamentos cripto: `/api/payments/quote`, `/api/payments/intents`, `/api/payments/intents/{id}/confirm`, `/api/payments/reconcile`
- Dashboard: `GET /api/dashboard/summary`

## Validação

```bash
cargo fmt --check && cargo clippy --all-targets --workspace -- -D warnings && cargo test --workspace
cd web && npm run lint && npm run test -- --watch=false && npm run build
./scripts/smoke.sh
```

## Segurança

- Segredos e credenciais devem ser fornecidos apenas por variáveis de ambiente ou gerenciador de segredos.
- Não versione `.env`, chaves privadas de carteira ou tokens.
- Redes de desenvolvimento (Stellar testnet / Solana devnet) devem ser usadas antes de qualquer configuração de mainnet.

## Licença

Definir licença do projeto antes da publicação pública.
