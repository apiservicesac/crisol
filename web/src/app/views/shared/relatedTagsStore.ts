import { Injectable, inject, signal } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query';
import { ModelApi } from '../../core/api/modelApi';
import { RecordApi } from '../../core/api/recordApi';
import type { ServerRecord } from '../../core/api/types/recordValues';

/** A tag to draw: its record's name and color index. */
export interface RelatedTag {
  id: number;
  name: string;
  color: number;
}

/**
 * Names and colors of the records many2many tags show in lists and kanban cards. The tags every row or card asks for
 * in the same turn are read together, one read per related model, and kept for the session.
 */
@Injectable({ providedIn: 'root' })
export class RelatedTagsStore {
  private static readonly nameField = 'name';

  private readonly queryClient = inject(QueryClient);
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly known = signal<ReadonlyMap<string, ServerRecord>>(new Map());
  private readonly requested = new Set<string>();
  private readonly pending = new Map<string, { ids: Set<number>; colorField: string | null }>();
  private flushScheduled = false;

  /** Asks for the tags of `relation` with these ids; `tags` shows them once read. */
  request(relation: string, ids: readonly number[], colorField: string | null): void {
    for (const id of ids) {
      const key = RelatedTagsStore.key(relation, id);
      if (this.requested.has(key)) {
        continue;
      }
      this.requested.add(key);
      const batch = this.pending.get(relation) ?? { ids: new Set<number>(), colorField };
      batch.ids.add(id);
      this.pending.set(relation, batch);
    }
    if (this.pending.size > 0 && !this.flushScheduled) {
      this.flushScheduled = true;
      queueMicrotask(() => void this.flush());
    }
  }

  /** The tags read so far, in the order of `ids`; unknown ones show their id until read. */
  tags(relation: string, ids: readonly number[], colorField: string | null): RelatedTag[] {
    const known = this.known();
    return ids.map((id) => {
      const record = known.get(RelatedTagsStore.key(relation, id));
      const name = record?.[RelatedTagsStore.nameField];
      const color = colorField ? record?.[colorField] : 0;
      return { id, name: typeof name === 'string' ? name : `#${id}`, color: typeof color === 'number' ? color : 0 };
    });
  }

  private async flush(): Promise<void> {
    this.flushScheduled = false;
    const batches = [...this.pending.entries()];
    this.pending.clear();
    await Promise.all(batches.map(([relation, batch]) => this.read(relation, [...batch.ids], batch.colorField)));
  }

  private async read(relation: string, ids: number[], colorField: string | null): Promise<void> {
    try {
      const fields = await this.queryClient.query(this.modelApi.fieldsQuery(relation));
      const names = [RelatedTagsStore.nameField, ...(colorField ? [colorField] : [])].filter(
        (name) => fields[name] !== undefined,
      );
      const records = await this.queryClient.query(this.recordApi.readQuery(relation, ids, names));
      this.known.update((known) => {
        const next = new Map(known);
        for (const record of records) {
          next.set(RelatedTagsStore.key(relation, record.id), record);
        }
        return next;
      });
    } catch {
      for (const id of ids) {
        this.requested.delete(RelatedTagsStore.key(relation, id));
      }
    }
  }

  private static key(relation: string, id: number): string {
    return `${relation}:${id}`;
  }
}
