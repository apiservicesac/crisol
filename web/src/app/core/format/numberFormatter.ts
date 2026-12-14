import { Injectable, inject } from '@angular/core';
import { LocaleStore } from '../i18n/localeStore';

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
      signDisplay: 'negative',
    });
  }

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
