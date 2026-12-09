import { inject, Injectable, signal } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { API_BASE_URL } from '../config';
import { Order } from './api.types';

export interface OrderItemInput {
  product_id: number;
  quantity: number;
  unit_price: string;
}

export interface CreateOrderInput {
  customer_id: number | null;
  delivery_person_id: number | null;
  description?: string | null;
  payment_method: string;
  payment_status: string;
  paid_amount: string;
  items: OrderItemInput[];
}

@Injectable({ providedIn: 'root' })
export class OrdersApi {
  private readonly http = inject(HttpClient);
  readonly loading = signal(false);
  readonly error = signal<string | null>(null);

  async list(): Promise<Order[]> {
    this.loading.set(true);
    this.error.set(null);
    try {
      return await firstValueFrom(this.http.get<Order[]>(`${API_BASE_URL}/api/orders`));
    } catch {
      this.error.set('Nao foi possivel carregar pedidos.');
      return [];
    } finally {
      this.loading.set(false);
    }
  }

  async create(input: CreateOrderInput): Promise<Order | null> {
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.post<Order>(`${API_BASE_URL}/api/orders`, input),
      );
    } catch {
      this.error.set('Nao foi possivel criar o pedido.');
      return null;
    }
  }
}
