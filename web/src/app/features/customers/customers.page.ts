import { Component, inject, OnInit, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { CustomersApi } from '../../core/api/customers.api';
import { Customer } from '../../core/api/api.types';
import { digitsOnly, formatCnpj, formatPhone, isValidCnpj } from '../../core/util/mask';

@Component({
  selector: 'app-customers-page',
  imports: [FormsModule],
  template: `
    <div class="space-y-4">
      <div>
        <h1 class="text-2xl font-semibold">Clientes</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Cadastro e listagem de clientes.</p>
      </div>

      <form class="grid gap-3 rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-4 sm:grid-cols-4 shadow-sm"
        (ngSubmit)="create()">
        <label class="text-sm sm:col-span-2">
          <span class="mb-1 block font-medium">Nome</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm outline-none focus:ring-2 focus:ring-[hsl(var(--primary))]"
            name="name" [(ngModel)]="name" required placeholder="Cliente" />
        </label>
        <label class="text-sm">
          <span class="mb-1 block font-medium">Telefone</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm outline-none focus:ring-2 focus:ring-[hsl(var(--primary))]"
            name="phone" [ngModel]="phone()" (ngModelChange)="phone.set(formatPhone($event))" placeholder="(99) 99999-9999" />
        </label>
        <label class="text-sm">
          <span class="mb-1 block font-medium">CNPJ</span>
          <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm outline-none focus:ring-2 focus:ring-[hsl(var(--primary))]"
            name="cnpj" [ngModel]="cnpj()" (ngModelChange)="cnpj.set(formatCnpj($event))" placeholder="00.000.000/0000-00 (opcional)" />
        </label>
        <div class="sm:col-span-4">
          <button class="rounded-md bg-[hsl(var(--primary))] px-4 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
            type="submit" [disabled]="saving() || !name().trim()">
            {{ saving() ? 'Salvando...' : 'Cadastrar cliente' }}
          </button>
        </div>
      </form>

      @if (formError()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ formError() }}</p>
      }
      @if (api.error()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ api.error() }}</p>
      }

      <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
        <table class="w-full text-left text-sm">
          <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
            <tr>
              <th class="px-4 py-2 font-medium">ID</th>
              <th class="px-4 py-2 font-medium">Nome</th>
              <th class="px-4 py-2 font-medium">Telefone</th>
              <th class="px-4 py-2 font-medium">CNPJ</th>
              <th class="px-4 py-2 font-medium">Status</th>
            </tr>
          </thead>
          <tbody>
            @for (customer of customers(); track customer.id) {
              <tr class="border-t border-[hsl(var(--border))]">
                <td class="px-4 py-2">{{ customer.id }}</td>
                <td class="px-4 py-2 font-medium">{{ customer.name }}</td>
                <td class="px-4 py-2">{{ customer.phone ? formatPhone(customer.phone) : '--' }}</td>
                <td class="px-4 py-2">{{ customer.cnpj ? formatCnpj(customer.cnpj) : '--' }}</td>
                <td class="px-4 py-2">{{ customer.active ? 'Ativo' : 'Inativo' }}</td>
              </tr>
            } @empty {
              <tr>
                <td class="px-4 py-6 text-center text-[hsl(var(--muted-foreground))]" colspan="5">
                  {{ api.loading() ? 'Carregando...' : 'Nenhum cliente cadastrado.' }}
                </td>
              </tr>
            }
          </tbody>
        </table>
      </div>
    </div>
  `,
})
export class CustomersPage implements OnInit {
  readonly api = inject(CustomersApi);
  readonly customers = signal<Customer[]>([]);
  readonly saving = signal(false);

  readonly name = signal('');
  readonly phone = signal('');
  readonly cnpj = signal('');
  readonly formError = signal('');
  readonly formatPhone = formatPhone;
  readonly formatCnpj = formatCnpj;

  ngOnInit(): void {
    void this.load();
  }

  private async load(): Promise<void> {
    this.customers.set(await this.api.list());
  }

  async create(): Promise<void> {
    if (!this.name().trim() || this.saving()) return;
    const cnpj = digitsOnly(this.cnpj());
    if (cnpj && !isValidCnpj(cnpj)) {
      this.formError.set('CNPJ inválido. Confira os números.');
      return;
    }
    this.formError.set('');
    this.saving.set(true);
    const created = await this.api.create({
      name: this.name().trim(),
      phone: digitsOnly(this.phone()) || null,
      cnpj: cnpj || null,
    });
    this.saving.set(false);
    if (!created) return;
    this.name.set('');
    this.phone.set('');
    this.cnpj.set('');
    await this.load();
  }
}
