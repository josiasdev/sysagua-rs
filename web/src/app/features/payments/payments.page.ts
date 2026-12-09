import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { PaymentsApi } from '../../core/api/payments.api';
import { OrdersApi } from '../../core/api/orders.api';
import { Order, PaymentIntent } from '../../core/api/api.types';
import { formatCrypto, shortHash } from '../../core/util/format';

const ASSETS: Record<'stellar' | 'solana', string[]> = {
  stellar: ['XLM', 'USDC'],
  solana: ['SOL', 'USDC'],
};

@Component({
  selector: 'app-payments-page',
  imports: [FormsModule],
  template: `
    <div class="space-y-4">
      <div class="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 class="text-2xl font-semibold">Pagamentos cripto</h1>
          <p class="text-sm text-[hsl(var(--muted-foreground))]">Cobranca e verificacao on-chain (Stellar/Solana).</p>
        </div>
        <div class="text-right">
          <button class="rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm font-medium disabled:opacity-60"
            type="button" [disabled]="reconciling()" (click)="reconcile()">
            {{ reconciling() ? 'Reconciliando...' : 'Reconciliar pendentes' }}
          </button>
          @if (reconcileMessage()) {
            <p class="mt-1 text-xs text-[hsl(var(--muted-foreground))]">{{ reconcileMessage() }}</p>
          }
        </div>
      </div>

      <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 sm:grid-cols-4 shadow-sm"
        (ngSubmit)="createIntent()">
        <label class="text-sm">
          <span class="mb-1 block font-medium">Rede</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="network" [(ngModel)]="network" (ngModelChange)="onNetworkChange()">
            <option value="stellar">Stellar</option>
            <option value="solana">Solana</option>
          </select>
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Ativo</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="asset" [(ngModel)]="asset">
            @for (option of assets(); track option) {
              <option [value]="option">{{ option }}</option>
            }
          </select>
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Valor</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
            name="amount" [(ngModel)]="amount" placeholder="10.00" />
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Pedido (opcional)</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="order" [(ngModel)]="orderId">
            <option [ngValue]="null">Sem pedido</option>
            @for (order of orders(); track order.id) {
              <option [ngValue]="order.id">#{{ order.id }} - {{ order.total || '--' }}</option>
            }
          </select>
        </label>

        <div class="sm:col-span-4">
          <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
            type="submit" [disabled]="saving() || !amount().trim()">
            {{ saving() ? 'Gerando...' : 'Gerar cobranca' }}
          </button>
        </div>
      </form>

      @if (api.error()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ api.error() }}</p>
      }

      @if (selected()) {
        <div class="rounded-lg border border-[hsl(var(--primary))] bg-[hsl(var(--card))] p-4 shadow-sm">
          <p class="text-sm font-medium">Cobranca gerada</p>
          <p class="mt-2 text-xs text-[hsl(var(--muted-foreground))]">Envie o valor para o endereco abaixo e informe o hash da transacao.</p>
          <div class="mt-3 grid gap-2 text-sm">
            <p><span class="text-[hsl(var(--muted-foreground))]">Endereco:</span> <code class="break-all">{{ selected()!.destination_address }}</code></p>
            <p><span class="text-[hsl(var(--muted-foreground))]">Valor:</span> {{ formatCrypto(selected()!.amount, selected()!.asset) }}</p>
            <p><span class="text-[hsl(var(--muted-foreground))]">Referencia:</span> {{ selected()!.reference }}</p>
          </div>
          <div class="mt-4 flex flex-col gap-2 sm:flex-row">
            <input class="flex-1 rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="txHash" [(ngModel)]="txHash" placeholder="hash/signature da transacao" />
            <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
              type="button" [disabled]="confirming() || !txHash().trim()" (click)="confirm()">
              {{ confirming() ? 'Verificando...' : 'Confirmar on-chain' }}
            </button>
          </div>
        </div>
      }

      <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
        <table class="w-full text-left text-sm">
          <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
            <tr>
              <th class="px-4 py-2 font-medium">Rede</th>
              <th class="px-4 py-2 font-medium">Valor</th>
              <th class="px-4 py-2 font-medium">Status</th>
              <th class="px-4 py-2 font-medium">Pedido</th>
              <th class="px-4 py-2 font-medium">Tx</th>
            </tr>
          </thead>
          <tbody>
            @for (intent of intents(); track intent.id) {
              <tr class="border-t border-[hsl(var(--border))] cursor-pointer" (click)="selected.set(intent)">
                <td class="px-4 py-2">{{ intent.network }}</td>
                <td class="px-4 py-2">{{ formatCrypto(intent.amount, intent.asset) }}</td>
                <td class="px-4 py-2">
                  <span class="rounded-full px-2 py-0.5 text-xs"
                    [class]="intent.status === 'confirmed' ? 'bg-green-100 text-green-800' : 'bg-amber-100 text-amber-800'">
                    {{ intent.status }}
                  </span>
                </td>
                <td class="px-4 py-2">{{ intent.order_id ?? '--' }}</td>
                <td class="px-4 py-2">{{ shortHash(intent.tx_hash) }}</td>
              </tr>
            } @empty {
              <tr>
                <td class="px-4 py-6 text-center text-[hsl(var(--muted-foreground))]" colspan="5">
                  {{ api.loading() ? 'Carregando...' : 'Nenhuma cobranca criada.' }}
                </td>
              </tr>
            }
          </tbody>
        </table>
      </div>
    </div>
  `,
})
export class PaymentsPage implements OnInit {
  readonly api = inject(PaymentsApi);
  private readonly ordersApi = inject(OrdersApi);

  readonly intents = signal<PaymentIntent[]>([]);
  readonly orders = signal<Order[]>([]);
  readonly selected = signal<PaymentIntent | null>(null);
  readonly saving = signal(false);
  readonly confirming = signal(false);
  readonly reconciling = signal(false);
  readonly reconcileMessage = signal('');
  readonly formatCrypto = formatCrypto;
  readonly shortHash = shortHash;

  readonly network = signal<'stellar' | 'solana'>('stellar');
  readonly asset = signal('XLM');
  readonly amount = signal('');
  readonly orderId = signal<number | null>(null);
  readonly txHash = signal('');

  assets(): string[] {
    return ASSETS[this.network()];
  }

  ngOnInit(): void {
    void this.load();
  }

  private async load(): Promise<void> {
    const [intents, orders] = await Promise.all([this.api.list(), this.ordersApi.list()]);
    this.intents.set(intents);
    this.orders.set(orders);
  }

  onNetworkChange(): void {
    this.asset.set(ASSETS[this.network()][0]);
  }

  async createIntent(): Promise<void> {
    if (!this.amount().trim() || this.saving()) return;
    this.saving.set(true);
    const created = await this.api.createIntent({
      order_id: this.orderId(),
      network: this.network(),
      asset: this.asset(),
      amount: this.amount().trim(),
    });
    this.saving.set(false);
    if (!created) return;
    this.selected.set(created);
    this.txHash.set('');
    this.amount.set('');
    this.intents.set(await this.api.list());
  }

  async confirm(): Promise<void> {
    const intent = this.selected();
    if (!intent || !this.txHash().trim() || this.confirming()) return;
    this.confirming.set(true);
    const settlement = await this.api.confirm(intent.id, this.txHash().trim());
    this.confirming.set(false);
    if (!settlement) return;
    this.intents.set(await this.api.list());
    const updated = this.intents().find((i) => i.id === intent.id);
    this.selected.set(updated ?? intent);
    this.txHash.set('');
  }

  async reconcile(): Promise<void> {
    if (this.reconciling()) return;
    this.reconciling.set(true);
    const summary = await this.api.reconcile();
    this.reconciling.set(false);
    if (!summary) return;
    this.reconcileMessage.set(
      `${summary.checked} verificadas, ${summary.confirmed} confirmadas, ${summary.failed} falhas, ${summary.skipped} ignoradas.`,
    );
    this.intents.set(await this.api.list());
  }
}
