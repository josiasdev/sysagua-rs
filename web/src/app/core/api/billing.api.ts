import { inject, Injectable, signal } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { API_BASE_URL } from '../config';

export interface Plan { id: number; code: string; name: string; price_cents: number; interval_months: number; active: boolean; }
export interface Subscription { id: string; status: string; plan_id: number; trial_ends_at: string | null; current_period_end: string | null; }
export interface CheckoutResponse { payment_id: string; checkout_url: string; status: string; }

@Injectable({ providedIn: 'root' })
export class BillingApi {
  private readonly http = inject(HttpClient);
  readonly error = signal<string | null>(null);

  async plans(): Promise<Plan[]> {
    try { return await firstValueFrom(this.http.get<Plan[]>(`${API_BASE_URL}/api/billing/plans`)); }
    catch { this.error.set('Nao foi possivel carregar planos.'); return []; }
  }
  async subscription(): Promise<Subscription | null> {
    try { return await firstValueFrom(this.http.get<Subscription | null>(`${API_BASE_URL}/api/billing/subscription`)); }
    catch { return null; }
  }
  async checkout(plan_code: string, method: string): Promise<CheckoutResponse | null> {
    this.error.set(null);
    try { return await firstValueFrom(this.http.post<CheckoutResponse>(`${API_BASE_URL}/api/billing/checkout`, { plan_code, method })); }
    catch { this.error.set('Nao foi possivel iniciar o pagamento.'); return null; }
  }
}
