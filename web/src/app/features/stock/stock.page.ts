import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { CatalogApi } from '../../core/api/catalog.api';
import { OperationsApi } from '../../core/api/operations.api';
import { Product, Stock } from '../../core/api/api.types';

@Component({
  selector: 'app-stock-page',
  imports: [FormsModule],
  template: `
    <div class="space-y-4">
      <div>
        <h1 class="text-2xl font-semibold">Estoque</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Saldos, entradas e baixas por produto.</p>
      </div>

      <div class="grid gap-4 lg:grid-cols-2">
        <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm"
          (ngSubmit)="createStock()">
          <p class="font-medium">Cadastrar estoque</p>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Produto</span>
            <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
              name="product" [(ngModel)]="productId">
              <option [ngValue]="null">Selecione</option>
              @for (product of products(); track product.id) {
                <option [ngValue]="product.id">{{ product.name }}</option>
              }
            </select>
          </label>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Quantidade inicial</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm" type="number" min="0"
              name="initial" [(ngModel)]="initialQuantity" />
          </label>
          <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
            type="submit" [disabled]="!productId()">Cadastrar</button>
        </form>

        <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 shadow-sm"
          (ngSubmit)="addMovement()">
          <p class="font-medium">Movimentar estoque</p>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Estoque</span>
            <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
              name="stock" [(ngModel)]="stockId">
              <option [ngValue]="null">Selecione</option>
              @for (item of stock(); track item.id) {
                <option [ngValue]="item.id">#{{ item.id }} - produto {{ item.product_id }} ({{ item.current_quantity }})</option>
              }
            </select>
          </label>
          <div class="grid gap-3 sm:grid-cols-2">
            <label class="text-sm">
              <span class="mb-1 block font-medium">Tipo</span>
              <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
                name="movementType" [(ngModel)]="movementType">
                <option value="ENTRY">Entrada</option>
                <option value="WITHDRAWAL">Baixa</option>
              </select>
            </label>
            <label class="text-sm">
              <span class="mb-1 block font-medium">Quantidade</span>
              <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm" type="number" min="1"
                name="movementQuantity" [(ngModel)]="movementQuantity" />
            </label>
          </div>
          <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
            type="submit" [disabled]="!stockId()">Registrar movimento</button>
        </form>
      </div>

      @if (operations.error()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ operations.error() }}</p>
      }

      <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
        <table class="w-full text-left text-sm">
          <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
            <tr>
              <th class="px-4 py-2 font-medium">ID</th>
              <th class="px-4 py-2 font-medium">Produto</th>
              <th class="px-4 py-2 font-medium">Inicial</th>
              <th class="px-4 py-2 font-medium">Entradas</th>
              <th class="px-4 py-2 font-medium">Baixas</th>
              <th class="px-4 py-2 font-medium">Saldo</th>
            </tr>
          </thead>
          <tbody>
            @for (item of stock(); track item.id) {
              <tr class="border-t border-[hsl(var(--border))]">
                <td class="px-4 py-2">{{ item.id }}</td>
                <td class="px-4 py-2">{{ item.product_id }}</td>
                <td class="px-4 py-2">{{ item.initial_quantity }}</td>
                <td class="px-4 py-2">{{ item.total_entries }}</td>
                <td class="px-4 py-2">{{ item.total_withdrawals }}</td>
                <td class="px-4 py-2 font-medium">{{ item.current_quantity }}</td>
              </tr>
            } @empty {
              <tr><td class="px-4 py-6 text-center text-[hsl(var(--muted-foreground))]" colspan="6">Nenhum estoque cadastrado.</td></tr>
            }
          </tbody>
        </table>
      </div>
    </div>
  `,
})
export class StockPage implements OnInit {
  readonly operations = inject(OperationsApi);
  private readonly catalog = inject(CatalogApi);

  readonly products = signal<Product[]>([]);
  readonly stock = signal<Stock[]>([]);

  readonly productId = signal<number | null>(null);
  readonly initialQuantity = signal(0);
  readonly stockId = signal<number | null>(null);
  readonly movementType = signal<'ENTRY' | 'WITHDRAWAL'>('ENTRY');
  readonly movementQuantity = signal(1);

  ngOnInit(): void {
    void this.loadAll();
  }

  private async loadAll(): Promise<void> {
    const [products, stock] = await Promise.all([
      this.catalog.products(),
      this.operations.stock(),
    ]);
    this.products.set(products);
    this.stock.set(stock);
  }

  async createStock(): Promise<void> {
    if (!this.productId()) return;
    const created = await this.operations.createStock({
      product_id: this.productId()!,
      initial_quantity: Number(this.initialQuantity()) || 0,
    });
    if (!created) return;
    this.productId.set(null);
    this.initialQuantity.set(0);
    this.stock.set(await this.operations.stock());
  }

  async addMovement(): Promise<void> {
    if (!this.stockId()) return;
    const created = await this.operations.addMovement({
      stock_id: this.stockId()!,
      type: this.movementType(),
      quantity: Number(this.movementQuantity()) || 1,
      description: 'Movimento manual',
    });
    if (!created) return;
    this.movementQuantity.set(1);
    this.stock.set(await this.operations.stock());
  }
}
