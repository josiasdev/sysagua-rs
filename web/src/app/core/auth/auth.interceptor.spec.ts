import { TestBed } from '@angular/core/testing';
import { HttpClient, provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { authInterceptor } from './auth.interceptor';
import { AuthService } from './auth.service';

describe('authInterceptor', () => {
  beforeEach(() => {
    localStorage.clear();
    TestBed.configureTestingModule({
      providers: [
        provideHttpClient(withInterceptors([authInterceptor])),
        provideHttpClientTesting(),
      ],
    });
  });

  it('adds bearer token when logged in', () => {
    const auth = TestBed.inject(AuthService);
    auth.setToken('jwt-token');
    const http = TestBed.inject(HttpClient);
    const ctrl = TestBed.inject(HttpTestingController);

    http.get('/api/test').subscribe();
    const req = ctrl.expectOne('/api/test');
    expect(req.request.headers.get('Authorization')).toBe('Bearer jwt-token');
    req.flush({});
    ctrl.verify();
  });

  it('does not add header when logged out', () => {
    const http = TestBed.inject(HttpClient);
    const ctrl = TestBed.inject(HttpTestingController);

    http.get('/api/test').subscribe();
    const req = ctrl.expectOne('/api/test');
    expect(req.request.headers.has('Authorization')).toBe(false);
    req.flush({});
    ctrl.verify();
  });
});
