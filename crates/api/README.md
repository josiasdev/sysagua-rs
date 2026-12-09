# sysagua-api - API REST

<p align="center">
  API REST do SysAgua em Rust, responsável pela autenticação, regras de negócio e persistência.
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
    <img src="https://img.shields.io/badge/Axum-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Axum"/>
    <img src="https://img.shields.io/badge/PostgreSQL-4169E1?style=for-the-badge&logo=postgresql&logoColor=white" alt="PostgreSQL"/>
    <img src="https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white" alt="Docker"/>
    <img src="https://img.shields.io/badge/JWT-000000?style=for-the-badge&logo=jsonwebtokens&logoColor=white" alt="JWT"/>
</p>

## 🎯 Sobre

O `sysagua-api` centraliza a lógica do domínio: autenticação, cadastros, estoque, compras, pedidos, caixa e integração com o módulo cripto.

## ✨ Funcionalidades

* **Autenticação e Segurança**:
    * Login com `JWT` e senhas com `Argon2`.
    * `RBAC` por perfil (OWNER, MANAGER, EMPLOYEE).
    * Registro público cria apenas EMPLOYEE; primeiro OWNER via `FIRST_OWNER_EMAIL`/`FIRST_OWNER_PASSWORD`.
    * CORS configurável (`CORS_ALLOWED_ORIGINS`).

* **Domínio**:
    * CRUD de clientes, produtos, fornecedores, entregadores e usuários.
    * Estoque com movimentações e histórico.
    * Compras (entrada de estoque) e pedidos (baixa ao finalizar; estorno ao cancelar finalizado).
    * Caixa com saldo e lançamentos automáticos.
    * Dashboard: `GET /api/dashboard/summary`.

* **Pagamentos cripto**:
    * Intents, quote, confirmação por hash/signature e reconciliação (via `sysagua-crypto`).

## ⚙️ Como Executar

```bash
POSTGRES_PASSWORD=<defina> JWT_SECRET=<defina> docker compose up -d db
DATABASE_URL=postgres://postgres:<senha>@localhost:5434/sysagua_db \
JWT_SECRET=<segredo> \
cargo run -p sysagua-api
```

A API sobe em `http://localhost:8080` (health: `GET /health`). Migrations em `migrations/` são aplicadas no startup.

## 🧪 Validação

```bash
cargo fmt --check && cargo clippy --all-targets --workspace -- -D warnings
cargo test -p sysagua-api
```

O teste de integração do fluxo de pedido roda quando `DATABASE_URL` está definido.

## 📁 Estrutura

```text
crates/api/
├── migrations/   # SQL versionado
└── src/
    ├── auth/     # JWT, senha e RBAC
    ├── models/   # modelos/DTOs
    ├── routes/   # handlers HTTP
    ├── services/ # regras reutilizáveis (estoque/caixa)
    └── main.rs
```

## 🔒 Segurança

- Não versione `.env`, tokens ou chaves privadas.
- Segredos apenas por variáveis de ambiente/secret manager.

## 📄 Licença

Este projeto está licenciado sob a licença MIT. Veja o arquivo [LICENSE](../../LICENSE) para mais detalhes.
