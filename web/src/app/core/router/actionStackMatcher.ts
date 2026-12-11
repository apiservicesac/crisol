import { UrlSegment, type UrlMatchResult } from '@angular/router';
import { CrisolUrl } from './crisolUrl';

export function actionStackMatcher(segments: UrlSegment[]): UrlMatchResult | null {
  const [prefix, ...stack] = segments;
  if (prefix?.path !== CrisolUrl.root.slice(1)) {
    return null;
  }
  const path = stack.map((segment) => segment.path).join('/');
  return { consumed: segments, posParams: { stack: new UrlSegment(path, {}) } };
}
