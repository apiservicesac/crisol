export class ContentDisposition {
  /** The file name of a `Content-Disposition` header: the UTF-8 `filename*`, else `filename`. */
  static contentDispositionName(header: string | null, fallback: string): string {
    if (!header) {
      return fallback;
    }
    const encoded = /filename\*=UTF-8''([^;]+)/i.exec(header)?.[1];
    if (encoded) {
      try {
        return decodeURIComponent(encoded);
      } catch {
        return fallback;
      }
    }
    return /filename="([^"]*)"/i.exec(header)?.[1] ?? fallback;
  }
}
