import { inject, Injectable } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { API_BASE_URL } from '../config';
import { DeliveryPerson, Product } from './api.types';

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

  async deliveryPersons(): Promise<DeliveryPerson[]> {
    try {
      return await firstValueFrom(
        this.http.get<DeliveryPerson[]>(`${API_BASE_URL}/api/delivery-persons`),
      );
    } catch {
      return [];
    }
  }
}
