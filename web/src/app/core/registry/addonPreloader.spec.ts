import { TestBed } from '@angular/core/testing';
import { provideTanStackQuery, QueryClient } from '@tanstack/angular-query';
import { AddonPreloader } from './addonPreloader';
import { InstalledAddons } from './installedAddons';
import { RegistryTokens } from './registryTokens';

describe('AddonPreloader', () => {
  class Loaded {
    readonly kind = 'loaded';
  }

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('loads every installed view and widget once, while the browser is idle', async () => {
    const list = vi.fn(() => Promise.resolve(Loaded));
    const char = vi.fn(() => Promise.resolve(Loaded));
    const absent = vi.fn(() => Promise.resolve(Loaded));
    const idle: (() => void)[] = [];
    vi.stubGlobal('requestIdleCallback', (callback: () => void) => idle.push(callback));
    TestBed.configureTestingModule({
      providers: [
        provideTanStackQuery(() => new QueryClient()),
        RegistryTokens.provideViewTypes([{ viewType: 'list', icon: 'list', label: 'views.list', load: list }]),
        RegistryTokens.provideFieldWidgets([
          { name: 'char', load: char },
          { name: 'email', load: char },
          { name: 'absent', module: 'absent', load: absent },
        ]),
      ],
    });
    const preloader = TestBed.inject(AddonPreloader);
    preloader.preloadWhenIdle();
    preloader.preloadWhenIdle();
    expect(list).not.toHaveBeenCalled();

    while (idle.length > 0) {
      idle.shift()?.();
      await new Promise((resolve) => setTimeout(resolve));
    }
    expect(list).toHaveBeenCalledTimes(1);
    expect(char).toHaveBeenCalledTimes(1);
    expect(absent).not.toHaveBeenCalled();
    expect(TestBed.inject(InstalledAddons).loadedComponent({ load: list })).toBe(Loaded);
  });

  it('loads again a component whose code failed to arrive', async () => {
    TestBed.configureTestingModule({ providers: [provideTanStackQuery(() => new QueryClient())] });
    const addons = TestBed.inject(InstalledAddons);
    const load = vi.fn().mockRejectedValueOnce(new Error('offline')).mockResolvedValueOnce(Loaded);
    await expect(addons.load({ load })).rejects.toThrow('offline');
    await expect(addons.load({ load })).resolves.toBe(Loaded);
  });
});
