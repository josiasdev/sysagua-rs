import { inject, Injectable, signal } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { API_BASE_URL } from '../config';
import {
  CashierView,
  Purchase,
  Stock,
  StockHistory,
  Supplier,
  Transaction,
  User,
} from './api.types';

export interface CreateSupplierInput {
  social_reason: string;
  trade_name?: string | null;
  cnpj?: string | null;
  phone?: string | null;
}

export interface CreateStockInput {
  product_id: number;
  initial_quantity: number;
}

export interface StockMovementInput {
  stock_id: number;
  type: 'ENTRY' | 'WITHDRAWAL';
  quantity: number;
  description?: string | null;
}

export interface PurchaseItemInput {
  product_id: number;
  quantity: number;
  unit_price: string;
}

export interface CreatePurchaseInput {
  supplier_id: number | null;
  description?: string | null;
  nfe?: string | null;
  payment_method?: string | null;
  payment_status?: string | null;
  paid_amount?: string | null;
  items: PurchaseItemInput[];
}

export interface CreateTransactionInput {
  amount: string;
  type: 'INCOME' | 'EXPENSE';
  payment_method?: string | null;
  description: string;
  order_id?: number | null;
  purchase_id?: number | null;
}

@Injectable({ providedIn: 'root' })
export class OperationsApi {
  private readonly http = inject(HttpClient);
  readonly error = signal<string | null>(null);

  private async get<T>(path: string, fallback: T): Promise<T> {
    try {
      return await firstValueFrom(this.http.get<T>(`${API_BASE_URL}${path}`));
    } catch {
      this.error.set('Nao foi possivel carregar os dados.');
      return fallback;
    }
  }

  private async post<T>(path: string, body: unknown): Promise<T | null> {
    this.error.set(null);
    try {
      return await firstValueFrom(this.http.post<T>(`${API_BASE_URL}${path}`, body));
    } catch {
      this.error.set('Nao foi possivel salvar o registro.');
      return null;
    }
  }

  suppliers(): Promise<Supplier[]> {
    return this.get('/api/suppliers', []);
  }

  createSupplier(input: CreateSupplierInput): Promise<Supplier | null> {
    return this.post('/api/suppliers', input);
  }

  stock(): Promise<Stock[]> {
    return this.get('/api/stock', []);
  }

  createStock(input: CreateStockInput): Promise<Stock | null> {
    return this.post('/api/stock', input);
  }

  addMovement(input: StockMovementInput): Promise<StockHistory | null> {
    return this.post('/api/stock/movements', input);
  }

  purchases(): Promise<Purchase[]> {
    return this.get('/api/purchases', []);
  }

  createPurchase(input: CreatePurchaseInput): Promise<Purchase | null> {
    return this.post('/api/purchases', input);
  }

  transactions(): Promise<Transaction[]> {
    return this.get('/api/transactions', []);
  }

  createTransaction(input: CreateTransactionInput): Promise<Transaction | null> {
    return this.post('/api/transactions', input);
  }

  cashier(): Promise<CashierView> {
    return this.get('/api/cashier', { balance: '0', transactions: [] });
  }

  users(): Promise<User[]> {
    return this.get('/api/users', []);
  }
}
