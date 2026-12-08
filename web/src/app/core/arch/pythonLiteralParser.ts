/**
 * Reads a Python literal as Odoo writes `options` in archs (`{'color_field': 'color', 'no_create': True}`): dicts,
 * lists and tuples, strings, numbers, `True`, `False` and `None`. Anything else makes the whole literal unreadable.
 */
export class PythonLiteralParser {
  private position = 0;

  constructor(private readonly source: string) {}

  /** The value of the literal, or `undefined` when it is not one. */
  parse(): unknown {
    try {
      const value = this.value();
      this.skipSpaces();
      return this.position === this.source.length ? value : undefined;
    } catch {
      return undefined;
    }
  }

  private value(): unknown {
    this.skipSpaces();
    const character = this.source[this.position];
    if (character === '{') {
      return this.dict();
    }
    if (character === '[' || character === '(') {
      return this.sequence(character === '[' ? ']' : ')');
    }
    if (character === "'" || character === '"') {
      return this.string(character);
    }
    return this.word();
  }

  private dict(): Record<string, unknown> {
    const result: Record<string, unknown> = {};
    this.position++;
    while (!this.consume('}')) {
      const key = this.value();
      this.expect(':');
      result[String(key)] = this.value();
      this.consume(',');
    }
    return result;
  }

  private sequence(closing: string): unknown[] {
    const result: unknown[] = [];
    this.position++;
    while (!this.consume(closing)) {
      result.push(this.value());
      this.consume(',');
    }
    return result;
  }

  private string(quote: string): string {
    let result = '';
    this.position++;
    while (this.source[this.position] !== quote) {
      const character = this.source[this.position];
      if (character === undefined) {
        throw new Error('unterminated string');
      }
      result += character === '\\' ? (this.source[++this.position] ?? '') : character;
      this.position++;
    }
    this.position++;
    return result;
  }

  private word(): unknown {
    const match = /^[\w.+-]+/.exec(this.source.slice(this.position));
    if (!match) {
      throw new Error('unexpected character');
    }
    this.position += match[0].length;
    const words: Record<string, unknown> = { True: true, true: true, False: false, false: false, None: null };
    if (match[0] in words) {
      return words[match[0]];
    }
    const number = Number(match[0]);
    if (Number.isNaN(number)) {
      throw new Error('not a literal');
    }
    return number;
  }

  private consume(character: string): boolean {
    this.skipSpaces();
    if (this.source[this.position] === character) {
      this.position++;
      return true;
    }
    if (this.position >= this.source.length) {
      throw new Error('unexpected end');
    }
    return false;
  }

  private expect(character: string): void {
    if (!this.consume(character)) {
      throw new Error(`expected ${character}`);
    }
  }

  private skipSpaces(): void {
    while (/\s/.test(this.source[this.position] ?? '')) {
      this.position++;
    }
  }
}
