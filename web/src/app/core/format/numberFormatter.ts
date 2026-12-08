import { Injectable, inject } from '@angular/core';
import { LocaleStore } from '../i18n/localeStore';

/** Numbers in the locale of the user's language, with a fixed number of decimals. */
@Injectable({ providedIn: 'root' })
export class NumberFormatter {
  private readonly localeStore = inject(LocaleStore);

  format(value: number, decimals: number): string {
    if (Number.isNaN(value)) {
      return '';
    }
    return value.toLocaleString(this.localeStore.localeTag(), {
      minimumFractionDigits: decimals,
      maximumFractionDigits: decimals,
    });
  }
}
