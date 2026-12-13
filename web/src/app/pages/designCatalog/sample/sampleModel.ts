import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../../core/api/types/serverRecord';

export interface SampleModel {
  name: string;
  fields: FieldDescriptions;
  views: Record<string, string>;
  records: ServerRecord[];
  methods?: Record<string, unknown>;
}
