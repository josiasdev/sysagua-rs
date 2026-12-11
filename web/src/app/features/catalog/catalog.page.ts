import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { CatalogApi } from '../../core/api/catalog.api';
import { OperationsApi } from '../../core/api/operations.api';
import { DeliveryPerson, Product, Supplier } from '../../core/api/api.types';
import { formatMoney } from '../../core/util/format';
import { digitsOnly, formatCnpj, formatPhone, isValidCnpj } from '../../core/util/mask';

@Component({
  selector: 'app-catalog-page',
  imports: [FormsModule],
  template: `
    <div class="space-y-6">
      <div>
        <h1 class="text-2xl font-semibold">Cadastros</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Produtos, fornecedores e entregadores.</p>
      </div>

      <section class="space-y-3">
        <h2 class="text-lg font-medium">Produtos</h2>
        <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 sm:grid-cols-5 shadow-sm"
          (ngSubmit)="createProduct()">
          <label class="text-sm sm:col-span-2">
            <span class="mb-1 block font-medium">Nome</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="productName" [(ngModel)]="productName" required />
          </label>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Preco</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="productPrice" [(ngModel)]="productPrice" placeholder="0.00" />
          </label>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Custo</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="productCost" [(ngModel)]="productCost" placeholder="0.00" />
          </label>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Unidade</span>
            <select class="w-full rounded-md border border-[hsl(var(--border))] bg-white px-3 py-2 text-sm"
              name="productUnit" [(ngModel)]="productUnit">
              @for (unit of units; track unit) {
                <option [value]="unit">{{ unit }}</option>
              }
            </select>
          </label>
          <div class="sm:col-span-5">
            <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
              type="submit" [disabled]="!productName().trim()">Cadastrar produto</button>
          </div>
        </form>
        <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
          <table class="w-full text-left text-sm">
            <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
              <tr>
                <th class="px-4 py-2 font-medium">ID</th>
                <th class="px-4 py-2 font-medium">Nome</th>
                <th class="px-4 py-2 font-medium">Preco</th>
                <th class="px-4 py-2 font-medium">Unidade</th>
                <th class="px-4 py-2 font-medium">Status</th>
              </tr>
            </thead>
            <tbody>
              @for (product of products(); track product.id) {
                <tr class="border-t border-[hsl(var(--border))]">
                  <td class="px-4 py-2">{{ product.id }}</td>
                  <td class="px-4 py-2 font-medium">{{ product.name }}</td>
                  <td class="px-4 py-2">{{ formatMoney(product.price) }}</td>
                  <td class="px-4 py-2">{{ product.unit }}</td>
                  <td class="px-4 py-2">{{ product.active ? 'Ativo' : 'Inativo' }}</td>
                </tr>
              } @empty {
                <tr><td class="px-4 py-4 text-center text-[hsl(var(--muted-foreground))]" colspan="5">Nenhum produto.</td></tr>
              }
            </tbody>
          </table>
        </div>
      </section>

      <section class="space-y-3">
        <h2 class="text-lg font-medium">Fornecedores</h2>
        <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 sm:grid-cols-4 shadow-sm"
          (ngSubmit)="createSupplier()">
          <label class="text-sm sm:col-span-2">
            <span class="mb-1 block font-medium">Razao social</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="supplierName" [(ngModel)]="supplierName" required />
          </label>
          <label class="text-sm">
            <span class="mb-1 block font-medium">CNPJ</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="supplierCnpj" [ngModel]="supplierCnpj()" (ngModelChange)="supplierCnpj.set(formatCnpj($event))" placeholder="00.000.000/0000-00" />
          </label>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Telefone</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="supplierPhone" [ngModel]="supplierPhone()" (ngModelChange)="supplierPhone.set(formatPhone($event))" placeholder="(99) 99999-9999" />
          </label>
          <div class="sm:col-span-4">
            <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
              type="submit" [disabled]="!supplierName().trim()">Cadastrar fornecedor</button>
          </div>
        </form>
        @if (supplierError()) {
          <p class="text-sm text-[hsl(var(--destructive))]">{{ supplierError() }}</p>
        }
        <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
          <table class="w-full text-left text-sm">
            <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
              <tr>
                <th class="px-4 py-2 font-medium">ID</th>
                <th class="px-4 py-2 font-medium">Razao social</th>
                <th class="px-4 py-2 font-medium">CNPJ</th>
                <th class="px-4 py-2 font-medium">Telefone</th>
                <th class="px-4 py-2 font-medium">Status</th>
              </tr>
            </thead>
            <tbody>
              @for (supplier of suppliers(); track supplier.id) {
                <tr class="border-t border-[hsl(var(--border))]">
                  <td class="px-4 py-2">{{ supplier.id }}</td>
                  <td class="px-4 py-2 font-medium">{{ supplier.social_reason }}</td>
                  <td class="px-4 py-2">{{ supplier.cnpj ? formatCnpj(supplier.cnpj) : '--' }}</td>
                  <td class="px-4 py-2">{{ supplier.phone ? formatPhone(supplier.phone) : '--' }}</td>
                  <td class="px-4 py-2">{{ supplier.active ? 'Ativo' : 'Inativo' }}</td>
                </tr>
              } @empty {
                <tr><td class="px-4 py-4 text-center text-[hsl(var(--muted-foreground))]" colspan="5">Nenhum fornecedor.</td></tr>
              }
            </tbody>
          </table>
        </div>
      </section>

      <section class="space-y-3">
        <h2 class="text-lg font-medium">Entregadores</h2>
        <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 sm:grid-cols-3 shadow-sm"
          (ngSubmit)="createDeliveryPerson()">
          <label class="text-sm">
            <span class="mb-1 block font-medium">Nome</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="deliveryName" [(ngModel)]="deliveryName" required />
          </label>
          <label class="text-sm">
            <span class="mb-1 block font-medium">Telefone</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm"
              name="deliveryPhone" [ngModel]="deliveryPhone()" (ngModelChange)="deliveryPhone.set(formatPhone($event))" placeholder="(99) 99999-9999" />
          </label>
          <div class="flex items-end">
            <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
              type="submit" [disabled]="!deliveryName().trim()">Cadastrar entregador</button>
          </div>
        </form>
        <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
          <table class="w-full text-left text-sm">
            <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
              <tr>
                <th class="px-4 py-2 font-medium">ID</th>
                <th class="px-4 py-2 font-medium">Nome</th>
                <th class="px-4 py-2 font-medium">Telefone</th>
                <th class="px-4 py-2 font-medium">Status</th>
              </tr>
            </thead>
            <tbody>
              @for (person of deliveryPersons(); track person.id) {
                <tr class="border-t border-[hsl(var(--border))]">
                  <td class="px-4 py-2">{{ person.id }}</td>
                  <td class="px-4 py-2 font-medium">{{ person.name }}</td>
                  <td class="px-4 py-2">{{ person.phone ? formatPhone(person.phone) : '--' }}</td>
                  <td class="px-4 py-2">{{ person.active ? 'Ativo' : 'Inativo' }}</td>
                </tr>
              } @empty {
                <tr><td class="px-4 py-4 text-center text-[hsl(var(--muted-foreground))]" colspan="4">Nenhum entregador.</td></tr>
              }
            </tbody>
          </table>
        </div>
      </section>
    </div>
  `,
})
export class CatalogPage implements OnInit {
  private readonly catalog = inject(CatalogApi);
  private readonly operations = inject(OperationsApi);

  readonly products = signal<Product[]>([]);
  readonly suppliers = signal<Supplier[]>([]);
  readonly deliveryPersons = signal<DeliveryPerson[]>([]);
  readonly formatMoney = formatMoney;
  readonly formatPhone = formatPhone;
  readonly formatCnpj = formatCnpj;
  readonly units = ['UN', 'CX', 'PCT', 'L', 'ML', 'KG', 'G', 'GALÃO'];

  readonly productName = signal('');
  readonly productPrice = signal('');
  readonly productCost = signal('');
  readonly productUnit = signal('UN');

  readonly supplierName = signal('');
  readonly supplierCnpj = signal('');
  readonly supplierPhone = signal('');
  readonly supplierError = signal('');

  readonly deliveryName = signal('');
  readonly deliveryPhone = signal('');

  ngOnInit(): void {
    void this.loadAll();
  }

  private async loadAll(): Promise<void> {
    const [products, suppliers, deliveryPersons] = await Promise.all([
      this.catalog.products(),
      this.operations.suppliers(),
      this.catalog.deliveryPersons(),
    ]);
    this.products.set(products);
    this.suppliers.set(suppliers);
    this.deliveryPersons.set(deliveryPersons);
  }

  async createProduct(): Promise<void> {
    if (!this.productName().trim()) return;
    const created = await this.catalog.createProduct({
      name: this.productName().trim(),
      price: this.productPrice().trim() || null,
      cost: this.productCost().trim() || null,
      unit: this.productUnit().trim() || 'UN',
    });
    if (!created) return;
    this.productName.set('');
    this.productPrice.set('');
    this.productCost.set('');
    this.products.set(await this.catalog.products());
  }

  async createSupplier(): Promise<void> {
    if (!this.supplierName().trim()) return;
    const cnpj = digitsOnly(this.supplierCnpj());
    if (cnpj && !isValidCnpj(cnpj)) {
      this.supplierError.set('CNPJ do fornecedor inválido. Confira os números.');
      return;
    }
    this.supplierError.set('');
    const created = await this.operations.createSupplier({
      social_reason: this.supplierName().trim(),
      cnpj: cnpj || null,
      phone: digitsOnly(this.supplierPhone()) || null,
    });
    if (!created) return;
    this.supplierName.set('');
    this.supplierCnpj.set('');
    this.supplierPhone.set('');
    this.suppliers.set(await this.operations.suppliers());
  }

  async createDeliveryPerson(): Promise<void> {
    if (!this.deliveryName().trim()) return;
    const created = await this.catalog.createDeliveryPerson({
      name: this.deliveryName().trim(),
      phone: digitsOnly(this.deliveryPhone()) || null,
    });
    if (!created) return;
    this.deliveryName.set('');
    this.deliveryPhone.set('');
    this.deliveryPersons.set(await this.catalog.deliveryPersons());
  }
}
