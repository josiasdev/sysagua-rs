import { inject, Injectable } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { API_BASE_URL } from '../config';
import { DeliveryPerson, Product } from './api.types';

export interface CreateProductInput {
  name: string;
  price?: string | null;
  cost?: string | null;
  unit?: string;
}

export interface CreateDeliveryPersonInput {
  name: string;
  phone?: string | null;
}

@Injectable({ providedIn: 'root' })
export class CatalogApi {
  private readonly http = inject(HttpClient);

  async products(): Promise<Product[]> {
    try {
      return await firstValueFrom(this.http.get<Product[]>(`${API_BASE_URL}/api/products`));
    } catch {
      return [];
    }
  }

  async createProduct(input: CreateProductInput): Promise<Product | null> {
    try {
      return await firstValueFrom(
        this.http.post<Product>(`${API_BASE_URL}/api/products`, input),
      );
    } catch {
      return null;
    }
  }

  async deliveryPersons(): Promise<DeliveryPerson[]> {
    try {
      return await firstValueFrom(
        this.http.get<DeliveryPerson[]>(`${API_BASE_URL}/api/delivery-persons`),
      );
    } catch {
      return [];
    }
  }

  async createDeliveryPerson(
    input: CreateDeliveryPersonInput,
  ): Promise<DeliveryPerson | null> {
    try {
      return await firstValueFrom(
        this.http.post<DeliveryPerson>(`${API_BASE_URL}/api/delivery-persons`, input),
      );
    } catch {
      return null;
    }
  }
}
