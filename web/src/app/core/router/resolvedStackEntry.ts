import type { WindowAction } from '../api/types/menuItem';
import type { ActionStackEntry } from './actionStackEntry';

export interface ResolvedStackEntry extends ActionStackEntry {
  action: WindowAction;
}
