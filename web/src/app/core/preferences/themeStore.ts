import { Injectable, computed, effect, signal } from '@angular/core';

export type ThemePreference = 'light' | 'dark' | 'system';

/**
 * Light or dark, as Odoo's Dark Mode: the system's preference until the user picks one in the user menu, kept in
 * this browser. The theme in use is `data-theme` on `<html>`, which switches the tokens (`styles/darkTheme.css`).
 */
@Injectable({ providedIn: 'root' })
export class ThemeStore {
  static readonly storageKey = 'crisol.theme';
  private readonly systemDark = matchMedia('(prefers-color-scheme: dark)');
  private readonly preference = signal<ThemePreference>(ThemeStore.storedPreference());
  private readonly systemPrefersDark = signal(this.systemDark.matches);
  /** Whether the dark theme is in use. */
  readonly dark = computed(
    () => this.preference() === 'dark' || (this.preference() === 'system' && this.systemPrefersDark()),
  );

  constructor() {
    this.systemDark.addEventListener('change', (event) => {
      this.systemPrefersDark.set(event.matches);
    });
    effect(() => {
      document.documentElement.dataset['theme'] = this.dark() ? 'dark' : 'light';
    });
  }

  /** Switches to the other theme and keeps the choice. */
  toggle(): void {
    const next: ThemePreference = this.dark() ? 'light' : 'dark';
    localStorage.setItem(ThemeStore.storageKey, next);
    this.preference.set(next);
  }

  private static storedPreference(): ThemePreference {
    const stored = localStorage.getItem(ThemeStore.storageKey);
    return stored === 'light' || stored === 'dark' ? stored : 'system';
  }
}
