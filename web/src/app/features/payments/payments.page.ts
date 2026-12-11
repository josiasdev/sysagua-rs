import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { PaymentsApi } from '../../core/api/payments.api';
import { OrdersApi } from '../../core/api/orders.api';
import { Order, PaymentIntent, PixCharge, PriceQuote } from '../../core/api/api.types';
import { formatCrypto, formatMoney, shortHash, statusLabelPt } from '../../core/util/format';

@Component({
  selector: 'app-payments-page',
  imports: [FormsModule],
  template: `
    <div class="space-y-4">
      <div class="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 class="text-2xl font-semibold">Receber pagamento</h1>
          <p class="text-sm text-[hsl(var(--muted-foreground))]">Passo a passo simples. Voce pode receber em Pix (teste) ou em Stellar (XLM).</p>
        </div>
        <div class="text-right">
          <button class="rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm font-medium disabled:opacity-60"
            type="button" [disabled]="reconciling()" (click)="reconcile()">
            {{ reconciling() ? 'Conferindo...' : 'Conferir pagamentos pendentes' }}
          </button>
          @if (reconcileMessage()) {
            <p class="mt-1 text-xs text-[hsl(var(--muted-foreground))]">{{ reconcileMessage() }}</p>
          }
        </div>
      </div>

      <div class="grid gap-4 lg:grid-cols-2">
        <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm"
          (ngSubmit)="createStellarCharge()">
          <p class="font-medium">1. Valor em reais</p>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Quanto o cliente vai pagar (R$)</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="amountBrl" [(ngModel)]="amountBrl" (ngModelChange)="quote.set(null)" placeholder="10,00" />
          </label>
          <div class="flex flex-wrap items-center gap-2">
            <button class="rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm font-medium disabled:opacity-60"
              type="button" [disabled]="quoting() || !amountBrl().trim()" (click)="loadQuote()">
              {{ quoting() ? 'Calculando...' : 'Calcular valor em XLM' }}
            </button>
            @if (quote()) {
              <p class="text-sm text-[hsl(var(--muted-foreground))]">
                Aproximado: <span class="font-medium text-[hsl(var(--foreground))]">{{ formatCrypto(quote()!.amount_asset, 'XLM') }}</span>
              </p>
            }
          </div>
          @if (!quote()) {
            <label class="text-sm">
              <span class="mb-1 block font-medium">Valor em XLM (manual)</span>
              <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
                name="manualAssetAmount" [ngModel]="manualAssetAmount()" (ngModelChange)="manualAssetAmount.set($event)" placeholder="Ex.: 12.5" />
              <span class="mt-1 block text-xs text-[hsl(var(--muted-foreground))]">Se a cotacao automatica falhar, informe o valor em XLM manualmente.</span>
            </label>
          }
          <p class="text-xs text-[hsl(var(--muted-foreground))]">Conversao aproximada (rede Stellar de teste). O valor final pode variar.</p>

          <p class="pt-2 font-medium">2. Gerar cobranca</p>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Vincular a um pedido (opcional)</span>
            <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
              name="order" [(ngModel)]="orderId">
              <option [ngValue]="null">Sem pedido</option>
              @for (order of orders(); track order.id) {
                <option [ngValue]="order.id">Pedido #{{ order.id }} - {{ formatMoney(order.total) }}</option>
              }
            </select>
          </label>
          <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
            type="submit" [disabled]="saving() || !amountBrl().trim() || (!quote() && !manualAssetAmount().trim())">
            {{ saving() ? 'Gerando...' : 'Gerar cobranca em XLM' }}
          </button>

          <div class="border-t border-[hsl(var(--border))] pt-3">
            <p class="font-medium">Opcao: receber por Pix (modo teste)</p>
            <p class="mt-1 text-xs text-[hsl(var(--muted-foreground))]">Gera um codigo Pix de teste para simular o pagamento.</p>
            <button class="mt-2 rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm font-medium disabled:opacity-60"
              type="button" [disabled]="pixSaving() || !amountBrl().trim()" (click)="createPix()">
              {{ pixSaving() ? 'Gerando...' : 'Gerar Pix de teste' }}
            </button>
          </div>
        </form>

        <div class="space-y-3">
          @if (pixCharge()) {
            <div class="rounded-lg border border-[hsl(var(--primary))] bg-[hsl(var(--card))] p-4 shadow-sm">
              <p class="text-sm font-medium">Pix de teste gerado</p>
              <p class="mt-1 text-sm">Valor: <span class="font-medium">{{ formatMoney(pixCharge()!.amount_brl) }}</span></p>
              <p class="mt-2 text-xs text-[hsl(var(--muted-foreground))]">Copie o codigo e pague no app do banco (modo teste).</p>
              <textarea class="mt-2 w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-xs" rows="3" readonly>{{ pixCharge()!.copy_paste_code }}</textarea>
              <div class="mt-3 flex items-center gap-2">
                <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
                  type="button" [disabled]="pixConfirming()" (click)="confirmPix()">
                  {{ pixConfirming() ? 'Conferindo...' : 'Ja paguei' }}
                </button>
                <span class="text-sm text-[hsl(var(--muted-foreground))]">{{ pixCharge()!.status_label_pt }}</span>
              </div>
            </div>
          }

          @if (selected()) {
            <div class="rounded-lg border border-[hsl(var(--primary))] bg-[hsl(var(--card))] p-4 shadow-sm">
              <p class="text-sm font-medium">Cobranca em XLM (Stellar - teste)</p>
              <p class="mt-2 text-xs text-[hsl(var(--muted-foreground))]">Peça para o cliente enviar o valor para o endereco abaixo. Depois cole o comprovante.</p>
              <div class="mt-3 grid gap-2 text-sm">
                <p><span class="text-[hsl(var(--muted-foreground))]">Valor a receber:</span> <span class="font-medium">{{ formatCrypto(selected()!.amount, selected()!.asset) }}</span></p>
                <p><span class="text-[hsl(var(--muted-foreground))]">Endereco para receber (Stellar):</span></p>
                <code class="break-all rounded bg-[hsl(var(--muted))] p-2 text-xs">{{ selected()!.destination_address }}</code>
                <p class="text-xs text-[hsl(var(--muted-foreground))]">Codigo da cobranca: {{ selected()!.reference }}</p>
              </div>
              <div class="mt-4 space-y-2">
                <label class="text-sm">
                  <span class="mb-1 block font-medium">Comprovante (codigo da transacao)</span>
                  <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
                    name="txHash" [(ngModel)]="txHash" placeholder="Cole o codigo do comprovante" />
                </label>
                <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
                  type="button" [disabled]="confirming() || !txHash().trim()" (click)="confirm()">
                  {{ confirming() ? 'Conferindo...' : 'Conferir pagamento' }}
                </button>
              </div>
              <details class="mt-3 text-xs text-[hsl(var(--muted-foreground))]">
                <summary class="cursor-pointer">Detalhes tecnicos</summary>
                <p class="mt-2">Rede: Stellar testnet. Status: {{ selected()!.status }}. Hash: {{ selected()!.tx_hash || '--' }}</p>
              </details>
            </div>
          }
        </div>
      </div>

      @if (api.error()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ api.error() }}</p>
      }

      <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
        <table class="w-full text-left text-sm">
          <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
            <tr>
              <th class="px-4 py-2 font-medium">Tipo</th>
              <th class="px-4 py-2 font-medium">Valor</th>
              <th class="px-4 py-2 font-medium">Situacao</th>
              <th class="px-4 py-2 font-medium">Pedido</th>
              <th class="px-4 py-2 font-medium">Comprovante</th>
            </tr>
          </thead>
          <tbody>
            @for (intent of intents(); track intent.id) {
              <tr class="border-t border-[hsl(var(--border))] cursor-pointer" (click)="selected.set(intent)">
                <td class="px-4 py-2">{{ intent.network === 'stellar' ? 'Stellar (XLM)' : 'Solana' }}</td>
                <td class="px-4 py-2">{{ formatCrypto(intent.amount, intent.asset) }}</td>
                <td class="px-4 py-2">
                  <span class="rounded-full px-2 py-0.5 text-xs"
                    [class]="intent.status === 'confirmed' ? 'bg-green-100 text-green-800' : 'bg-amber-100 text-amber-800'">
                    {{ statusLabelPt(intent.status) }}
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
  readonly quote = signal<PriceQuote | null>(null);
  readonly pixCharge = signal<PixCharge | null>(null);
  readonly saving = signal(false);
  readonly confirming = signal(false);
  readonly reconciling = signal(false);
  readonly quoting = signal(false);
  readonly pixSaving = signal(false);
  readonly pixConfirming = signal(false);
  readonly reconcileMessage = signal('');
  readonly formatCrypto = formatCrypto;
  readonly formatMoney = formatMoney;
  readonly shortHash = shortHash;
  readonly statusLabelPt = statusLabelPt;

  readonly amountBrl = signal('');
  readonly manualAssetAmount = signal('');
  readonly orderId = signal<number | null>(null);
  readonly txHash = signal('');

  ngOnInit(): void {
    void this.load();
  }

  private async load(): Promise<void> {
    const [intents, orders] = await Promise.all([this.api.list(), this.ordersApi.list()]);
    this.intents.set(intents);
    this.orders.set(orders);
  }

  private normalizeAmount(value: string): string {
    return value.replace(',', '.').trim();
  }

  async loadQuote(): Promise<void> {
    const amount = this.normalizeAmount(this.amountBrl());
    if (!amount || this.quoting()) return;
    this.quoting.set(true);
    this.quote.set(await this.api.quoteBrl('XLM', amount));
    this.quoting.set(false);
  }

  async createStellarCharge(): Promise<void> {
    const amount = this.normalizeAmount(this.amountBrl());
    if (!amount || this.saving()) return;
    this.saving.set(true);
    if (!this.quote()) {
      this.quote.set(await this.api.quoteBrl('XLM', amount));
    }
    const assetAmount = this.quote()?.amount_asset || this.normalizeAmount(this.manualAssetAmount());
    if (!assetAmount) {
      this.saving.set(false);
      this.api.error.set('Nao foi possivel calcular a cotacao. Informe o valor em XLM manualmente.');
      return;
    }
    this.api.error.set(null);
    const created = await this.api.createIntent({
      order_id: this.orderId(),
      network: 'stellar',
      asset: 'XLM',
      amount: assetAmount,
    });
    this.saving.set(false);
    if (!created) return;
    this.selected.set(created);
    this.txHash.set('');
    this.manualAssetAmount.set('');
    this.intents.set(await this.api.list());
  }

  async createPix(): Promise<void> {
    const amount = this.normalizeAmount(this.amountBrl());
    if (!amount || this.pixSaving()) return;
    this.pixSaving.set(true);
    this.pixCharge.set(await this.api.createPixCharge(amount, 'Pagamento SysAgua'));
    this.pixSaving.set(false);
  }

  async confirmPix(): Promise<void> {
    const charge = this.pixCharge();
    if (!charge || this.pixConfirming()) return;
    this.pixConfirming.set(true);
    const ok = await this.api.confirmPixCharge(charge.id);
    this.pixConfirming.set(false);
    if (!ok) return;
    this.pixCharge.set({ ...charge, status: ok.status, status_label_pt: ok.status_label_pt });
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
      `${summary.checked} verificadas, ${summary.confirmed} confirmadas, ${summary.failed} com problema, ${summary.skipped} sem mudanca.`,
    );
    this.intents.set(await this.api.list());
  }
}
