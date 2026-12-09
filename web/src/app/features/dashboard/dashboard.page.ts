import { Component } from '@angular/core';

@Component({
  selector: 'app-dashboard-page',
  template: `
    <div class="space-y-4">
      <div>
        <h1 class="text-2xl font-semibold">Dashboard</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Visao geral do SysAgua.</p>
      </div>

      <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        @for (card of cards; track card.title) {
          <div class="rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm">
            <p class="text-sm text-[hsl(var(--muted-foreground))]">{{ card.title }}</p>
            <p class="mt-2 text-2xl font-semibold">{{ card.value }}</p>
          </div>
        }
      </div>

      <div class="rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm">
        <h2 class="font-medium">Modulos disponiveis</h2>
        <p class="mt-1 text-sm text-[hsl(var(--muted-foreground))]">
          Clientes, pedidos e pagamentos cripto (Stellar/Solana) ja estao conectados a API. Estoque e compras entram nas proximas fases.
        </p>
      </div>
    </div>
  `,
})
export class DashboardPage {
  readonly cards = [
    { title: 'Clientes', value: '--' },
    { title: 'Pedidos', value: '--' },
    { title: 'Estoque', value: '--' },
    { title: 'Pagamentos cripto', value: '--' },
  ];
}
