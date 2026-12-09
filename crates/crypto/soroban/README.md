# Soroban (base, testnet)

Esqueleto/base para contrato Soroban (Stellar) de recibo de pagamento. **Nao integrado ao runtime da API neste PR.**

## Objetivo
Registrar comprovante on-chain (order_id, amount, referencia) na rede Stellar testnet.

## Build local (opcional)
Requer Rust target `wasm32-unknown-unknown` e `soroban-cli` configurado localmente (sem chaves no repo).

```bash
# exemplo (local)
# rustup target add wasm32-unknown-unknown
# soroban contract build
```

## Seguranca
- Sem chaves privadas no repositorio.
- Usar testnet/friendbot para contas de teste.
- Deploy/assinatura apenas localmente ou via secret manager.

## Stellar Raven (MCP) para contexto do agente
Conexao recomendada (docs/skills/ecossistema Stellar) no cliente MCP:

```json
{
  "mcpServers": {
    "stellar-raven": {
      "command": "npx",
      "args": ["-y", "mcp-remote@latest", "https://raven.stellar.org/mcp", "--transport", "http-only"]
    }
  }
}
```

Sem chaves de API de servico; login OAuth no navegador. Usar para consultar docs Soroban/Stellar durante o desenvolvimento.
