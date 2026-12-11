import { Component, OnInit, inject, signal } from '@angular/core';
import { FormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { ActivatedRoute, Router } from '@angular/router';
import { HttpClient } from '@angular/common/http';
import { AuthService } from '../../core/auth/auth.service';
import { API_BASE_URL } from '../../core/config';

@Component({
  selector: 'app-login-page',
  imports: [ReactiveFormsModule],
  template: `
    <div class="min-h-screen bg-[hsl(var(--background))] px-4 py-8">
      <div class="mx-auto grid min-h-[calc(100vh-4rem)] w-full max-w-5xl overflow-hidden rounded-2xl border border-[hsl(var(--border))] bg-white shadow-sm lg:grid-cols-2">
        <div class="relative flex flex-col justify-between overflow-hidden bg-[hsl(var(--primary))] px-8 py-10 text-white">
          <div class="absolute -right-16 -top-16 h-56 w-56 rounded-full bg-white/10"></div>
          <div class="absolute -bottom-10 left-10 h-40 w-40 rounded-full bg-white/10"></div>
          <div class="relative">
            <div class="flex items-center gap-3">
              <div class="flex h-11 w-11 items-center justify-center rounded-xl bg-white/15 ring-1 ring-white/20">
                <svg viewBox="0 0 24 24" class="h-6 w-6" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
                  <path d="M12 3.5 7 9.2c-3 3.4-3 8.1 0 11.1a7.1 7.1 0 0 0 10 0c3-3 3-7.7 0-11.1L12 3.5Z"/>
                  <path d="M9 14.2c.4 1.6 1.7 2.6 3.4 2.6"/>
                </svg>
              </div>
              <div>
                <p class="text-lg font-semibold tracking-tight">SysAgua</p>
                <p class="text-sm text-white/75">Distribuidora de água e bebidas</p>
              </div>
            </div>

            <p class="mt-16 text-3xl font-semibold leading-tight">Controle sua operação com clareza.</p>
            <p class="mt-4 max-w-sm text-sm leading-6 text-white/80">
              Estoque, pedidos, caixa e entregas em um painel simples para o dia a dia da sua distribuidora.
            </p>
          </div>

          <div class="relative mt-10 grid gap-3 text-sm text-white/85">
            <div class="flex items-center gap-3">
              <span class="inline-flex h-7 w-7 items-center justify-center rounded-full bg-white/15">
                <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8"><path d="m5 12 4 4 10-9"/></svg>
              </span>
              <span>Visão do negócio em tempo real</span>
            </div>
            <div class="flex items-center gap-3">
              <span class="inline-flex h-7 w-7 items-center justify-center rounded-full bg-white/15">
                <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8"><path d="m5 12 4 4 10-9"/></svg>
              </span>
              <span>Pagamentos e entregas organizados</span>
            </div>
          </div>
        </div>

        <div class="flex items-center px-6 py-10 sm:px-10">
          <div class="w-full max-w-sm">
            <p class="text-xs font-medium uppercase tracking-[0.18em] text-[hsl(var(--primary))]">Acesso ao sistema</p>
            <h1 class="mt-2 text-2xl font-semibold tracking-tight text-[hsl(var(--foreground))]">
              {{ mode() === 'login' ? 'Entrar na sua conta' : 'Criar conta da sua empresa' }}
            </h1>
            <p class="mt-2 text-sm text-[hsl(var(--muted-foreground))]">
              {{ mode() === 'login' ? 'Use seu e-mail e senha para acessar o painel.' : 'Comece grátis: cadastre sua distribuidora em poucos passos.' }}
            </p>

            <form class="mt-8 space-y-5" [formGroup]="form" (ngSubmit)="submit()">
              @if (mode() === 'signup') {
                <label class="block text-sm">
                  <span class="mb-1.5 block font-medium text-[hsl(var(--foreground))]">Nome da empresa</span>
                  <input class="w-full rounded-lg border border-[hsl(var(--border))] bg-white px-3.5 py-2.5 text-sm outline-none transition focus:border-[hsl(var(--primary))] focus:ring-4 focus:ring-[hsl(var(--primary-soft))]"
                    type="text" formControlName="company_name" placeholder="Minha Distribuidora" />
                </label>

                <label class="block text-sm">
                  <span class="mb-1.5 block font-medium text-[hsl(var(--foreground))]">Seu nome</span>
                  <input class="w-full rounded-lg border border-[hsl(var(--border))] bg-white px-3.5 py-2.5 text-sm outline-none transition focus:border-[hsl(var(--primary))] focus:ring-4 focus:ring-[hsl(var(--primary-soft))]"
                    type="text" formControlName="name" placeholder="Seu nome" />
                </label>
              }

              <label class="block text-sm">
                <span class="mb-1.5 block font-medium text-[hsl(var(--foreground))]">Email</span>
                <input class="w-full rounded-lg border border-[hsl(var(--border))] bg-white px-3.5 py-2.5 text-sm outline-none transition focus:border-[hsl(var(--primary))] focus:ring-4 focus:ring-[hsl(var(--primary-soft))]"
                  type="email" formControlName="email" placeholder="voce@empresa.com" />
              </label>

              <label class="block text-sm">
                <span class="mb-1.5 block font-medium text-[hsl(var(--foreground))]">Senha</span>
                <input class="w-full rounded-lg border border-[hsl(var(--border))] bg-white px-3.5 py-2.5 text-sm outline-none transition focus:border-[hsl(var(--primary))] focus:ring-4 focus:ring-[hsl(var(--primary-soft))]"
                  type="password" formControlName="password" [placeholder]="mode() === 'signup' ? 'Mínimo 8 caracteres' : 'Digite sua senha'" />
              </label>

              @if (error()) {
                <p class="rounded-lg border border-red-200 bg-red-50 px-3 py-2 text-sm text-[hsl(var(--destructive))]">{{ error() }}</p>
              }

              <button class="w-full rounded-lg bg-[hsl(var(--primary))] px-4 py-2.5 text-sm font-medium text-white shadow-sm transition hover:opacity-95 disabled:cursor-not-allowed disabled:opacity-60"
                type="submit" [disabled]="loading() || (mode() === 'login' && form.invalid)">
                {{ loading() ? (mode() === 'login' ? 'Entrando...' : 'Criando conta...') : (mode() === 'login' ? 'Entrar' : 'Criar minha empresa') }}
              </button>
            </form>

            <p class="mt-6 text-sm text-[hsl(var(--muted-foreground))]">
              {{ mode() === 'login' ? 'Ainda não usa o SysAgua?' : 'Já tem uma conta?' }}
              <button type="button" class="font-medium text-[hsl(var(--primary))] underline-offset-2 hover:underline" (click)="toggleMode()">
                {{ mode() === 'login' ? 'Criar conta da minha empresa' : 'Entrar' }}
              </button>
            </p>
          </div>
        </div>
      </div>
    </div>
  `,
})
export class LoginPage implements OnInit {
  private readonly fb = inject(FormBuilder);
  private readonly http = inject(HttpClient);
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly route = inject(ActivatedRoute);

  readonly loading = signal(false);
  readonly error = signal<string | null>(null);
  readonly mode = signal<'login' | 'signup'>('login');

  ngOnInit(): void {
    if (this.route.snapshot.queryParamMap.get('mode') === 'signup') {
      this.mode.set('signup');
    }
  }

  readonly form = this.fb.nonNullable.group({
    company_name: [''],
    name: [''],
    email: ['', [Validators.required, Validators.email]],
    password: ['', [Validators.required, Validators.minLength(6)]],
  });

  toggleMode(): void {
    this.mode.set(this.mode() === 'login' ? 'signup' : 'login');
    this.error.set(null);
  }

  submit(): void {
    if (this.loading()) return;
    this.error.set(null);

    if (this.mode() === 'signup') {
      const v = this.form.getRawValue();
      if (!v.company_name.trim() || !v.name.trim() || !v.email.trim() || v.password.length < 8) {
        this.error.set('Preencha empresa, nome, email e senha (mínimo 8 caracteres).');
        return;
      }
      this.loading.set(true);
      this.http
        .post<{ token: string }>(`${API_BASE_URL}/api/auth/signup`, {
          company_name: v.company_name.trim(),
          name: v.name.trim(),
          email: v.email.trim(),
          password: v.password,
        })
        .subscribe({
          next: (res) => {
            this.auth.setToken(res.token);
            void this.router.navigateByUrl('/');
          },
          error: () => {
            this.error.set('Não foi possível criar a conta. Verifique os dados.');
            this.loading.set(false);
          },
        });
      return;
    }

    if (this.form.controls.email.invalid || this.form.controls.password.invalid) return;
    this.loading.set(true);
    this.http
      .post<{ token: string }>(`${API_BASE_URL}/api/auth/login`, {
        email: this.form.controls.email.value,
        password: this.form.controls.password.value,
      })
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
