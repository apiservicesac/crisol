import { Injectable, inject } from '@angular/core';
import { QueryClient, queryOptions } from '@tanstack/angular-query';
import { ModelApi } from '../api/modelApi';
import { QueryKeys } from '../api/queryKeys';
import { RecordApi } from '../api/recordApi';
import { RecordNameField } from '../api/recordNameField';

/** The name a record shows by, read from the field its model names records with. */
@Injectable({ providedIn: 'root' })
export class RecordNames {
  private readonly recordApi = inject(RecordApi);
  private readonly modelApi = inject(ModelApi);
  private readonly queryClient = inject(QueryClient);

  nameQuery(model: string, id: number) {
    return queryOptions({
      queryKey: QueryKeys.recordQuery(model, 'name', id),
      queryFn: async () => {
        const fields = await this.queryClient.query(this.modelApi.fieldsQuery(model)).catch(() => ({}));
        return this.recordApi.recordName(model, id, RecordNameField.of(fields));
      },
    });
  }
}
