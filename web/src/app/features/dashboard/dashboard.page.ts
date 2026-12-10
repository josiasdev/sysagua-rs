import { Component, computed, inject, OnInit, signal } from '@angular/core';
import { DashboardApi, DashboardSummary } from '../../core/api/dashboard.api';
import { formatMoney } from '../../core/util/format';

interface DashboardCard {
  title: string;
  value: string;
  hint: string;
  tone: 'primary' | 'success' | 'warning' | 'neutral';
  icon: 'customers' | 'products' | 'pending' | 'done' | 'cash' | 'receivable' | 'stock' | 'revenue';
}

@Component({
  selector: 'app-dashboard-page',
  template: `
    <div class="space-y-6">
      <div class="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p class="text-xs font-medium uppercase tracking-[0.18em] text-[hsl(var(--primary))]">Visão geral</p>
          <h1 class="mt-2 text-3xl font-semibold tracking-tight text-[hsl(var(--foreground))]">Dashboard</h1>
          <p class="mt-2 text-sm text-[hsl(var(--muted-foreground))]">Acompanhe clientes, pedidos, estoque e finanças da distribuidora.</p>
        </div>
        <div class="rounded-lg border border-[hsl(var(--border))] bg-white px-4 py-3 shadow-sm">
          <p class="text-xs text-[hsl(var(--muted-foreground))]">Saldo de caixa</p>
          <p class="mt-1 text-lg font-semibold text-[hsl(var(--foreground))]">{{ formatMoney(summary()?.cash_balance) }}</p>
        </div>
      </div>

      @if (api.error()) {
        <p class="rounded-lg border border-red-200 bg-red-50 px-4 py-3 text-sm text-[hsl(var(--destructive))]">{{ api.error() }}</p>
      }

      @if (api.loading() && !summary()) {
        <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
          @for (item of [1,2,3,4,5,6,7,8]; track item) {
            <div class="h-32 animate-pulse rounded-xl border border-[hsl(var(--border))] bg-white"></div>
          }
        </div>
      } @else {
        <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
          @for (card of cards(); track card.title) {
            <div class="rounded-xl border border-[hsl(var(--border))] bg-white p-5 shadow-sm transition hover:-translate-y-0.5 hover:shadow-md">
              <div class="flex items-start justify-between gap-3">
                <div>
                  <p class="text-sm font-medium text-[hsl(var(--muted-foreground))]">{{ card.title }}</p>
                  <p class="mt-3 text-3xl font-semibold tracking-tight text-[hsl(var(--foreground))]">{{ card.value }}</p>
                </div>
                <div class="flex h-10 w-10 items-center justify-center rounded-lg"
                  [class]="toneClass(card.tone)">
                  @switch (card.icon) {
                    @case ('customers') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M16 21v-1a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v1"/><circle cx="9" cy="7" r="3.2"/></svg> }
                    @case ('products') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M12 3 4 7l8 4 8-4-8-4Z"/><path d="m4 12 8 4 8-4"/></svg> }
                    @case ('pending') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="8"/><path d="M12 7v5l3 2"/></svg> }
                    @case ('done') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="m5 12 4 4 10-9"/><circle cx="12" cy="12" r="8"/></svg> }
                    @case ('cash') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M3 7h18v10H3z"/><path d="M12 10v4"/><path d="M10 12h4"/></svg> }
                    @case ('receivable') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M12 2v20"/><path d="M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"/></svg> }
                    @case ('stock') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M3 7.5 12 3l9 4.5-9 4.5-9-4.5Z"/><path d="M3 7.5V16l9 5 9-5V7.5"/></svg> }
                    @case ('revenue') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M3 17l6-6 4 4 7-8"/><path d="M14 7h6v6"/></svg> }
                  }
                </div>
              </div>
              <p class="mt-4 text-xs text-[hsl(var(--muted-foreground))]">{{ card.hint }}</p>
            </div>
          }
        </div>
      }

      <div class="rounded-xl border border-[hsl(var(--border))] bg-white p-6 shadow-sm">
        <div class="flex items-center justify-between gap-4">
          <div>
            <h2 class="text-base font-semibold text-[hsl(var(--foreground))]">Resumo financeiro do mês</h2>
            <p class="mt-1 text-sm text-[hsl(var(--muted-foreground))]">Valores consolidados do período atual.</p>
          </div>
        </div>
        <div class="mt-6 grid gap-4 sm:grid-cols-3">
          @for (item of financial(); track item.label) {
            <div class="rounded-lg bg-[hsl(var(--muted))] p-4">
              <p class="text-sm text-[hsl(var(--muted-foreground))]">{{ item.label }}</p>
              <p class="mt-2 text-2xl font-semibold tracking-tight text-[hsl(var(--foreground))]">{{ item.value }}</p>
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

  readonly cards = computed<DashboardCard[]>(() => {
    const summary = this.summary();
    return [
      { title: 'Clientes ativos', value: String(summary?.active_customers ?? '--'), hint: 'Cadastros ativos na base', tone: 'primary', icon: 'customers' },
      { title: 'Produtos ativos', value: String(summary?.active_products ?? '--'), hint: 'Itens disponíveis no catálogo', tone: 'neutral', icon: 'products' },
      { title: 'Pedidos pendentes', value: String(summary?.pending_orders ?? '--'), hint: 'Aguardando entrega', tone: 'warning', icon: 'pending' },
      { title: 'Pedidos finalizados', value: String(summary?.finished_orders ?? '--'), hint: 'Entregas concluídas', tone: 'success', icon: 'done' },
      { title: 'Saldo de caixa', value: this.formatMoney(summary?.cash_balance), hint: 'Entradas menos saídas', tone: 'primary', icon: 'cash' },
      { title: 'A receber', value: this.formatMoney(summary?.receivables), hint: 'Saldo em aberto de clientes', tone: 'warning', icon: 'receivable' },
      { title: 'Estoque baixo', value: String(summary?.low_stock ?? '--'), hint: 'Produtos com saldo <= 10', tone: 'warning', icon: 'stock' },
      { title: 'Receita do mês', value: this.formatMoney(summary?.month_revenue), hint: 'Pedidos registrados no mês', tone: 'success', icon: 'revenue' },
    ];
  });

  readonly financial = computed(() => {
    const summary = this.summary();
    return [
      { label: 'Receita do mês', value: this.formatMoney(summary?.month_revenue) },
      { label: 'Compras do mês', value: this.formatMoney(summary?.month_purchases) },
      { label: 'A receber', value: this.formatMoney(summary?.receivables) },
    ];
  });

  ngOnInit(): void {
    void this.load();
  }

  toneClass(tone: DashboardCard['tone']): string {
    switch (tone) {
      case 'primary':
        return 'bg-[hsl(var(--primary-soft))] text-[hsl(var(--primary))]';
      case 'success':
        return 'bg-emerald-50 text-emerald-700';
      case 'warning':
        return 'bg-amber-50 text-amber-700';
      default:
        return 'bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]';
    }
  }

  private async load(): Promise<void> {
    this.summary.set(await this.api.summary());
  }
}
