# SysAgua (Rust) - Sistema de Gestão para Distribuidoras

<p align="center">
  Reescrita do SysAgua em Rust e Angular para gestão de distribuidoras de água e bebidas, com controle de estoque, pedidos, caixa, entregas e pagamentos cripto (Stellar/Solana).
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
    <img src="https://img.shields.io/badge/Axum-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Axum"/>
    <img src="https://img.shields.io/badge/Angular-DD0031?style=for-the-badge&logo=angular&logoColor=white" alt="Angular"/>
    <img src="https://img.shields.io/badge/PostgreSQL-4169E1?style=for-the-badge&logo=postgresql&logoColor=white" alt="PostgreSQL"/>
    <img src="https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white" alt="Docker"/>
    <img src="https://img.shields.io/badge/Stellar-7D00FF?style=for-the-badge&logo=stellar&logoColor=white" alt="Stellar"/>
    <img src="https://img.shields.io/badge/Solana-14F195?style=for-the-badge&logo=solana&logoColor=black" alt="Solana"/>
</p>

## 🎯 Sobre o Projeto

O **SysAgua (Rust)** é a evolução do [Sys-Água](https://github.com/CristianoMends/sys-agua), projeto acadêmico de gestão para distribuidoras de água mineral e bebidas. Esta versão reescreve o backend em Rust e o frontend em Angular, mantendo o domínio do negócio e adicionando um módulo de pagamentos cripto receive-only.

A solução é composta por:
1.  **`crates/api`**: API REST em **Rust (Axum + SQLx)**, com autenticação JWT, RBAC, migrations e regras de negócio.
2.  **`crates/crypto`**: crate de integração on-chain (Stellar/Solana) para cotação, criação de cobrança e verificação de liquidação.
3.  **`web`**: frontend em **Angular + Tailwind CSS**, servido por Nginx no Docker.

---

## ✨ Funcionalidades Principais

* **Autenticação e Segurança**:
    * Login com `JWT` e senhas com `Argon2`.
    * `RBAC` por perfil (OWNER, MANAGER, EMPLOYEE).
    * Registro público cria apenas EMPLOYEE; primeiro OWNER por variáveis de ambiente.
    * CORS configurável por ambiente.

* **Gestão de Cadastros**:
    * CRUD de `Clientes`, `Produtos`, `Fornecedores`, `Entregadores` e `Usuários`.
    * Listagens com paginação e busca.

* **Controle de Estoque**:
    * Cadastro de estoque por produto e movimentações (entrada/baixa).
    * Compra registra entrada de estoque automaticamente.
    * Pedido finalizado registra baixa de estoque; cancelamento de pedido finalizado devolve saldo.

* **Vendas e Compras**:
    * Criação e acompanhamento de `Pedidos` e `Compras`.
    * Cálculo de total/pago/saldo e atualização de status.

* **Módulo Financeiro**:
    * `Caixa` com saldo consolidado e lançamentos.
    * Lançamentos automáticos ao registrar pagamentos de pedidos/compras.

* **Pagamentos Cripto (receive-only)**:
    * Geração de cobrança (intent) para Stellar/Solana.
    * Cotação por API configurável (`PRICE_API_URL`).
    * Confirmação por hash/signature e reconciliação de pendências.
    * Sem chave privada no backend.

* **Dashboard**:
    * Resumo com clientes/produtos ativos, pedidos, estoque baixo, saldo de caixa, receita/a receber e compras do mês.

---

## 🚀 Tecnologias Utilizadas

* **Backend (`crates/api`)**:
    * **[Rust](https://www.rust-lang.org/)** (edition 2024)
    * **[Axum](https://github.com/tokio-rs/axum)**: API REST
    * **[SQLx](https://github.com/launchbadge/sqlx)** + **[PostgreSQL](https://www.postgresql.org/)**: persistência e migrations
    * **[JWT](https://github.com/Keats/jsonwebtoken)** + **[Argon2](https://github.com/RustCrypto/password-hashes)**: autenticação e hash de senha
    * **[Docker](https://www.docker.com/)**: containerização

* **Cripto (`crates/crypto`)**:
    * **Stellar (Horizon)** e **Solana (RPC)**: verificação de liquidação on-chain
    * Trait `CryptoPaymentProvider` com adapters por rede

* **Frontend (`web`)**:
    * **[Angular](https://angular.dev/)** + **[TypeScript](https://www.typescriptlang.org/)**
    * **[Tailwind CSS](https://tailwindcss.com/)**: estilos
    * **[Nginx](https://nginx.org/)**: serving/proxy no Docker

---

## ⚙️ Como Executar o Projeto

### Pré-requisitos

* [Docker](https://www.docker.com/get-started) e [Docker Compose](https://docs.docker.com/compose/install/)
* (Opcional) [Rust](https://rustup.rs/) e [Node.js](https://nodejs.org/) para desenvolvimento local

### Execução com Docker (recomendado)

1.  **Clone o repositório:**
    ```bash
    git clone https://github.com/josiasdev/sysagua-rs.git
    cd sysagua-rs
    ```

2.  **Configure o ambiente:**
    ```bash
    cp .env.example .env
    # edite .env e defina pelo menos POSTGRES_PASSWORD e JWT_SECRET
    ```

3.  **Suba os serviços:**
    ```bash
    docker compose up -d --build
    ```

4.  **Acesse os serviços:**
    * **API**: `http://localhost:8080` (health: `GET /health`)
    * **Web**: `http://localhost:4200`

Para parar os serviços:
```bash
docker compose down
```

### Desenvolvimento local

API (aplica migrations no startup):
```bash
POSTGRES_PASSWORD=<defina> JWT_SECRET=<defina> docker compose up -d db
DATABASE_URL=postgres://postgres:<senha>@localhost:5434/sysagua_db JWT_SECRET=<segredo> cargo run -p sysagua-api
```

Web (com proxy para a API):
```bash
cd web
npm ci
npm start
```

## 🧪 Validação

```bash
cargo fmt --check && cargo clippy --all-targets --workspace -- -D warnings && cargo test --workspace
cd web && npm run lint && npm run test -- --watch=false && npm run build
./scripts/smoke.sh
```

## 📁 Estrutura do Repositório

```text
.
├── crates/
│   ├── api/      # API Axum + SQLx + migrations
│   └── crypto/   # adapters Stellar/Solana e cotação
├── web/          # frontend Angular + Tailwind
├── scripts/      # smoke e utilitários
├── docker-compose.yml
└── .env.example
```

## 🔒 Segurança

- Não versione `.env`, tokens ou chaves privadas.
- Segredos apenas por variáveis de ambiente/secret manager.
- Pagamentos cripto são receive-only (endereços de tesouraria por env).
- Use testnet/devnet antes de mainnet.

## 🤝 Colaboradores

Este projeto foi desenvolvido por:

| [Cristiano](https://github.com/CristianoMends) | [Rafael](https://github.com/Rafaelleit3) | [Natan](https://github.com/jnatansb) | [Josias](https://github.com/josiasdev) |
|---|---|---|---|
| <img src="https://avatars.githubusercontent.com/u/116528159?v=4" width="100px" alt="Foto de perfil de Cristiano Mendes"/> | <img src="https://avatars.githubusercontent.com/u/137407431?v=4" width="100px" alt="Foto de perfil de Rafael"/> | <img src="https://avatars.githubusercontent.com/u/111660222?v=4" width="100px" alt="Foto de perfil de Natan"/> | <img src="https://avatars.githubusercontent.com/u/71450649?v=4" width="100px" alt="Foto de perfil de Josias"/> |

## 📄 Licença

Este projeto está licenciado sob a licença MIT. Veja o arquivo [LICENSE](LICENSE) para mais detalhes.
