import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';
import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { LoginPage } from './login.page';
import { AuthService } from '../../core/auth/auth.service';

describe('LoginPage', () => {
  beforeEach(async () => {
    localStorage.clear();
    await TestBed.configureTestingModule({
      imports: [LoginPage],
      providers: [provideRouter([]), provideHttpClient(), provideHttpClientTesting()],
    }).compileComponents();
  });

  it('logs in and stores token', async () => {
    const fixture = TestBed.createComponent(LoginPage);
    const component = fixture.componentInstance;
    const http = TestBed.inject(HttpTestingController);
    const auth = TestBed.inject(AuthService);
    const router = TestBed.inject(Router);
    const nav = vi.spyOn(router, 'navigateByUrl').mockResolvedValue(true);

    component.form.setValue({ company_name: '', name: '', email: 'user@test.com', password: 'secret1' });
    component.submit();

    const req = http.expectOne((r) => r.url.endsWith('/api/auth/login'));
    expect(req.request.method).toBe('POST');
    expect(req.request.body).toEqual({ email: 'user@test.com', password: 'secret1' });
    req.flush({ token: 'jwt-token' });

    expect(auth.token()).toBe('jwt-token');
    expect(nav).toHaveBeenCalledWith('/');
    http.verify();
  });

  it('shows error on invalid credentials', () => {
    const fixture = TestBed.createComponent(LoginPage);
    const component = fixture.componentInstance;
    const http = TestBed.inject(HttpTestingController);

    component.form.setValue({ company_name: '', name: '', email: 'user@test.com', password: 'wrongpass' });
    component.submit();

    const req = http.expectOne((r) => r.url.endsWith('/api/auth/login'));
    req.flush({ error: 'unauthorized' }, { status: 401, statusText: 'Unauthorized' });

    expect(component.error()).toBe('Falha no login. Verifique suas credenciais.');
    expect(component.loading()).toBe(false);
    http.verify();
  });

  it('signs up company owner and stores token', async () => {
    const fixture = TestBed.createComponent(LoginPage);
    const component = fixture.componentInstance;
    const http = TestBed.inject(HttpTestingController);
    const auth = TestBed.inject(AuthService);
    const router = TestBed.inject(Router);
    const nav = vi.spyOn(router, 'navigateByUrl').mockResolvedValue(true);

    component.toggleMode();
    component.form.setValue({
      company_name: 'Minha Distribuidora',
      name: 'Dono',
      email: 'dono@test.com',
      password: 'segura123',
    });
    component.submit();

    const req = http.expectOne((r) => r.url.endsWith('/api/auth/signup'));
    expect(req.request.method).toBe('POST');
    expect(req.request.body.company_name).toBe('Minha Distribuidora');
    req.flush({ token: 'signup-jwt' });

    expect(auth.token()).toBe('signup-jwt');
    expect(nav).toHaveBeenCalledWith('/');
    http.verify();
  });
});
