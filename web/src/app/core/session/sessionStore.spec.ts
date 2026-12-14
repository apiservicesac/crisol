import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import type { SessionInfo } from '../api/types/sessionInfo';
import { SessionStore } from './sessionStore';

const ana: SessionInfo = {
  user: { id: 2, name: 'Ana Torres', login: 'ana', lang: 'es_PE' },
  company: { id: 1, name: 'My Company', parent_id: null },
  companies: [{ id: 1, name: 'My Company', parent_id: null }],
  active_company_ids: [1],
  groups: ['base.group_user'],
  lang_parameters: { date_format: '%d/%m/%Y', time_format: '%H:%M:%S' },
  modules: ['base'],
};

describe('SessionStore', () => {
  beforeEach(() => {
    globalThis.fetch = (input: RequestInfo | URL) => {
      const url = input instanceof Request ? input.url : String(input);
      if (url.endsWith('/auth/signup')) {
        return Promise.resolve(new Response(JSON.stringify({ mfa: 'totp' }), { status: 200 }));
      }
      return Promise.resolve(
        url.endsWith('/session/login')
          ? new Response(JSON.stringify(ana), { status: 200 })
          : new Response(JSON.stringify({ error: { code: 'not_authenticated', message: 'login' } }), { status: 401 }),
      );
    };
    TestBed.configureTestingModule({
      providers: [provideRouter([]), provideTanStackQuery(() => new QueryClient())],
    });
  });

  it('shows the user and company right after login, without reloading', async () => {
    const store = TestBed.inject(SessionStore);
    expect(await store.ensureSession()).toBeNull();
    expect(store.user()).toBeNull();
    await store.login('ana', 'secret');
    TestBed.tick();
    expect(store.user()?.name).toBe('Ana Torres');
    expect(store.company()?.name).toBe('My Company');

    await store.logout();
    TestBed.tick();
    expect(store.user()).toBeNull();
    await store.login('ana', 'secret');
    TestBed.tick();
    expect(store.user()?.name).toBe('Ana Torres');
  });

  it('keeps no answer of the previous user', async () => {
    const store = TestBed.inject(SessionStore);
    const queryClient = TestBed.inject(QueryClient);
    queryClient.setQueryData(['records', 'res.partner'], [1, 2]);
    await store.login('ana', 'secret');
    expect(queryClient.getQueryData(['records', 'res.partner'])).toBeUndefined();
  });

  it('opens no session when a signup link still needs the second factor', async () => {
    const store = TestBed.inject(SessionStore);
    expect(await store.signup('token', 'new-password')).toEqual({ mfa: 'totp' });
    TestBed.tick();
    expect(store.user()).toBeNull();
  });
});
