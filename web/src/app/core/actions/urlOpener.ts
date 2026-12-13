import { Injectable } from '@angular/core';

export type UrlTarget = 'new' | 'self' | 'download';

@Injectable({ providedIn: 'root' })
export class UrlOpener {
  private static readonly allowedProtocols = ['http:', 'https:'];

  static safe(url: string): URL | null {
    try {
      const parsed = new URL(url, window.location.origin);
      return UrlOpener.allowedProtocols.includes(parsed.protocol) ? parsed : null;
    } catch {
      return null;
    }
  }

  open(url: string, target: UrlTarget): boolean {
    const safe = UrlOpener.safe(url);
    if (!safe) {
      return false;
    }
    if (target === 'self') {
      window.location.assign(safe.href);
    } else if (target === 'download') {
      const link = document.createElement('a');
      link.href = safe.href;
      link.download = '';
      link.click();
    } else {
      window.open(safe.href, '_blank', 'noopener');
    }
    return true;
  }
}
