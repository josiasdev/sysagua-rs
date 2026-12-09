import { Component, inject, OnInit, signal } from '@angular/core';
import { OperationsApi } from '../../core/api/operations.api';
import { User } from '../../core/api/api.types';

@Component({
  selector: 'app-users-page',
  template: `
    <div class="space-y-4">
      <div>
        <h1 class="text-2xl font-semibold">Usuarios</h1>
        <p class="text-sm text-[hsl(var(--muted-foreground))]">Equipe com acesso ao sistema.</p>
      </div>

      @if (operations.error()) {
        <p class="text-sm text-[hsl(var(--destructive))]">{{ operations.error() }}</p>
      }

      <div class="overflow-hidden rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] shadow-sm">
        <table class="w-full text-left text-sm">
          <thead class="bg-[hsl(var(--muted))] text-[hsl(var(--muted-foreground))]">
            <tr>
              <th class="px-4 py-2 font-medium">Nome</th>
              <th class="px-4 py-2 font-medium">Email</th>
              <th class="px-4 py-2 font-medium">Telefone</th>
              <th class="px-4 py-2 font-medium">Perfil</th>
              <th class="px-4 py-2 font-medium">Status</th>
            </tr>
          </thead>
          <tbody>
            @for (user of users(); track user.id) {
              <tr class="border-t border-[hsl(var(--border))]">
                <td class="px-4 py-2 font-medium">{{ user.name }} {{ user.surname || '' }}</td>
                <td class="px-4 py-2">{{ user.email }}</td>
                <td class="px-4 py-2">{{ user.phone || '--' }}</td>
                <td class="px-4 py-2">{{ user.access }}</td>
                <td class="px-4 py-2">{{ user.status }}</td>
              </tr>
            } @empty {
              <tr><td class="px-4 py-6 text-center text-[hsl(var(--muted-foreground))]" colspan="5">Nenhum usuario.</td></tr>
            }
          </tbody>
        </table>
      </div>
    </div>
  `,
})
export class UsersPage implements OnInit {
  readonly operations = inject(OperationsApi);
  readonly users = signal<User[]>([]);

  ngOnInit(): void {
    void this.load();
  }

  private async load(): Promise<void> {
    this.users.set(await this.operations.users());
  }
}
