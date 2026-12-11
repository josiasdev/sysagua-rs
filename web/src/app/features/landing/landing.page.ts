import { Component } from '@angular/core';
import { RouterLink } from '@angular/router';

@Component({
  selector: 'app-landing-page',
  imports: [RouterLink],
  template: `
    <div class="min-h-screen bg-[hsl(var(--background))] text-[hsl(var(--foreground))]">
      <header class="mx-auto flex max-w-6xl items-center justify-between px-6 py-5">
        <div class="flex items-center gap-2">
          <div class="flex h-9 w-9 items-center justify-center rounded-lg bg-[hsl(var(--primary))] text-white">S</div>
          <span class="text-lg font-semibold">SysAgua</span>
        </div>
        <div class="flex items-center gap-3 text-sm">
          <a routerLink="/login" class="font-medium hover:underline">Entrar</a>
          <a routerLink="/login" [queryParams]="{mode:'signup'}" class="rounded-lg bg-[hsl(var(--primary))] px-4 py-2 font-medium text-white">Testar grátis</a>
        </div>
      </header>

      <main class="mx-auto max-w-6xl px-6 pb-16 pt-10">
        <div class="max-w-2xl">
          <p class="text-sm font-medium uppercase tracking-[0.18em] text-[hsl(var(--primary))]">Para distribuidoras de água e bebidas</p>
          <h1 class="mt-3 text-4xl font-semibold tracking-tight">Gerencie sua distribuidora sem planilhas.</h1>
          <p class="mt-4 text-lg text-[hsl(var(--muted-foreground))]">Clientes, estoque, pedidos, caixa e cobranças em um só lugar. Comece em minutos, 100% online.</p>
          <div class="mt-6 flex gap-3">
            <a routerLink="/login" [queryParams]="{mode:'signup'}" class="rounded-lg bg-[hsl(var(--primary))] px-5 py-3 text-sm font-medium text-white">Começar teste grátis de 14 dias</a>
            <a routerLink="/login" class="rounded-lg border border-[hsl(var(--border))] px-5 py-3 text-sm font-medium">Já tenho conta</a>
          </div>
        </div>

        <div class="mt-14 grid gap-4 md:grid-cols-3">
          <div class="rounded-xl border border-[hsl(var(--border))] bg-white p-5 shadow-sm">
            <p class="font-medium">Operação organizada</p>
            <p class="mt-2 text-sm text-[hsl(var(--muted-foreground))]">Pedidos, estoque e entregas com controle diário.</p>
          </div>
          <div class="rounded-xl border border-[hsl(var(--border))] bg-white p-5 shadow-sm">
            <p class="font-medium">Financeiro claro</p>
            <p class="mt-2 text-sm text-[hsl(var(--muted-foreground))]">Caixa, compras e recebimentos no mesmo painel.</p>
          </div>
          <div class="rounded-xl border border-[hsl(var(--border))] bg-white p-5 shadow-sm">
            <p class="font-medium">Pagamento fácil</p>
            <p class="mt-2 text-sm text-[hsl(var(--muted-foreground))]">Assinatura por Pix, cartão ou boleto.</p>
          </div>
        </div>

        <div class="mt-14">
          <h2 class="text-2xl font-semibold">Planos</h2>
          <div class="mt-5 grid gap-4 md:grid-cols-2">
            <div class="rounded-xl border border-[hsl(var(--border))] bg-white p-6 shadow-sm">
              <p class="text-lg font-semibold">Básico</p>
              <p class="mt-2 text-3xl font-bold">R$ 79<span class="text-sm font-normal text-[hsl(var(--muted-foreground))]">/mês</span></p>
              <ul class="mt-4 space-y-2 text-sm text-[hsl(var(--muted-foreground))]">
                <li>Clientes, produtos e pedidos</li>
                <li>Estoque e caixa</li>
                <li>1 dono + até 2 funcionários</li>
              </ul>
            </div>
            <div class="rounded-xl border border-[hsl(var(--primary))] bg-white p-6 shadow-sm">
              <p class="text-lg font-semibold">Pro</p>
              <p class="mt-2 text-3xl font-bold">R$ 149<span class="text-sm font-normal text-[hsl(var(--muted-foreground))]">/mês</span></p>
              <ul class="mt-4 space-y-2 text-sm text-[hsl(var(--muted-foreground))]">
                <li>Tudo do Básico</li>
                <li>Usuários ilimitados</li>
                <li>Relatórios e suporte prioritário</li>
              </ul>
            </div>
          </div>
          <p class="mt-4 text-sm text-[hsl(var(--muted-foreground))]">14 dias grátis. Sem cartão para começar. Cancele quando quiser.</p>
        </div>
      </main>
    </div>
  `,
})
export class LandingPage {}
