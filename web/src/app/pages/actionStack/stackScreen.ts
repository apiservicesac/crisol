import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';

export type StackScreenKind = 'home' | 'collection' | 'form' | 'settings' | 'dialog' | 'notFound';

export interface StackScreen {
  key: string;
  kind: StackScreenKind;
  trail: ResolvedStackEntry[];
}
