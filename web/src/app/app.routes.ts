import { Routes } from '@angular/router';
import { authGuard } from './core/auth/auth.guard';
import { LoginPage } from './features/login/login.page';
import { LandingPage } from './features/landing/landing.page';
import { ShellLayout } from './features/shell/shell.layout';
import { DashboardPage } from './features/dashboard/dashboard.page';
import { CustomersPage } from './features/customers/customers.page';
import { CatalogPage } from './features/catalog/catalog.page';
import { StockPage } from './features/stock/stock.page';
import { PurchasesPage } from './features/purchases/purchases.page';
import { OrdersPage } from './features/orders/orders.page';
import { CashierPage } from './features/cashier/cashier.page';
import { PaymentsPage } from './features/payments/payments.page';
import { UsersPage } from './features/users/users.page';
import { BillingPage } from './features/billing/billing.page';

export const routes: Routes = [
  { path: 'welcome', component: LandingPage },
  { path: 'login', component: LoginPage },
  {
    path: '',
    component: ShellLayout,
    canActivate: [authGuard],
    children: [
      { path: '', component: DashboardPage },
      { path: 'customers', component: CustomersPage },
      { path: 'catalog', component: CatalogPage },
      { path: 'stock', component: StockPage },
      { path: 'purchases', component: PurchasesPage },
      { path: 'orders', component: OrdersPage },
      { path: 'cashier', component: CashierPage },
      { path: 'payments', component: PaymentsPage },
      { path: 'users', component: UsersPage },
      { path: 'billing', component: BillingPage },
    ],
  },
  { path: '**', redirectTo: '' },
];
