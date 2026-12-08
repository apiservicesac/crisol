import { ServerJson } from '../api/serverJson';
import type { ArchElement, ArchNode } from '../api/types/viewArch';
import { PythonLiteralParser } from './pythonLiteralParser';

/**
 * Reads an element of a view arch the way Odoo does, so every view agrees: booleans (`"1"`, `"True"`, `"true"`),
 * CSS classes, the highlighted button, `options` (a Python dict), `digits` and `widget`. Its static methods walk the
 * arch tree.
 */
export class ArchElementReader {
  private static readonly trueValues = new Set(['1', 'True', 'true']);
  private static readonly falseValues = new Set(['0', 'False', 'false']);
  private static readonly highlightClasses = ['oe_highlight', 'btn-primary'];

  constructor(readonly element: ArchElement) {}

  static isElement(node: ArchNode): node is ArchElement {
    return 'tag' in node;
  }

  static children(element: ArchElement): ArchElement[] {
    return element.children.filter((child) => ArchElementReader.isElement(child));
  }

  /** Every `<field>` under an element, depth first, except those inside a field's own sub-views. */
  static fields(element: ArchElement): ArchElement[] {
    return ArchElementReader.children(element).flatMap((child) =>
      child.tag === 'field' ? [child] : ArchElementReader.fields(child),
    );
  }

  /** The text of an element and its descendants, trimmed. */
  static text(element: ArchElement): string {
    return element.children
      .map((child) => (ArchElementReader.isElement(child) ? ArchElementReader.text(child) : child.text))
      .join('')
      .trim();
  }

  attribute(name: string): string | undefined {
    return this.element.attrs[name];
  }

  /** A boolean attribute that is on (`nolabel="1"`, `password="True"`). */
  isTrue(name: string): boolean {
    return ArchElementReader.trueValues.has(this.attribute(name) ?? '');
  }

  /** A boolean attribute that is explicitly off (`create="0"`); absent is not off. */
  isFalse(name: string): boolean {
    return ArchElementReader.falseValues.has(this.attribute(name) ?? '');
  }

  classes(): string[] {
    return (this.attribute('class') ?? '').split(/\s+/).filter(Boolean);
  }

  hasClass(name: string): boolean {
    return this.classes().includes(name);
  }

  /** Odoo's primary button: `oe_highlight` or `btn-primary`. */
  isHighlighted(): boolean {
    return ArchElementReader.highlightClasses.some((name) => this.hasClass(name));
  }

  /** The arch's `options` dict; empty without one or when it cannot be read. */
  options(): Record<string, unknown> {
    const parsed = new PythonLiteralParser(this.attribute('options') ?? '{}').parse();
    return ServerJson.isRecordObject(parsed) ? parsed : {};
  }

  /** A text option (`color_field`, `mode`), null when absent or not text. */
  optionText(key: string): string | null {
    const value = this.options()[key];
    return typeof value === 'string' ? value : null;
  }

  /** A flag option (`enable_sms`, `no_create`). */
  optionFlag(key: string): boolean {
    return this.options()[key] === true;
  }

  /** The decimals of Odoo's `digits="[12, 6]"` (6), null without it. */
  digits(): number | null {
    const parsed = new PythonLiteralParser(this.attribute('digits') ?? '').parse();
    const decimals: unknown = Array.isArray(parsed) ? parsed[1] : undefined;
    return typeof decimals === 'number' ? decimals : null;
  }

  widget(): string | null {
    return this.attribute('widget') ?? null;
  }
}
