# sysagua-api

API REST do SysAgua, implementada em Rust com Axum e SQLx (PostgreSQL).

## Responsabilidades

- Autenticação JWT + Argon2 e RBAC (OWNER, MANAGER, EMPLOYEE).
- CRUD de clientes, produtos, fornecedores, entregadores e usuários.
- Estoque, compras, pedidos, caixa e entregas.
- Integração com `sysagua-crypto` para cobranças e confirmação on-chain.
- Endpoint de resumo para o dashboard.

## Execução

```bash
DATABASE_URL=postgres://postgres:<senha>@localhost:5434/sysagua_db \
JWT_SECRET=<segredo> \
cargo run -p sysagua-api
```

Migrations são aplicadas automaticamente no startup (`crates/api/migrations`).

## Estrutura

- `src/routes/`: handlers HTTP.
- `src/models/`: modelos de domínio/DTOs.
- `src/auth/`: JWT, senha e RBAC.
- `src/services/`: regras reutilizáveis (estoque/caixa).
- `migrations/`: SQL versionado.

## Testes

```bash
cargo test -p sysagua-api
```

O teste de integração do fluxo de pedido roda quando `DATABASE_URL` está definido.
