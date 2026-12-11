export class StrftimeParser {
  private static readonly numericDirectives: Record<string, string> = {
    d: '(\\d{1,2})',
    m: '(\\d{1,2})',
    Y: '(\\d{4})',
    y: '(\\d{2})',
    H: '(\\d{1,2})',
    I: '(\\d{1,2})',
    M: '(\\d{1,2})',
    S: '(\\d{1,2})',
  };

  constructor(private readonly locale: string) {}

  parse(text: string, pattern: string): Date | null {
    const letters: string[] = [];
    const source = pattern
      .trim()
      .split(/(%[a-zA-Z%])/)
      .map((part) => {
        const letter = part.startsWith('%') && part.length === 2 ? (part[1] ?? '') : null;
        if (letter === null) {
          return part.trim() === '' ? '\\s*' : '[^\\d\\p{L}]*';
        }
        if (letter === '%') {
          return '%';
        }
        letters.push(letter);
        return StrftimeParser.numericDirectives[letter] ?? '(\\p{L}+\\.?)';
      })
      .join('');
    const match = new RegExp(`^\\s*${source}\\s*$`, 'iu').exec(text);
    return match ? this.build(letters, match.slice(1)) : null;
  }

  private build(letters: string[], values: string[]): Date | null {
    const parts = { year: new Date().getFullYear(), month: 0, day: 1, hours: 0, minutes: 0, seconds: 0 };
    let afternoon: boolean | null = null;
    for (const [index, letter] of letters.entries()) {
      const value = values[index] ?? '';
      const number = Number(value);
      switch (letter) {
        case 'd':
          parts.day = number;
          break;
        case 'm':
          parts.month = number - 1;
          break;
        case 'Y':
          parts.year = number;
          break;
        case 'y':
          parts.year = 2000 + number;
          break;
        case 'H':
        case 'I':
          parts.hours = number;
          break;
        case 'M':
          parts.minutes = number;
          break;
        case 'S':
          parts.seconds = number;
          break;
        case 'p':
          afternoon = value.toUpperCase() === 'PM';
          break;
        case 'b':
        case 'B':
          parts.month = this.monthOf(value);
          break;
      }
    }
    if (afternoon !== null) {
      parts.hours = (parts.hours % 12) + (afternoon ? 12 : 0);
    }
    const date = new Date(parts.year, parts.month, parts.day, parts.hours, parts.minutes, parts.seconds);
    const fits =
      date.getFullYear() === parts.year &&
      date.getMonth() === parts.month &&
      date.getDate() === parts.day &&
      date.getHours() === parts.hours &&
      date.getMinutes() === parts.minutes;
    return fits ? date : null;
  }

  private monthOf(name: string): number {
    const wanted = name.replace('.', '').toLocaleLowerCase(this.locale);
    for (let month = 0; month < 12; month++) {
      const moment = new Date(2000, month, 1);
      for (const style of ['long', 'short'] as const) {
        const candidate = moment.toLocaleDateString(this.locale, { month: style }).replace('.', '');
        if (candidate.toLocaleLowerCase(this.locale) === wanted) {
          return month;
        }
      }
    }
    return -1;
  }
}
