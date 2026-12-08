import { Routes } from '@angular/router';
import { authGuard } from './core/auth/auth.guard';
import { LoginPage } from './features/login/login.page';
import { ShellLayout } from './features/shell/shell.layout';
import { DashboardPage } from './features/dashboard/dashboard.page';
import { PlaceholderPage } from './features/shell/placeholder.page';

export const routes: Routes = [
  { path: 'login', component: LoginPage },
  {
    path: '',
    component: ShellLayout,
    canActivate: [authGuard],
    children: [
      { path: '', component: DashboardPage },
      { path: 'customers', component: PlaceholderPage },
      { path: 'orders', component: PlaceholderPage },
      { path: 'payments', component: PlaceholderPage },
    ],
  },
  { path: '**', redirectTo: '' },
];
