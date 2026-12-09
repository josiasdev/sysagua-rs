import { Component, computed, inject, OnInit, signal } from '@angular/core';
import { DashboardApi, DashboardSummary } from '../../core/api/dashboard.api';
import { formatMoney } from '../../core/util/format';

@Component({
  selector: 'app-dashboard-page',
  template: `
    <div class="space-y-4">
      <div>
        <h1 class="text-2xl font-semibold">Dashboard</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Visao geral do SysAgua.</p>
      </div>

      @if (api.error()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ api.error() }}</p>
      }

      <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        @for (card of cards(); track card.title) {
          <div class="rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm">
            <p class="text-sm text-[hsl(var(--muted-foreground))]">{{ card.title }}</p>
            <p class="mt-2 text-2xl font-semibold">{{ card.value }}</p>
            <p class="mt-1 text-xs text-[hsl(var(--muted-foreground))]">{{ card.hint }}</p>
          </div>
        }
      </div>

      <div class="rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm">
        <h2 class="font-medium">Financeiro do mes</h2>
        <div class="mt-3 grid gap-4 sm:grid-cols-3">
          @for (item of financial(); track item.label) {
            <div>
              <p class="text-sm text-[hsl(var(--muted-foreground))]">{{ item.label }}</p>
              <p class="mt-1 text-xl font-semibold">{{ item.value }}</p>
            </div>
          }
        </div>
      </div>
    </div>
  `,
})
export class DashboardPage implements OnInit {
  readonly api = inject(DashboardApi);
  readonly summary = signal<DashboardSummary | null>(null);
  readonly formatMoney = formatMoney;

  readonly cards = computed(() => {
    const summary = this.summary();
    return [
      { title: 'Clientes ativos', value: String(summary?.active_customers ?? '--'), hint: 'Cadastros ativos' },
      { title: 'Produtos ativos', value: String(summary?.active_products ?? '--'), hint: 'Catalogo ativo' },
      { title: 'Pedidos pendentes', value: String(summary?.pending_orders ?? '--'), hint: 'Aguardando entrega' },
      { title: 'Pedidos finalizados', value: String(summary?.finished_orders ?? '--'), hint: 'Historico total' },
      { title: 'Saldo de caixa', value: this.formatMoney(summary?.cash_balance), hint: 'Entradas menos saidas' },
      { title: 'A receber', value: this.formatMoney(summary?.receivables), hint: 'Saldo em aberto' },
      { title: 'Estoque baixo', value: String(summary?.low_stock ?? '--'), hint: 'Itens com saldo <= 10' },
      { title: 'Receita do mes', value: this.formatMoney(summary?.month_revenue), hint: 'Pedidos do mes' },
    ];
  });

  readonly financial = computed(() => {
    const summary = this.summary();
    return [
      { label: 'Receita do mes', value: this.formatMoney(summary?.month_revenue) },
      { label: 'Compras do mes', value: this.formatMoney(summary?.month_purchases) },
      { label: 'A receber', value: this.formatMoney(summary?.receivables) },
    ];
  });

  ngOnInit(): void {
    void this.load();
  }

  private async load(): Promise<void> {
    this.summary.set(await this.api.summary());
  }
}
