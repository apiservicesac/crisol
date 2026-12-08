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

  /** The first letter of a name, as the avatars show it. */
  static initial(name: string): string {
    return name.trim().charAt(0).toUpperCase() || '?';
  }
}
