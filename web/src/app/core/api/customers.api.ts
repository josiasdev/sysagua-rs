import { inject, Injectable, signal } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { API_BASE_URL } from '../config';
import { Customer } from './api.types';

export interface CreateCustomerInput {
  name: string;
  phone?: string | null;
  cnpj?: string | null;
}

@Injectable({ providedIn: 'root' })
export class CustomersApi {
  private readonly http = inject(HttpClient);
  readonly loading = signal(false);
  readonly error = signal<string | null>(null);

  async list(): Promise<Customer[]> {
    this.loading.set(true);
    this.error.set(null);
    try {
      return await firstValueFrom(this.http.get<Customer[]>(`${API_BASE_URL}/api/customers`));
    } catch {
      this.error.set('Nao foi possivel carregar clientes.');
      return [];
    } finally {
      this.loading.set(false);
    }
  }

  async create(input: CreateCustomerInput): Promise<Customer | null> {
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.post<Customer>(`${API_BASE_URL}/api/customers`, input),
      );
    } catch {
      this.error.set('Nao foi possivel criar o cliente.');
      return null;
    }
  }
}
