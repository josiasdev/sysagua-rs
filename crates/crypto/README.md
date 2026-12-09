# sysagua-crypto

Crate de integração cripto do SysAgua (receive-only).

## O que faz

- Define a trait `CryptoPaymentProvider` (`create_intent`, `verify_settlement`).
- Adapters:
  - `stellar`: consulta Horizon para confirmar transação.
  - `solana`: consulta JSON-RPC para confirmar assinatura.
- `pricing`: cliente de cotação (`/price?asset=...&currency=...`) via `PRICE_API_URL`/`PRICE_API_KEY`.

## Configuração (env)

- `STELLAR_HORIZON_URL`, `STELLAR_TREASURY_ADDRESS`
- `SOLANA_RPC_URL`, `SOLANA_TREASURY_ADDRESS`
- `PRICE_API_URL`, `PRICE_API_KEY` (opcional)

Nenhuma chave privada é mantida pelo backend.

## Testes

```bash
cargo test -p sysagua-crypto
```

Os testes usam mocks HTTP (sem rede externa).
