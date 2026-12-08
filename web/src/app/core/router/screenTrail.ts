import { Injectable, signal } from '@angular/core';
import type { ResolvedStackEntry } from './resolvedStackEntry';

/**
 * The breadcrumb stack of the screen something is drawn in, provided by the action page, the form and the settings:
 * buttons deep in a view open window actions above it. The root one, which dialogs see, has none.
 */
@Injectable({ providedIn: 'root' })
export class ScreenTrail {
  readonly entries = signal<readonly ResolvedStackEntry[] | null>(null);
}
