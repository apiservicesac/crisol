/**
 * Formats dates with the strftime patterns of a language (`res.lang.date_format` and `time_format`, Odoo's
 * `%d/%m/%Y` and `%H:%M:%S`): days, months, years, hours, minutes, seconds, AM/PM and month and weekday names in the
 * locale. Unknown directives are kept as written.
 */
export class StrftimeFormatter {
  constructor(private readonly locale: string) {}

  format(date: Date, pattern: string): string {
    return pattern.replace(
      /%([a-zA-Z%])/g,
      (directive: string, letter: string) => this.directive(date, letter) ?? directive,
    );
  }

  private directive(date: Date, letter: string): string | null {
    const hours = date.getHours();
    switch (letter) {
      case 'd':
        return StrftimeFormatter.padded(date.getDate());
      case 'm':
        return StrftimeFormatter.padded(date.getMonth() + 1);
      case 'Y':
        return String(date.getFullYear());
      case 'y':
        return StrftimeFormatter.padded(date.getFullYear() % 100);
      case 'H':
        return StrftimeFormatter.padded(hours);
      case 'I':
        return StrftimeFormatter.padded(hours % 12 === 0 ? 12 : hours % 12);
      case 'M':
        return StrftimeFormatter.padded(date.getMinutes());
      case 'S':
        return StrftimeFormatter.padded(date.getSeconds());
      case 'p':
        return hours < 12 ? 'AM' : 'PM';
      case 'b':
        return date.toLocaleDateString(this.locale, { month: 'short' });
      case 'B':
        return date.toLocaleDateString(this.locale, { month: 'long' });
      case 'a':
        return date.toLocaleDateString(this.locale, { weekday: 'short' });
      case 'A':
        return date.toLocaleDateString(this.locale, { weekday: 'long' });
      case '%':
        return '%';
      default:
        return null;
    }
  }

  private static padded(value: number): string {
    return String(value).padStart(2, '0');
  }
}
