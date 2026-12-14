import { Injectable, computed, effect, inject, signal } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../api/recordApi';
import { InstalledAddons } from '../registry/installedAddons';
import { SessionStore } from '../session/sessionStore';

export type ColorScheme = 'system' | 'light' | 'dark';

@Injectable({ providedIn: 'root' })
export class ThemeStore {
  static readonly userModel = 'res.users';
  static readonly colorSchemeField = 'color_scheme';
  static readonly colorSchemeModule = 'web';

  private readonly sessionStore = inject(SessionStore);
  private readonly recordApi = inject(RecordApi);
  private readonly addons = inject(InstalledAddons);
  private readonly systemDark = matchMedia('(prefers-color-scheme: dark)');
  private readonly systemPrefersDark = signal(this.systemDark.matches);

  private readonly userColorScheme = injectQuery(() => {
    const userId = this.sessionStore.user()?.id;
    return {
      ...this.recordApi.readQuery(ThemeStore.userModel, userId === undefined ? [] : [userId], [
        ThemeStore.colorSchemeField,
      ]),
      enabled:
        userId !== undefined &&
        this.sessionStore.isInternal() &&
        this.addons.modules().has(ThemeStore.colorSchemeModule),
    };
  });

  readonly colorScheme = computed<ColorScheme>(() => {
    const value = this.userColorScheme.data()?.[0]?.[ThemeStore.colorSchemeField];
    return value === 'light' || value === 'dark' ? value : 'system';
  });

  readonly dark = computed(
    () => this.colorScheme() === 'dark' || (this.colorScheme() === 'system' && this.systemPrefersDark()),
  );

  constructor() {
    this.systemDark.addEventListener('change', (event) => {
      this.systemPrefersDark.set(event.matches);
    });
    effect(() => {
      document.documentElement.dataset['theme'] = this.dark() ? 'dark' : 'light';
    });
  }
}
