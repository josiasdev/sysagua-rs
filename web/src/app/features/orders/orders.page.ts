import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { OrdersApi } from '../../core/api/orders.api';
import { CustomersApi } from '../../core/api/customers.api';
import { CatalogApi } from '../../core/api/catalog.api';
import { Customer, DeliveryPerson, Order, Product } from '../../core/api/api.types';
import { formatMoney } from '../../core/util/format';

@Component({
  selector: 'app-orders-page',
  imports: [FormsModule],
  template: `
    <div class="space-y-4">
      <div>
        <h1 class="text-2xl font-semibold">Pedidos</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Criacao e acompanhamento de pedidos.</p>
      </div>

      <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 sm:grid-cols-3 shadow-sm"
        (ngSubmit)="create()">
        <label class="text-sm">
          <span class="mb-1 block font-medium">Cliente</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="customer" [(ngModel)]="customerId">
            <option [ngValue]="null">Sem cliente</option>
            @for (c of customers(); track c.id) {
              <option [ngValue]="c.id">{{ c.name }}</option>
            }
          </select>
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Entregador</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="delivery" [(ngModel)]="deliveryPersonId">
            <option [ngValue]="null">Sem entregador</option>
            @for (d of deliveryPersons(); track d.id) {
              <option [ngValue]="d.id">{{ d.name }}</option>
            }
          </select>
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Forma de pagamento</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="method" [(ngModel)]="paymentMethod">
            <option value="PIX">PIX</option>
            <option value="MONEY">Dinheiro</option>
            <option value="CREDIT">Credito</option>
            <option value="DEBIT">Debito</option>
            <option value="TICKET">Boleto</option>
          </select>
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Produto</span>
          <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
            name="product" [(ngModel)]="productId" (ngModelChange)="applyProductPrice($event)">
            <option [ngValue]="null">Selecione</option>
            @for (p of products(); track p.id) {
              <option [ngValue]="p.id">{{ p.name }} ({{ formatMoney(p.price) }})</option>
            }
          </select>
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Quantidade</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm" type="number" min="1"
            name="quantity" [(ngModel)]="quantity" />
        </label>

        <label class="text-sm">
          <span class="mb-1 block font-medium">Preco unitario</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
            name="unitPrice" [(ngModel)]="unitPrice" placeholder="10.00" />
        </label>

        <div class="sm:col-span-3 flex items-center justify-between gap-3">
          <p class="text-sm text-[hsl(var(--muted-foreground))]">
            Total previsto: <span class="font-medium text-[hsl(var(--foreground))]">{{ formatMoney(totalPreview()) }}</span>
          </p>
          <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
            type="submit" [disabled]="saving() || !productId()">
            {{ saving() ? 'Criando...' : 'Criar pedido' }}
          </button>
        </div>
      </form>

      @if (api.error()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ api.error() }}</p>
      }

      <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
        <table class="w-full text-left text-sm">
          <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
            <tr>
              <th class="px-4 py-2 font-medium">ID</th>
              <th class="px-4 py-2 font-medium">Total</th>
              <th class="px-4 py-2 font-medium">Pago</th>
              <th class="px-4 py-2 font-medium">Saldo</th>
              <th class="px-4 py-2 font-medium">Pagamento</th>
              <th class="px-4 py-2 font-medium">Entrega</th>
            </tr>
          </thead>
          <tbody>
            @for (order of orders(); track order.id) {
              <tr class="border-t border-[hsl(var(--border))]">
                <td class="px-4 py-2">{{ order.id }}</td>
                <td class="px-4 py-2">{{ formatMoney(order.total) }}</td>
                <td class="px-4 py-2">{{ formatMoney(order.paid_amount) }}</td>
                <td class="px-4 py-2">{{ formatMoney(order.balance) }}</td>
                <td class="px-4 py-2">{{ order.payment_status || '--' }}</td>
                <td class="px-4 py-2">{{ order.delivery_status }}</td>
              </tr>
            } @empty {
              <tr>
                <td class="px-4 py-6 text-center text-[hsl(var(--muted-foreground))]" colspan="6">
                  {{ api.loading() ? 'Carregando...' : 'Nenhum pedido cadastrado.' }}
                </td>
              </tr>
            }
          </tbody>
        </table>
      </div>
    </div>
  `,
})
export class OrdersPage implements OnInit {
  readonly api = inject(OrdersApi);
  private readonly customersApi = inject(CustomersApi);
  private readonly catalog = inject(CatalogApi);

  readonly orders = signal<Order[]>([]);
  readonly customers = signal<Customer[]>([]);
  readonly products = signal<Product[]>([]);
  readonly deliveryPersons = signal<DeliveryPerson[]>([]);
  readonly saving = signal(false);
  readonly formatMoney = formatMoney;

  readonly customerId = signal<number | null>(null);
  readonly deliveryPersonId = signal<number | null>(null);
  readonly productId = signal<number | null>(null);
  readonly quantity = signal(1);
  readonly unitPrice = signal('');
  readonly paymentMethod = signal('PIX');

  ngOnInit(): void {
    void this.loadAll();
  }

  private async loadAll(): Promise<void> {
    const [orders, customers, products, deliveryPersons] = await Promise.all([
      this.api.list(),
      this.customersApi.list(),
      this.catalog.products(),
      this.catalog.deliveryPersons(),
    ]);
    this.orders.set(orders);
    this.customers.set(customers);
    this.products.set(products);
    this.deliveryPersons.set(deliveryPersons);
  }

  totalPreview(): string {
    const qty = Number(this.quantity());
    const price = Number(this.unitPrice());
    if (!Number.isFinite(qty) || !Number.isFinite(price)) return '0';
    return (qty * price).toFixed(2);
  }

  applyProductPrice(id: number | null): void {
    const product = this.products().find((p) => p.id === id);
    this.unitPrice.set(product?.price ?? '');
  }

  async create(): Promise<void> {
    if (!this.productId() || this.saving()) return;
    this.saving.set(true);
    const created = await this.api.create({
      customer_id: this.customerId(),
      delivery_person_id: this.deliveryPersonId(),
      payment_method: this.paymentMethod(),
      payment_status: 'PENDING',
      paid_amount: '0',
      items: [
        {
          product_id: this.productId()!,
          quantity: Number(this.quantity()) || 1,
          unit_price: this.unitPrice() || '0.00',
        },
      ],
    });
    this.saving.set(false);
    if (!created) return;
    this.productId.set(null);
    this.quantity.set(1);
    this.unitPrice.set('');
    await this.loadAll();
  }
}
