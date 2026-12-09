import { inject, Injectable, signal } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { API_BASE_URL } from '../config';

export interface DashboardSummary {
  active_customers: number;
  active_products: number;
  pending_orders: number;
  finished_orders: number;
  low_stock: number;
  cash_balance: string;
  month_revenue: string;
  receivables: string;
  month_purchases: string;
}

@Injectable({ providedIn: 'root' })
export class DashboardApi {
  private readonly http = inject(HttpClient);
  readonly loading = signal(false);
  readonly error = signal<string | null>(null);

  async summary(): Promise<DashboardSummary | null> {
    this.loading.set(true);
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.get<DashboardSummary>(`${API_BASE_URL}/api/dashboard/summary`),
      );
    } catch {
      this.error.set('Nao foi possivel carregar o resumo.');
      return null;
    } finally {
      this.loading.set(false);
    }
  }
}
