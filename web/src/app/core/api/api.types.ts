export interface Customer {
  id: number;
  name: string;
  phone: string | null;
  cnpj: string | null;
  active: boolean;
  street: string | null;
  number: string | null;
  neighborhood: string | null;
  city: string | null;
  state: string | null;
  created_at: string;
}

export interface Product {
  id: number;
  name: string;
  price: string | null;
  cost: string | null;
  unit: string;
  active: boolean;
}

export interface DeliveryPerson {
  id: number;
  name: string;
  phone: string | null;
  active: boolean;
}

export interface Order {
  id: number;
  customer_id: number | null;
  delivery_person_id: number | null;
  delivery_status: string;
  total: string | null;
  paid_amount: string | null;
  balance: string | null;
  payment_method: string | null;
  payment_status: string | null;
  description: string | null;
  created_at: string;
  items?: OrderItem[];
}

export interface OrderItem {
  id: number;
  order_id: number;
  product_id: number;
  quantity: number;
  unit_price: string;
  total: string | null;
}

export interface PaymentIntent {
  id: string;
  order_id: number | null;
  network: 'stellar' | 'solana';
  asset: string;
  amount: string;
  destination_address: string;
  reference: string;
  status: string;
  tx_hash: string | null;
  created_at: string;
  updated_at: string;
}

export interface Settlement {
  id: number;
  intent_id: string;
  network: string;
  tx_hash: string;
  confirmed: boolean;
  raw_status: string | null;
  confirmed_at: string | null;
  created_at: string;
}
