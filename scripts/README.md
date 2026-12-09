# scripts

Scripts auxiliares do projeto.

## smoke.sh

Sobe a stack com Docker Compose, espera a API responder, executa um fluxo básico (health, register/login, `/api/users/me`, `/api/dashboard/summary`) e valida que o frontend está no ar. Ao final derruba os containers e volumes.

```bash
./scripts/smoke.sh
```

Variáveis opcionais: `POSTGRES_PASSWORD`, `JWT_SECRET`, `API_PORT`, `WEB_PORT`.
