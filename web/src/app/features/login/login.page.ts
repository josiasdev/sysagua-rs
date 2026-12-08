import { Component, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { Router } from '@angular/router';
import { HttpClient } from '@angular/common/http';
import { AuthService } from '../../core/auth/auth.service';
import { API_BASE_URL } from '../../core/config';

@Component({
  selector: 'app-login-page',
  imports: [ReactiveFormsModule],
  template: `
    <div class="min-h-screen flex items-center justify-center bg-[hsl(var(--muted))] px-4">
      <div class="w-full max-w-sm rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-6 shadow-sm">
        <h1 class="text-xl font-semibold">SysAgua</h1>
        <p class="mt-1 text-sm text-[hsl(var(--muted-foreground))]">Acesse sua conta</p>

        <form class="mt-6 space-y-4" [formGroup]="form" (ngSubmit)="submit()">
          <label class="block text-sm">
            <span class="mb-1 block font-medium">Email</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm outline-none focus:ring-2 focus:ring-[hsl(var(--primary))]"
              type="email" formControlName="email" placeholder="voce@empresa.com" />
          </label>

          <label class="block text-sm">
            <span class="mb-1 block font-medium">Senha</span>
            <input class="w-full rounded-md border border-[hsl(var(--border))] px-3 py-2 text-sm outline-none focus:ring-2 focus:ring-[hsl(var(--primary))]"
              type="password" formControlName="password" placeholder="********" />
          </label>

          @if (error()) {
            <p class="text-sm text-[hsl(var(--destructive))]">{{ error() }}</p>
          }

          <button class="w-full rounded-md bg-[hsl(var(--primary))] px-3 py-2 text-sm font-medium text-[hsl(var(--primary-foreground))] disabled:opacity-60"
            type="submit" [disabled]="loading() || form.invalid">
            {{ loading() ? 'Entrando...' : 'Entrar' }}
          </button>
        </form>
      </div>
    </div>
  `,
})
export class LoginPage {
  private readonly fb = inject(FormBuilder);
  private readonly http = inject(HttpClient);
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);

  readonly loading = signal(false);
  readonly error = signal<string | null>(null);

  readonly form = this.fb.nonNullable.group({
    email: ['', [Validators.required, Validators.email]],
    password: ['', [Validators.required, Validators.minLength(6)]],
  });

  submit(): void {
    if (this.form.invalid || this.loading()) return;
    this.loading.set(true);
    this.error.set(null);
    this.http
      .post<{ token: string }>(`${API_BASE_URL}/api/auth/login`, this.form.getRawValue())
      .subscribe({
        next: (res) => {
          this.auth.setToken(res.token);
          void this.router.navigateByUrl('/');
        },
        error: () => {
          this.error.set('Falha no login. Verifique suas credenciais.');
          this.loading.set(false);
        },
      });
  }
}
