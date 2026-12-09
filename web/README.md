# web

Frontend do SysAgua em Angular + Tailwind CSS.

## Telas

- Login
- Dashboard (resumo da API)
- Clientes, Cadastros (produtos/fornecedores/entregadores)
- Estoque e movimentações
- Compras
- Pedidos
- Caixa
- Pagamentos cripto (intent + confirmação + reconciliação)
- Usuários

## Desenvolvimento

```bash
npm ci
npm start
```

A app roda em `http://localhost:4200`. O `proxy.conf.json` encaminha `/api` e `/health` para `http://localhost:8080`.

## Build e testes

```bash
npm run lint
npm run test -- --watch=false
npm run build
```

## Docker

O `Dockerfile` gera o build de produção e serve via Nginx (`nginx.conf`) com proxy para a API no compose.
