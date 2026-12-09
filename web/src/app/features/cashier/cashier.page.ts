import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { OperationsApi } from '../../core/api/operations.api';
import { CashierView } from '../../core/api/api.types';
import { formatMoney } from '../../core/util/format';

@Component({
  selector: 'app-cashier-page',
  imports: [FormsModule],
  template: `
    <div class="space-y-4">
      <div>
        <h1 class="text-2xl font-semibold">Caixa</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Saldo consolidado e lancamentos manuais.</p>
      </div>

      <div class="rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm">
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Saldo atual</p>
        <p class="mt-1 text-3xl font-semibold">{{ formatMoney(cashier().balance) }}</p>
      </div>

      <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 sm:grid-cols-4 shadow-sm"
        (ngSubmit)="create()">
        <label class="text-sm">
          <span class="mb-1 block font-medium">Tipo</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="type" [(ngModel)]="type">
            <option value="INCOME">Entrada</option>
            <option value="EXPENSE">Saida</option>
          </select>
        </label>
        <label class="text-sm">
          <span class="mb-1 block font-medium">Valor</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
            name="amount" [(ngModel)]="amount" placeholder="0.00" />
        </label>
        <label class="text-sm sm:col-span-2">
          <span class="mb-1 block font-medium">Descricao</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
            name="description" [(ngModel)]="description" required />
        </label>
        <div class="sm:col-span-4">
          <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
            type="submit" [disabled]="!amount().trim() || !description().trim()">
            Lancar
          </button>
        </div>
      </form>

      @if (operations.error()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ operations.error() }}</p>
      }

      <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
        <table class="w-full text-left text-sm">
          <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
            <tr>
              <th class="px-4 py-2 font-medium">ID</th>
              <th class="px-4 py-2 font-medium">Tipo</th>
              <th class="px-4 py-2 font-medium">Valor</th>
              <th class="px-4 py-2 font-medium">Descricao</th>
              <th class="px-4 py-2 font-medium">Origem</th>
              <th class="px-4 py-2 font-medium">Data</th>
            </tr>
          </thead>
          <tbody>
            @for (transaction of cashier().transactions; track transaction.id) {
              <tr class="border-t border-[hsl(var(--border))]">
                <td class="px-4 py-2">{{ transaction.id }}</td>
                <td class="px-4 py-2">{{ transaction.type === 'INCOME' ? 'Entrada' : 'Saida' }}</td>
                <td class="px-4 py-2">{{ formatMoney(transaction.amount) }}</td>
                <td class="px-4 py-2">{{ transaction.description }}</td>
                <td class="px-4 py-2">
                  {{ transaction.order_id ? 'Pedido #' + transaction.order_id : transaction.purchase_id ? 'Compra #' + transaction.purchase_id : 'Manual' }}
                </td>
                <td class="px-4 py-2">{{ transaction.created_at }}</td>
              </tr>
            } @empty {
              <tr><td class="px-4 py-6 text-center text-[hsl(var(--muted-foreground))]" colspan="6">Nenhum lancamento.</td></tr>
            }
          </tbody>
        </table>
      </div>
    </div>
  `,
})
export class CashierPage implements OnInit {
  readonly operations = inject(OperationsApi);
  readonly cashier = signal<CashierView>({ balance: '0', transactions: [] });
  readonly formatMoney = formatMoney;

  readonly type = signal<'INCOME' | 'EXPENSE'>('INCOME');
  readonly amount = signal('');
  readonly description = signal('');

  ngOnInit(): void {
    void this.load();
  }

  private async load(): Promise<void> {
    this.cashier.set(await this.operations.cashier());
  }

  async create(): Promise<void> {
    if (!this.amount().trim() || !this.description().trim()) return;
    const created = await this.operations.createTransaction({
      amount: this.amount().trim(),
      type: this.type(),
      description: this.description().trim(),
    });
    if (!created) return;
    this.amount.set('');
    this.description.set('');
    await this.load();
  }
}
