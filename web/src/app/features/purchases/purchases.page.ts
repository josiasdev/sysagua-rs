import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { CatalogApi } from '../../core/api/catalog.api';
import { OperationsApi } from '../../core/api/operations.api';
import { Product, Purchase, Supplier } from '../../core/api/api.types';
import { formatMoney } from '../../core/util/format';
import { formatBrlInput, parseBrlInput } from '../../core/util/mask';

@Component({
  selector: 'app-purchases-page',
  imports: [FormsModule],
  template: `
    <div class="space-y-4">
      <div>
        <h1 class="text-2xl font-semibold">Compras</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Entrada de produtos e contas a pagar.</p>
      </div>

      <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 sm:grid-cols-3 shadow-sm"
        (ngSubmit)="create()">
        <label class="text-sm">
          <span class="mb-1 block font-medium">Fornecedor</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="supplier" [(ngModel)]="supplierId">
            <option [ngValue]="null">Sem fornecedor</option>
            @for (supplier of suppliers(); track supplier.id) {
              <option [ngValue]="supplier.id">{{ supplier.social_reason }}</option>
            }
          </select>
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Produto</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="product" [(ngModel)]="productId" (ngModelChange)="applyProductPrice($event)">
            <option [ngValue]="null">Selecione</option>
            @for (product of products(); track product.id) {
              <option [ngValue]="product.id">{{ product.name }}</option>
            }
          </select>
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Quantidade</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm" type="number" min="1"
            name="quantity" [(ngModel)]="quantity" />
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Custo unitario</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
            name="unitPrice" [ngModel]="unitPrice()" (ngModelChange)="unitPrice.set($event)" (blur)="unitPrice.set(formatBrlInput(unitPrice()))" placeholder="0,00" />
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Status</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="status" [(ngModel)]="paymentStatus">
            <option value="PENDING">Pendente</option>
            <option value="PAID">Pago</option>
          </select>
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">NF-e (opcional)</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
            name="nfe" [(ngModel)]="nfe" placeholder="Numero da nota, se houver" />
          <span class="mt-1 block text-xs text-[hsl(var(--muted-foreground))]">Pode deixar em branco.</span>
        </label>

        <div class="sm:col-span-3 flex items-center justify-between gap-3">
          <p class="text-sm text-[hsl(var(--muted-foreground))]">
            Total previsto: <span class="font-medium text-[hsl(var(--foreground))]">{{ formatMoney(totalPreview()) }}</span>
          </p>
          <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
            type="submit" [disabled]="saving() || !productId()">
            {{ saving() ? 'Salvando...' : 'Registrar compra' }}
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
              <th class="px-4 py-2 font-medium">Fornecedor</th>
              <th class="px-4 py-2 font-medium">Total</th>
              <th class="px-4 py-2 font-medium">Pago</th>
              <th class="px-4 py-2 font-medium">Saldo</th>
              <th class="px-4 py-2 font-medium">Pagamento</th>
            </tr>
          </thead>
          <tbody>
            @for (purchase of purchases(); track purchase.id) {
              <tr class="border-t border-[hsl(var(--border))]">
                <td class="px-4 py-2">{{ purchase.id }}</td>
                <td class="px-4 py-2">{{ purchase.supplier_id ?? '--' }}</td>
                <td class="px-4 py-2">{{ formatMoney(purchase.total) }}</td>
                <td class="px-4 py-2">{{ formatMoney(purchase.paid_amount) }}</td>
                <td class="px-4 py-2">{{ formatMoney(purchase.balance) }}</td>
                <td class="px-4 py-2">{{ purchase.payment_status || '--' }}</td>
              </tr>
            } @empty {
              <tr><td class="px-4 py-6 text-center text-[hsl(var(--muted-foreground))]" colspan="6">Nenhuma compra registrada.</td></tr>
            }
          </tbody>
        </table>
      </div>
    </div>
  `,
})
export class PurchasesPage implements OnInit {
  readonly operations = inject(OperationsApi);
  private readonly catalog = inject(CatalogApi);

  readonly purchases = signal<Purchase[]>([]);
  readonly suppliers = signal<Supplier[]>([]);
  readonly products = signal<Product[]>([]);
  readonly saving = signal(false);
  readonly formatMoney = formatMoney;
  readonly formatBrlInput = formatBrlInput;

  readonly supplierId = signal<number | null>(null);
  readonly productId = signal<number | null>(null);
  readonly quantity = signal(1);
  readonly unitPrice = signal('');
  readonly paymentStatus = signal('PENDING');
  readonly nfe = signal('');

  ngOnInit(): void {
    void this.loadAll();
  }

  private async loadAll(): Promise<void> {
    const [purchases, suppliers, products] = await Promise.all([
      this.operations.purchases(),
      this.operations.suppliers(),
      this.catalog.products(),
    ]);
    this.purchases.set(purchases);
    this.suppliers.set(suppliers);
    this.products.set(products);
  }

  totalPreview(): string {
    const qty = Number(this.quantity());
    const price = Number(parseBrlInput(this.unitPrice()));
    if (!Number.isFinite(qty) || !Number.isFinite(price)) return '0';
    return (qty * price).toFixed(2);
  }

  applyProductPrice(id: number | null): void {
    const product = this.products().find((p) => p.id === id);
    const cost = product?.cost ?? '';
    this.unitPrice.set(cost ? formatBrlInput(cost) : '');
  }

  async create(): Promise<void> {
    if (!this.productId() || this.saving()) return;
    this.saving.set(true);
    const created = await this.operations.createPurchase({
      supplier_id: this.supplierId(),
      payment_status: this.paymentStatus(),
      payment_method: 'PIX',
      paid_amount: this.paymentStatus() === 'PAID' ? this.totalPreview() : '0',
      nfe: this.nfe().trim() || null,
      items: [
        {
          product_id: this.productId()!,
          quantity: Number(this.quantity()) || 1,
          unit_price: parseBrlInput(this.unitPrice()) || '0.00',
        },
      ],
    });
    this.saving.set(false);
    if (!created) return;
    this.productId.set(null);
    this.quantity.set(1);
    this.unitPrice.set('');
    this.nfe.set('');
    this.purchases.set(await this.operations.purchases());
  }
}
