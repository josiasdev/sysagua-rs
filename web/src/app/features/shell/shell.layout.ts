import { Component, inject } from '@angular/core';
import { Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { AuthService } from '../../core/auth/auth.service';

interface NavItem {
  label: string;
  path: string;
  exact?: boolean;
  icon: 'dashboard' | 'customers' | 'catalog' | 'stock' | 'purchases' | 'orders' | 'cashier' | 'payments' | 'users' | 'billing';
}

@Component({
  selector: 'app-shell-layout',
  imports: [RouterOutlet, RouterLink, RouterLinkActive],
  template: `
    <div class="min-h-screen bg-[hsl(var(--background))] md:flex">
      <aside class="border-b border-[hsl(var(--border))] bg-white md:sticky md:top-0 md:flex md:h-screen md:w-72 md:flex-col md:border-b-0 md:border-r">
        <div class="flex items-center gap-3 px-5 py-5">
          <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-[hsl(var(--primary))] text-white shadow-sm">
            <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
              <path d="M12 3.5 7 9.2c-3 3.4-3 8.1 0 11.1a7.1 7.1 0 0 0 10 0c3-3 3-7.7 0-11.1L12 3.5Z"/>
              <path d="M9 14.2c.4 1.6 1.7 2.6 3.4 2.6"/>
            </svg>
          </div>
          <div>
            <p class="text-base font-semibold tracking-tight text-[hsl(var(--foreground))]">SysAgua</p>
            <p class="text-xs text-[hsl(var(--muted-foreground))]">Gestão de distribuidora</p>
          </div>
        </div>

        <nav class="flex gap-1 overflow-x-auto px-3 pb-3 md:flex-1 md:flex-col md:overflow-visible md:px-3 md:pb-0">
          @for (item of navItems; track item.path) {
            <a
              [routerLink]="item.path"
              routerLinkActive="!bg-[hsl(var(--primary-soft))] !text-[hsl(var(--primary))] font-medium"
              [routerLinkActiveOptions]="{ exact: item.exact ?? false }"
              class="flex min-w-max items-center gap-3 rounded-lg px-3 py-2.5 text-sm text-[hsl(var(--muted-foreground))] transition hover:bg-[hsl(var(--muted))] hover:text-[hsl(var(--foreground))]"
            >
              <span class="inline-flex h-5 w-5 items-center justify-center" aria-hidden="true">
                @switch (item.icon) {
                  @case ('dashboard') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M3 10.5 12 3l9 7.5"/><path d="M5.5 9.8V21h13V9.8"/></svg> }
                  @case ('customers') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M16 21v-1a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v1"/><circle cx="9" cy="7" r="3.2"/><path d="M22 21v-1a4 4 0 0 0-3-3.9"/><path d="M16 3.1a3.2 3.2 0 0 1 0 6.2"/></svg> }
                  @case ('catalog') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M12 3 4 7l8 4 8-4-8-4Z"/><path d="m4 12 8 4 8-4"/><path d="m4 17 8 4 8-4"/></svg> }
                  @case ('stock') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M3 7.5 12 3l9 4.5-9 4.5-9-4.5Z"/><path d="M3 7.5V16l9 5 9-5V7.5"/><path d="M12 12v9"/></svg> }
                  @case ('purchases') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M6 7V5a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v2"/><path d="M3 7h18v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z"/><path d="M16 11a4 4 0 0 1-8 0"/></svg> }
                  @case ('orders') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M9 6h11"/><path d="M9 12h11"/><path d="M9 18h11"/><path d="M4 6h.01"/><path d="M4 12h.01"/><path d="M4 18h.01"/></svg> }
                  @case ('cashier') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M3 7h18v10H3z"/><path d="M7 12h.01"/><path d="M17 12h.01"/><path d="M14 12a2 2 0 1 1-4 0 2 2 0 0 1 4 0Z"/></svg> }
                  @case ('payments') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 10h18"/></svg> }
                  @case ('users') { <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M16 21v-1a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v1"/><circle cx="9" cy="7" r="3.2"/><path d="M19 8v6"/><path d="M22 11h-6"/></svg> }
                }
              </span>
              <span>{{ item.label }}</span>
            </a>
          }
        </nav>

        <div class="border-t border-[hsl(var(--border))] p-3">
          <button
            (click)="logout()"
            class="flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-sm text-[hsl(var(--muted-foreground))] transition hover:bg-[hsl(var(--muted))] hover:text-[hsl(var(--foreground))]"
          >
            <span class="inline-flex h-5 w-5 items-center justify-center" aria-hidden="true">
              <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8">
                <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/>
                <path d="M16 17l5-5-5-5"/>
                <path d="M21 12H9"/>
              </svg>
            </span>
            <span>Sair</span>
          </button>
        </div>
      </aside>

      <div class="flex min-w-0 flex-1 flex-col">
        <header class="sticky top-0 z-10 border-b border-[hsl(var(--border))]/70 bg-[hsl(var(--background))]/90 px-6 py-4 backdrop-blur md:px-8">
          <p class="text-xs font-medium uppercase tracking-[0.18em] text-[hsl(var(--primary))]">Painel de controle</p>
          <p class="mt-1 text-sm text-[hsl(var(--muted-foreground))]">Acompanhe as operações da sua distribuidora em um só lugar.</p>
        </header>

        <main class="flex-1 p-6 md:p-8">
          <div class="mx-auto w-full max-w-7xl">
            <router-outlet />
          </div>
        </main>
      </div>
    </div>
  `,
})
export class ShellLayout {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);

  readonly navItems: NavItem[] = [
    { label: 'Dashboard', path: '/', exact: true, icon: 'dashboard' },
    { label: 'Clientes', path: '/customers', icon: 'customers' },
    { label: 'Cadastros', path: '/catalog', icon: 'catalog' },
    { label: 'Estoque', path: '/stock', icon: 'stock' },
    { label: 'Compras', path: '/purchases', icon: 'purchases' },
    { label: 'Pedidos', path: '/orders', icon: 'orders' },
    { label: 'Caixa', path: '/cashier', icon: 'cashier' },
    { label: 'Pagamentos', path: '/payments', icon: 'payments' },
    { label: 'Usuários', path: '/users', icon: 'users' },
    { label: 'Assinatura', path: '/billing', icon: 'billing' },
  ];

  logout(): void {
    this.auth.logout();
    void this.router.navigateByUrl('/login');
  }
}
