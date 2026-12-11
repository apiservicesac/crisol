export class StableColor {
  private static readonly portraitColorCount = 8;

  static stableColor(name: string): string {
    let sum = 0;
    for (let index = 0; index < name.length; index++) {
      sum += name.charCodeAt(index);
    }
    return `var(--color-portrait-${sum % StableColor.portraitColorCount})`;
  }

  static initial(name: string): string {
    return name.trim().charAt(0).toUpperCase() || '?';
  }
}
