/** How a combobox compares typed text with its choices: case and accents do not count. */
export class ComboboxText {
  static normalized(text: string): string {
    return text
      .normalize('NFD')
      .replace(/\p{Diacritic}/gu, '')
      .toLowerCase()
      .trim();
  }

  static matches(label: string, query: string): boolean {
    return ComboboxText.normalized(label).includes(ComboboxText.normalized(query));
  }
}
