import { Component, inject } from '@angular/core';
import { Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { AuthService } from '../../core/auth/auth.service';

@Component({
  selector: 'app-shell-layout',
  imports: [RouterOutlet, RouterLink, RouterLinkActive],
  template: `
    <div class="min-h-screen bg-[hsl(var(--muted))] md:flex">
      <aside class="w-full border-b border-[hsl(var(--border))] bg-[hsl(var(--card))] md:w-60 md:min-h-screen md:border-b-0 md:border-r">
        <div class="px-4 py-4 border-b border-[hsl(var(--border))]">
          <p class="text-lg font-semibold">SysAgua</p>
          <p class="text-xs text-[hsl(var(--muted-foreground))]">Painel</p>
        </div>
        <nav class="p-2 space-y-1 text-sm">
          <a routerLink="/" routerLinkActive="bg-[hsl(var(--muted))] font-medium" [routerLinkActiveOptions]="{ exact: true }"
            class="block rounded-md px-3 py-2 hover:bg-[hsl(var(--muted))]">Dashboard</a>
          <a routerLink="/customers" routerLinkActive="bg-[hsl(var(--muted))] font-medium"
            class="block rounded-md px-3 py-2 hover:bg-[hsl(var(--muted))]">Clientes</a>
          <a routerLink="/catalog" routerLinkActive="bg-[hsl(var(--muted))] font-medium"
            class="block rounded-md px-3 py-2 hover:bg-[hsl(var(--muted))]">Cadastros</a>
          <a routerLink="/stock" routerLinkActive="bg-[hsl(var(--muted))] font-medium"
            class="block rounded-md px-3 py-2 hover:bg-[hsl(var(--muted))]">Estoque</a>
          <a routerLink="/purchases" routerLinkActive="bg-[hsl(var(--muted))] font-medium"
            class="block rounded-md px-3 py-2 hover:bg-[hsl(var(--muted))]">Compras</a>
          <a routerLink="/orders" routerLinkActive="bg-[hsl(var(--muted))] font-medium"
            class="block rounded-md px-3 py-2 hover:bg-[hsl(var(--muted))]">Pedidos</a>
          <a routerLink="/cashier" routerLinkActive="bg-[hsl(var(--muted))] font-medium"
            class="block rounded-md px-3 py-2 hover:bg-[hsl(var(--muted))]">Caixa</a>
          <a routerLink="/payments" routerLinkActive="bg-[hsl(var(--muted))] font-medium"
            class="block rounded-md px-3 py-2 hover:bg-[hsl(var(--muted))]">Pagamentos</a>
          <a routerLink="/users" routerLinkActive="bg-[hsl(var(--muted))] font-medium"
            class="block rounded-md px-3 py-2 hover:bg-[hsl(var(--muted))]">Usuarios</a>
        </nav>
        <div class="p-2 mt-4 border-t border-[hsl(var(--border))]">
          <button (click)="logout()" class="w-full rounded-md px-3 py-2 text-left text-sm hover:bg-[hsl(var(--muted))]">Sair</button>
        </div>
      </aside>

      <main class="flex-1 p-6">
        <router-outlet />
      </main>
    </div>
  `,
})
export class ShellLayout {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);

  logout(): void {
    this.auth.logout();
    void this.router.navigateByUrl('/login');
  }
}
