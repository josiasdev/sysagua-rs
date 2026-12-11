import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { BillingApi, Plan, Subscription } from '../../core/api/billing.api';

@Component({
  selector: 'app-billing-page',
  imports: [FormsModule],
  template: `
    <div class="space-y-4">
      <div>
        <h1 class="text-2xl font-semibold">Assinatura</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Gerencie seu plano e pagamento (Pix, cartão ou boleto).</p>
      </div>

      @if (subscription()) {
        <div class="rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm">
          <p class="text-sm">Status: <span class="font-medium">{{ subscription()!.status }}</span></p>
          @if (subscription()!.trial_ends_at) {
            <p class="mt-1 text-sm text-[hsl(var(--muted-foreground))]">Teste grátis até: {{ subscription()!.trial_ends_at }}</p>
          }
        </div>
      } @else {
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Nenhuma assinatura encontrada.</p>
      }

      <div class="grid gap-4 md:grid-cols-2">
        @for (plan of plans(); track plan.id) {
          <div class="rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm">
            <p class="text-lg font-semibold">{{ plan.name }}</p>
            <p class="mt-1 text-2xl font-bold">R$ {{ (plan.price_cents / 100).toFixed(2).replace('.', ',') }}<span class="text-sm font-normal text-[hsl(var(--muted-foreground))]">/mês</span></p>
            <label class="mt-3 block text-sm">
              <span class="mb-1 block font-medium">Forma de pagamento</span>
              <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm" [(ngModel)]="method">
                <option value="PIX">Pix</option>
                <option value="CREDIT_CARD">Cartão de crédito</option>
                <option value="DEBIT_CARD">Cartão de débito</option>
                <option value="BOLETO">Boleto</option>
              </select>
            </label>
            <button class="mt-3 w-full rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-white disabled:opacity-60"
              [disabled]="loading()" (click)="pay(plan.code)">
              {{ loading() ? 'Gerando...' : 'Assinar / Pagar' }}
            </button>
          </div>
        }
      </div>

      @if (checkoutUrl()) {
        <div class="rounded-lg border border-green-200 bg-green-50 p-4 text-sm">
          <p class="font-medium text-green-800">Pagamento gerado.</p>
          <p class="mt-1 text-green-700">Link de pagamento: <a class="underline" [href]="checkoutUrl()" target="_blank">{{ checkoutUrl() }}</a></p>
        </div>
      }

      @if (api.error()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ api.error() }}</p>
      }
    </div>
  `,
})
export class BillingPage implements OnInit {
  readonly api = inject(BillingApi);
  readonly plans = signal<Plan[]>([]);
  readonly subscription = signal<Subscription | null>(null);
  readonly loading = signal(false);
  readonly checkoutUrl = signal('');
  method = 'PIX';

  ngOnInit(): void { void this.load(); }

  async load(): Promise<void> {
    const [plans, sub] = await Promise.all([this.api.plans(), this.api.subscription()]);
    this.plans.set(plans);
    this.subscription.set(sub);
  }

  async pay(planCode: string): Promise<void> {
    this.loading.set(true);
    const res = await this.api.checkout(planCode, this.method);
    this.loading.set(false);
    if (res) this.checkoutUrl.set(res.checkout_url);
  }
}
