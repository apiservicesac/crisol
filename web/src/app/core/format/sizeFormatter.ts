import { Injectable, inject } from '@angular/core';
import { NumberFormatter } from './numberFormatter';

/** Odoo's `human_size`: a byte count as `32 bytes`, `1.21 KB`, `3.40 MB`. */
@Injectable({ providedIn: 'root' })
export class SizeFormatter {
  private static readonly units = ['bytes', 'KB', 'MB', 'GB', 'TB'];
  private readonly numberFormatter = inject(NumberFormatter);

  format(bytes: number): string {
    let size = bytes;
    let unit = 0;
    while (size >= 1024 && unit < SizeFormatter.units.length - 1) {
      size /= 1024;
      unit++;
    }
    return `${this.numberFormatter.format(size, unit === 0 ? 0 : 2)} ${SizeFormatter.units[unit] ?? ''}`;
  }
}
