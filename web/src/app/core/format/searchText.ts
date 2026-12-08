export class SearchText {
  /** Case and accent insensitive matching, so "panaderia" finds "Panadería". */
  static normalizeSearchText(text: string): string {
    return text
      .normalize('NFD')
      .replace(/\p{Diacritic}/gu, '')
      .toLowerCase()
      .trim();
  }

  static matchesSearch(text: string, query: string): boolean {
    const normalizedQuery = SearchText.normalizeSearchText(query);
    return normalizedQuery === '' || SearchText.normalizeSearchText(text).includes(normalizedQuery);
  }
}
