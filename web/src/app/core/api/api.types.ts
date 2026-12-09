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

export interface PriceQuote {
  asset: string;
  currency: string;
  price: string;
  amount_brl: string | null;
  amount_asset: string | null;
  label_pt: string;
}

export interface PixCharge {
  id: string;
  amount_brl: string;
  status: string;
  status_label_pt: string;
  copy_paste_code: string;
  description: string;
  steps_pt: string[];
}

export interface PixConfirmation {
  id: string;
  confirmed: boolean;
  status: string;
  status_label_pt: string;
}


export interface Supplier {
  id: number;
  social_reason: string;
  trade_name: string | null;
  cnpj: string | null;
  phone: string | null;
  state_registration: string | null;
  municipal_registration: string | null;
  active: boolean;
  street: string | null;
  number: string | null;
  neighborhood: string | null;
  city: string | null;
  state: string | null;
}

export interface Stock {
  id: number;
  product_id: number;
  initial_quantity: number;
  total_entries: number;
  total_withdrawals: number;
  current_quantity: number;
  created_at: string;
  updated_at: string;
}

export interface StockHistory {
  id: number;
  stock_id: number;
  responsible_user_id: string | null;
  type: string;
  quantity: number;
  description: string | null;
  date: string;
}

export interface Purchase {
  id: number;
  supplier_id: number | null;
  active: boolean;
  total: string | null;
  paid_amount: string | null;
  balance: string | null;
  payment_method: string | null;
  payment_status: string | null;
  description: string | null;
  nfe: string | null;
  entry_at: string | null;
  created_at: string;
}

export interface Transaction {
  id: number;
  amount: string;
  type: string;
  payment_method: string | null;
  description: string;
  responsible_user_id: string | null;
  order_id: number | null;
  purchase_id: number | null;
  created_at: string;
}

export interface CashierView {
  balance: string;
  transactions: Transaction[];
}

export interface User {
  id: string;
  name: string;
  surname: string | null;
  phone: string | null;
  email: string;
  status: string;
  access: string;
  created_at: string;
  updated_at: string;
}

