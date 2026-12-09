import { Routes } from '@angular/router';
import { authGuard } from './core/auth/auth.guard';
import { LoginPage } from './features/login/login.page';
import { ShellLayout } from './features/shell/shell.layout';
import { DashboardPage } from './features/dashboard/dashboard.page';
import { CustomersPage } from './features/customers/customers.page';
import { OrdersPage } from './features/orders/orders.page';
import { PaymentsPage } from './features/payments/payments.page';

export const routes: Routes = [
  { path: 'login', component: LoginPage },
  {
    path: '',
    component: ShellLayout,
    canActivate: [authGuard],
    children: [
      { path: '', component: DashboardPage },
      { path: 'customers', component: CustomersPage },
      { path: 'orders', component: OrdersPage },
      { path: 'payments', component: PaymentsPage },
    ],
  },
  { path: '**', redirectTo: '' },
];
