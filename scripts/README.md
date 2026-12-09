# scripts - Utilitários

<p align="center">
  Scripts auxiliares para validação e operação local do SysAgua.
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Bash-4EAA25?style=for-the-badge&logo=gnubash&logoColor=white" alt="Bash"/>
    <img src="https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white" alt="Docker"/>
</p>

## 🎯 Sobre

Reúne scripts usados no desenvolvimento e na CI para validar a stack de ponta a ponta.

## 📜 Scripts

* **`smoke.sh`**:
    * Sobe a stack com Docker Compose.
    * Aguarda a API (`/health`) e o frontend.
    * Executa fluxo básico: register/login, `GET /api/users/me`, `GET /api/dashboard/summary`.
    * Derruba containers e volumes ao final.

## ⚙️ Como Executar

```bash
./scripts/smoke.sh
```

Variáveis opcionais (geradas em runtime se ausentes): `POSTGRES_PASSWORD`, `JWT_SECRET`, `API_PORT`, `WEB_PORT`.

## 🔒 Segurança

- Não versione `.env` ou segredos.
- O smoke gera credenciais temporárias em runtime; não hardcode tokens.

## 📄 Licença

Este projeto está licenciado sob a licença MIT. Veja o arquivo [LICENSE](../LICENSE) para mais detalhes.
