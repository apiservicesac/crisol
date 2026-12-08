import { Injectable, inject } from '@angular/core';
import { QueryClient, queryOptions } from '@tanstack/angular-query';
import { ModelApi } from '../api/modelApi';
import { QueryKeys } from '../api/queryKeys';
import { RecordApi } from '../api/recordApi';
import type { RelatedTag } from './relatedTag';

interface PendingRead {
  ids: Set<number>;
  read: Promise<Map<number, RelatedTag>>;
}

/**
 * Names and colors of the records many2many tags show in lists and kanban cards, cached as queries of the related
 * model (so renaming a tag refreshes them). The tags every row or card asks for in the same turn are read together,
 * one read per related model.
 */
@Injectable({ providedIn: 'root' })
export class RelatedTagsLoader {
  private static readonly nameField = 'name';

  private readonly queryClient = inject(QueryClient);
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly pending = new Map<string, PendingRead>();

  tagsQuery(relation: string, ids: readonly number[], colorField: string | null) {
    return queryOptions({
      queryKey: QueryKeys.recordQuery(relation, 'tags', [...ids], colorField),
      queryFn: async (): Promise<RelatedTag[]> => {
        const known = await this.load(relation, ids, colorField);
        return ids.map((id) => known.get(id) ?? { id, name: `#${id}`, color: 0 });
      },
    });
  }

  /** Joins the read of this turn for the model (and color field), started once the turn ends. */
  private load(relation: string, ids: readonly number[], colorField: string | null): Promise<Map<number, RelatedTag>> {
    const key = `${relation}|${colorField ?? ''}`;
    let batch = this.pending.get(key);
    if (!batch) {
      const batchIds = new Set<number>();
      const read = new Promise<void>((resolve) => {
        queueMicrotask(resolve);
      }).then(() => {
        this.pending.delete(key);
        return this.read(relation, [...batchIds], colorField);
      });
      batch = { ids: batchIds, read };
      this.pending.set(key, batch);
    }
    for (const id of ids) {
      batch.ids.add(id);
    }
    return batch.read;
  }

  private async read(relation: string, ids: number[], colorField: string | null): Promise<Map<number, RelatedTag>> {
    const fields = await this.queryClient.query(this.modelApi.fieldsQuery(relation));
    const names = [RelatedTagsLoader.nameField, ...(colorField ? [colorField] : [])].filter(
      (name) => fields[name] !== undefined,
    );
    const records = await this.recordApi.read(relation, ids, names);
    return new Map(
      records.map((record) => {
        const name = record[RelatedTagsLoader.nameField];
        const color = colorField ? record[colorField] : 0;
        return [
          record.id,
          {
            id: record.id,
            name: typeof name === 'string' ? name : `#${record.id}`,
            color: typeof color === 'number' ? color : 0,
          },
        ];
      }),
    );
  }
}
