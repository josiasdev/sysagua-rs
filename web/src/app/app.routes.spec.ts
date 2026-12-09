import { authGuard } from './core/auth/auth.guard';
import { routes } from './app.routes';

describe('routes', () => {
  it('protects shell routes with authGuard and exposes login', () => {
    const login = routes.find((r) => r.path === 'login');
    expect(login).toBeTruthy();

    const shell = routes.find((r) => r.path === '' && r.children?.length);
    expect(shell).toBeTruthy();
    expect(shell?.canActivate).toContain(authGuard);

    const children = (shell?.children ?? []).map((r) => r.path);
    expect(children).toEqual(expect.arrayContaining(['', 'customers', 'catalog', 'stock', 'purchases', 'orders', 'cashier', 'payments', 'users']));
  });
});
