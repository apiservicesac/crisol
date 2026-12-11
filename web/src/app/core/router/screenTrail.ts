import { Injectable, signal } from '@angular/core';
import type { ResolvedStackEntry } from './resolvedStackEntry';

@Injectable({ providedIn: 'root' })
export class ScreenTrail {
  readonly entries = signal<readonly ResolvedStackEntry[] | null>(null);
}
