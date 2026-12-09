# crates

Workspace Rust do SysAgua.

## Membros

- `api/`: API HTTP (Axum + SQLx + PostgreSQL). Contém autenticação, regras de negócio, migrations e rotas REST.
- `crypto/`: biblioteca de pagamentos cripto (Stellar/Solana), cotação e verificação de liquidação on-chain.

## Comandos

```bash
cargo fmt --check
cargo clippy --all-targets --workspace -- -D warnings
cargo test --workspace
```
