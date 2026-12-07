# sysagua-rs

Reescrita do SysAgua em Rust (backend) e Angular (frontend), com módulo de pagamentos em cripto (Stellar e Solana).

O projeto é a evolução do sistema de gestão para distribuidoras de água/minerais, com foco em API segura, rastreabilidade de operações e liquidação on-chain.

## Status do projeto

- Concluído: bootstrap do workspace Rust, Docker Compose, migrations base e API de saúde.
- Concluído: autenticação (JWT + Argon2), migrations e CRUD base de usuários, produtos e clientes.
- Planejado: estoque, compras, pedidos, caixa e entregas.
- Planejado: camada de pagamentos cripto (Stellar/Solana), cotação e reconciliação.
- Planejado: frontend Angular com Tailwind e componentes no padrão shadcn (spartan/ui).

## Stack

- Backend: Rust (edition 2024), Axum, SQLx, PostgreSQL, JWT (jsonwebtoken), Argon2.
- Infra: Docker Compose.
- Frontend (planejado): Angular, Tailwind CSS, spartan/ui.
- Blockchain (planejado): Stellar (Horizon/Soroban) e Solana (RPC/SPL).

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

Subir banco de dados:

```bash
POSTGRES_PASSWORD=<defina> JWT_SECRET=<defina> docker compose up -d db
```

Rodar a API (aplica migrations no startup):

```bash
DATABASE_URL=postgres://postgres:<senha>@localhost:5434/sysagua_db JWT_SECRET=<segredo> cargo run -p sysagua-api
```

A API sobe por padrão em `http://localhost:8080`.

## Endpoints atuais (base)

- `GET /health`
- `POST /api/auth/register`
- `POST /api/auth/login`
- `GET /api/users/me` (Bearer token)
- `GET /api/users` (Bearer token)
- `GET|POST /api/products` (Bearer token)
- `GET /api/products/:id` (Bearer token)
- `GET|POST /api/customers` (Bearer token)
- `GET /api/customers/:id` (Bearer token)

## Validação

```bash
cargo fmt --check && cargo clippy --all-targets -p sysagua-api -- -D warnings && cargo test -p sysagua-api
```

## Segurança

- Segredos e credenciais devem ser fornecidos apenas por variáveis de ambiente ou gerenciador de segredos.
- Não versione `.env`, chaves privadas de carteira ou tokens.
- Redes de desenvolvimento (Stellar testnet / Solana devnet) devem ser usadas antes de qualquer configuração de mainnet.

## Licença

Definir licença do projeto antes da publicação pública.
