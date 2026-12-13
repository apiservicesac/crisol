export class DecimalSum {
  private static readonly decimalText = /^(-?)(\d*)(?:\.(\d*))?$/;

  static of(values: readonly unknown[]): string {
    const parsed = values.flatMap((value) => {
      const text = DecimalSum.text(value);
      const match = text === null ? null : DecimalSum.decimalText.exec(text);
      return match ? [{ negative: match[1] === '-', whole: match[2] || '0', fraction: match[3] ?? '' }] : [];
    });
    const scale = Math.max(0, ...parsed.map((part) => part.fraction.length));
    let total = 0n;
    for (const part of parsed) {
      const units = BigInt(part.whole + part.fraction.padEnd(scale, '0'));
      total += part.negative ? -units : units;
    }
    const negative = total < 0n;
    const digits = (negative ? -total : total).toString().padStart(scale + 1, '0');
    const whole = digits.slice(0, digits.length - scale);
    const fraction = digits.slice(digits.length - scale);
    return `${negative ? '-' : ''}${whole}${scale > 0 ? `.${fraction}` : ''}`;
  }

  private static text(value: unknown): string | null {
    if (typeof value === 'string') {
      return value.trim();
    }
    if (typeof value === 'number' && Number.isFinite(value)) {
      return DecimalSum.plain(value);
    }
    return null;
  }

  private static plain(value: number): string {
    const text = String(value);
    if (!/e/i.test(text)) {
      return text;
    }
    return value.toFixed(20).replace(/0+$/, '').replace(/\.$/, '');
  }
}
