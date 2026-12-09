import { inject, Injectable, signal } from '@angular/core';
import { HttpClient } from '@angular/common/http';
import { firstValueFrom } from 'rxjs';
import { API_BASE_URL } from '../config';
import { PaymentIntent, PixCharge, PixConfirmation, PriceQuote, Settlement } from './api.types';

export interface CreateIntentInput {
  order_id: number | null;
  network: 'stellar' | 'solana';
  asset: string;
  amount: string;
}

export interface ReconcileSummary {
  checked: number;
  confirmed: number;
  failed: number;
  skipped: number;
}

@Injectable({ providedIn: 'root' })
export class PaymentsApi {
  private readonly http = inject(HttpClient);
  readonly loading = signal(false);
  readonly error = signal<string | null>(null);

  async list(): Promise<PaymentIntent[]> {
    this.loading.set(true);
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.get<PaymentIntent[]>(`${API_BASE_URL}/api/payments/intents`),
      );
    } catch {
      this.error.set('Nao foi possivel carregar intencoes de pagamento.');
      return [];
    } finally {
      this.loading.set(false);
    }
  }

  async createIntent(input: CreateIntentInput): Promise<PaymentIntent | null> {
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.post<PaymentIntent>(`${API_BASE_URL}/api/payments/intents`, input),
      );
    } catch {
      this.error.set('Nao foi possivel criar a cobranca cripto.');
      return null;
    }
  }

  async confirm(intentId: string, txHash: string): Promise<Settlement | null> {
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.post<Settlement>(
          `${API_BASE_URL}/api/payments/intents/${intentId}/confirm`,
          { tx_hash: txHash },
        ),
      );
    } catch {
      this.error.set('Nao foi possivel verificar a transacao on-chain.');
      return null;
    }
  }

  async reconcile(): Promise<ReconcileSummary | null> {
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.post<ReconcileSummary>(`${API_BASE_URL}/api/payments/reconcile`, {}),
      );
    } catch {
      this.error.set('Nao foi possivel reconciliar as cobrancas.');
      return null;
    }
  }

  async quoteBrl(asset: string, amountBrl: string): Promise<PriceQuote | null> {
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.get<PriceQuote>(`${API_BASE_URL}/api/payments/quote`, {
          params: { asset, currency: 'BRL', amount_brl: amountBrl },
        }),
      );
    } catch {
      this.error.set('Nao foi possivel calcular a cotacao agora. Voce pode informar o valor manualmente.');
      return null;
    }
  }

  async createPixCharge(amountBrl: string, description?: string): Promise<PixCharge | null> {
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.post<PixCharge>(`${API_BASE_URL}/api/payments/pix/charge`, {
          amount_brl: amountBrl,
          description: description ?? null,
        }),
      );
    } catch {
      this.error.set('Nao foi possivel gerar o Pix de teste.');
      return null;
    }
  }

  async confirmPixCharge(chargeId: string): Promise<PixConfirmation | null> {
    this.error.set(null);
    try {
      return await firstValueFrom(
        this.http.post<PixConfirmation>(`${API_BASE_URL}/api/payments/pix/confirm`, {
          charge_id: chargeId,
        }),
      );
    } catch {
      this.error.set('Nao foi possivel confirmar o pagamento Pix.');
      return null;
    }
  }
}
