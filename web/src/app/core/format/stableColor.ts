// Portrait colors (tokens portrait-0 to portrait-7): the same name always gets the same color.

export class StableColor {
  private static readonly portraitColorCount = 8;

  static stableColor(name: string): string {
    let sum = 0;
    for (let index = 0; index < name.length; index++) {
      sum += name.charCodeAt(index);
    }
    return `var(--color-portrait-${sum % StableColor.portraitColorCount})`;
  }

  static initials(name: string, letters: 1 | 2): string {
    const words = name.trim().split(/\s+/).filter(Boolean);
    if (letters === 2 && words.length === 1) {
      return name.trim().slice(0, 2).toUpperCase();
    }
    const text = words
      .slice(0, letters)
      .map((word) => word.charAt(0))
      .join('');
    return text.toUpperCase() || '?';
  }
}
