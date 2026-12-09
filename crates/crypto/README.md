# sysagua-crypto - Pagamentos Cripto (receive-only)

<p align="center">
  Crate de integração cripto do SysAgua para cotação e verificação de liquidação on-chain.
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
    <img src="https://img.shields.io/badge/Stellar-7D00FF?style=for-the-badge&logo=stellar&logoColor=white" alt="Stellar"/>
    <img src="https://img.shields.io/badge/Solana-14F195?style=for-the-badge&logo=solana&logoColor=black" alt="Solana"/>
</p>

## 🎯 Sobre

O `sysagua-crypto` fornece uma camada de rede-agnóstica para gerar cobranças e confirmar recebimentos em Stellar e Solana. É receive-only: nenhuma chave privada é mantida pelo backend.

## ✨ Funcionalidades

* **Trait `CryptoPaymentProvider`**: `create_intent` e `verify_settlement`.
* **Adapters**:
    * `stellar`: consulta Horizon para confirmar transação (testnet por padrão).
    * `solana`: consulta JSON-RPC para confirmar assinatura.
* **Pricing**: cliente de cotação (`/price?asset=...&currency=...`) configurado por env, com conversão BRL <-> ativo.
* **PIX (MVP)**: trait `PixProvider` com `MockPixProvider` para testes/fluxo local (sem cobrança real).

## ⚙️ Configuração (variáveis de ambiente)

- `STELLAR_HORIZON_URL`, `STELLAR_TREASURY_ADDRESS`
- `SOLANA_RPC_URL`, `SOLANA_TREASURY_ADDRESS`
- `PRICE_API_URL`, `PRICE_API_KEY` (opcional)

Use testnet/devnet antes de mainnet. Endereços de tesouraria são públicos.

## 🧪 Validação

```bash
cargo test -p sysagua-crypto
```

Os testes usam mocks HTTP (sem rede externa).

## 🔒 Segurança

- Não versione `.env`, tokens ou chaves privadas.
- Receive-only: apenas endereços públicos de recebimento.

## 📄 Licença

Este projeto está licenciado sob a licença MIT. Veja o arquivo [LICENSE](../../LICENSE) para mais detalhes.
