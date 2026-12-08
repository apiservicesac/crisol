import { Injectable, inject } from '@angular/core';
import { LocaleStore } from '../i18n/localeStore';

/** Numbers in the locale of the user's language, with a fixed number of decimals, and read back as typed there. */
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

  /**
   * A number typed in the locale (`12,450.5` in `es-PE`, `12.450,5` in `es-ES`): its group separators are left out
   * and its decimal separator read as the point. Null when the text is not a number.
   */
  parse(text: string): number | null {
    const parts = new Intl.NumberFormat(this.localeStore.localeTag()).formatToParts(12345.6);
    const group = parts.find((part) => part.type === 'group')?.value ?? ',';
    const decimal = parts.find((part) => part.type === 'decimal')?.value ?? '.';
    const normalized = text.trim().split(group).join('').replace(decimal, '.').replace(/\s/g, '');
    if (normalized === '' || !/^-?\d*\.?\d*$/.test(normalized)) {
      return null;
    }
    const number = Number(normalized);
    return Number.isNaN(number) ? null : number;
  }
}
