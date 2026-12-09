# crates - Workspace Rust

<p align="center">
  Workspace Rust do SysAgua, contendo a API HTTP e o crate de integração cripto.
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
    <img src="https://img.shields.io/badge/Cargo-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Cargo"/>
    <img src="https://img.shields.io/badge/Axum-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Axum"/>
    <img src="https://img.shields.io/badge/PostgreSQL-4169E1?style=for-the-badge&logo=postgresql&logoColor=white" alt="PostgreSQL"/>
</p>

## 🎯 Sobre

Este diretório agrupa os crates Rust do projeto. O workspace é gerenciado pelo `Cargo.toml` da raiz.

## 📦 Módulos

- **[`api/`](./api/)**: API REST (Axum + SQLx + PostgreSQL). Autenticação, regras de negócio, migrations e rotas.
- **[`crypto/`](./crypto/)**: integração cripto (Stellar/Solana), cotação e verificação de liquidação on-chain (receive-only).

## 🧪 Validação

```bash
cargo fmt --check
cargo clippy --all-targets --workspace -- -D warnings
cargo test --workspace
```

## 🔒 Segurança

- Não versione `.env`, tokens ou chaves privadas.
- Segredos apenas por variáveis de ambiente/secret manager.

## 📄 Licença

Este projeto está licenciado sob a licença MIT. Veja o arquivo [LICENSE](../LICENSE) para mais detalhes.
