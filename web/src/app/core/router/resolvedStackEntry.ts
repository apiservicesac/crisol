import type { WindowAction } from '../api/types/menuItem';
import type { ActionStackEntry } from './actionStackEntry';

/** A stack entry with the window action its path names. */
export interface ResolvedStackEntry extends ActionStackEntry {
  action: WindowAction;
}
