import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import { ApiClient } from '../api/apiClient';
import { MenuApi } from '../api/menuApi';
import { ModelApi } from '../api/modelApi';
import { DeveloperModeStore } from './developerModeStore';

describe('DeveloperModeStore', () => {
  let sent: Headers[];

  beforeEach(() => {
    sent = [];
    localStorage.removeItem(DeveloperModeStore.storageKey);
    vi.stubGlobal('fetch', (_url: string, init: RequestInit) => {
      sent.push(new Headers(init.headers));
      return Promise.resolve(new Response('[]', { status: 200 }));
    });
    TestBed.configureTestingModule({
      providers: [provideRouter([]), provideTanStackQuery(() => new QueryClient())],
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
    localStorage.removeItem(DeveloperModeStore.storageKey);
  });

  it('marks every request while enabled', async () => {
    const client = TestBed.inject(ApiClient);
    await client.get('/menus');
    TestBed.inject(DeveloperModeStore).set(true);
    await client.get('/menus');
    expect(sent.map((headers) => headers.get(DeveloperModeStore.header))).toEqual([null, '1']);
    expect(localStorage.getItem(DeveloperModeStore.storageKey)).toBe('true');
  });

  it('keys the menus and views on it, so switching it fetches them again', () => {
    const menuApi = TestBed.inject(MenuApi);
    const modelApi = TestBed.inject(ModelApi);
    const before = [menuApi.menusQuery().queryKey, modelApi.viewQuery('res.users', 'form').queryKey];
    TestBed.inject(DeveloperModeStore).set(true);
    const after = [menuApi.menusQuery().queryKey, modelApi.viewQuery('res.users', 'form').queryKey];
    expect(before).toEqual([
      ['menus', false],
      ['view', 'res.users', 'form', null, false, ''],
    ]);
    expect(after).toEqual([
      ['menus', true],
      ['view', 'res.users', 'form', null, true, ''],
    ]);
  });
});
