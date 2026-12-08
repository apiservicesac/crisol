import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';

/** What a URL under `/crisol` shows. */
export type StackScreenKind = 'home' | 'collection' | 'form' | 'settings' | 'dialog' | 'notFound';

/** One screen of the action stack page: the URL it stands for (`key`), what it shows and its breadcrumb stack. */
export interface StackScreen {
  key: string;
  kind: StackScreenKind;
  trail: ResolvedStackEntry[];
}
