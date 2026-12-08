import { Injectable, computed, effect, inject, signal } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../api/recordApi';
import { InstalledAddons } from '../registry/installedAddons';
import { SessionStore } from '../session/sessionStore';

export type ColorScheme = 'system' | 'light' | 'dark';

/**
 * Light or dark, as Odoo 20's color scheme: the user's Theme in My Preferences (`res.users.color_scheme` of the
 * `web` module, kept on the server for each user); the system's preference while it is System and before anyone
 * signs in. The theme in use is `data-theme` on `<html>`, which switches the tokens (`styles/darkTheme.css`).
 */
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
      enabled: userId !== undefined && this.addons.modules().has(ThemeStore.colorSchemeModule),
    };
  });

  /** The user's choice; System without a user or before their settings load. */
  readonly colorScheme = computed<ColorScheme>(() => {
    const value = this.userColorScheme.data()?.[0]?.[ThemeStore.colorSchemeField];
    return value === 'light' || value === 'dark' ? value : 'system';
  });

  /** Whether the dark theme is in use. */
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
