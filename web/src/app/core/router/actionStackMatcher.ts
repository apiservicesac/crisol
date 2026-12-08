import { UrlSegment, type UrlMatchResult } from '@angular/router';
import { CrisolUrl } from './crisolUrl';

/**
 * Matches `/crisol` and every URL under it and hands the segments to the page as the `stack` input (empty for the
 * apps); the page parses them, so a URL outside the grammar shows the not found page.
 */
export function actionStackMatcher(segments: UrlSegment[]): UrlMatchResult | null {
  const [prefix, ...stack] = segments;
  if (prefix?.path !== CrisolUrl.root.slice(1)) {
    return null;
  }
  const path = stack.map((segment) => segment.path).join('/');
  return { consumed: segments, posParams: { stack: new UrlSegment(path, {}) } };
}
