import { Injectable, inject } from '@angular/core';
import type { RecordReference } from '../../core/router/actionStackEntry';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { SampleBackend } from './sample/sampleBackend';
import { SampleTranslator } from './sample/sampleTranslator';

/** Breadcrumb stacks of the sample actions, as the router resolves them, for the screens the catalog embeds. */
@Injectable()
export class SampleTrails {
  private readonly backend = inject(SampleBackend);
  private readonly translator = inject(SampleTranslator);

  /** The action's list or kanban, or one of its records (`new` for a new one) above it. */
  trail(path: string, record: RecordReference | null = null): ResolvedStackEntry[] {
    const action = this.translator.translated(this.backend.action(path));
    const top: ResolvedStackEntry = { path, activeId: null, resId: null, action };
    return record === null ? [top] : [top, { ...top, resId: record }];
  }
}
