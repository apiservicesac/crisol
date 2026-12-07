import { UrlSegment, type UrlMatchResult } from '@angular/router';
import { CrisolUrl } from './crisolUrl';

/**
 * Matches every URL under `/crisol` with at least one segment and hands the segments to the page as the `stack`
 * input; the page parses them, so a URL outside the grammar shows the not found page.
 */
export function actionStackMatcher(segments: UrlSegment[]): UrlMatchResult | null {
  const [prefix, ...stack] = segments;
  if (prefix?.path !== CrisolUrl.root.slice(1) || stack.length === 0) {
    return null;
  }
  const path = stack.map((segment) => segment.path).join('/');
  return { consumed: segments, posParams: { stack: new UrlSegment(path, {}) } };
}
