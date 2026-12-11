# web - Frontend SysAgua

<p align="center">
  Frontend do SysAgua em Angular + Tailwind CSS, consumindo a API REST.
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Angular-DD0031?style=for-the-badge&logo=angular&logoColor=white" alt="Angular"/>
    <img src="https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white" alt="TypeScript"/>
    <img src="https://img.shields.io/badge/Tailwind_CSS-06B6D4?style=for-the-badge&logo=tailwindcss&logoColor=white" alt="Tailwind CSS"/>
    <img src="https://img.shields.io/badge/Nginx-009639?style=for-the-badge&logo=nginx&logoColor=white" alt="Nginx"/>
    <img src="https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white" alt="Docker"/>
</p>

## 🎯 Sobre

Interface web para operação do SysAgua: autenticação, cadastros, estoque, compras, pedidos, caixa, pagamentos cripto e dashboard.

## ✨ Telas

- Login
- Dashboard (resumo da API)
- Clientes e Cadastros (produtos, fornecedores, entregadores)
- Estoque e movimentações
- Compras
- Pedidos
- Caixa
- Pagamentos cripto (intent, confirmação, reconciliação)
- Usuários

## ⚙️ Desenvolvimento

```bash
npm ci
npm start
```

A app roda em `http://localhost:4205`. O `proxy.conf.json` encaminha `/api` e `/health` para `http://localhost:8085`.

## 🧪 Validação

```bash
npm run lint
npm run test -- --watch=false
npm run build
```

## 🐳 Docker

O `Dockerfile` gera o build de produção e serve via Nginx (`nginx.conf`), com proxy para a API no `docker-compose`.

## 🔒 Segurança

- Não versione `.env` ou tokens.
- A URL da API é resolvida pela mesma origem (proxy) por padrão; override opcional apenas em runtime.

## 📄 Licença

Este projeto está licenciado sob a licença MIT. Veja o arquivo [LICENSE](../LICENSE) para mais detalhes.
