import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../../core/api/types/recordValues';

/** A model of the catalog's sample backend: its fields, the XML of its views by type and its records. */
export interface SampleModel {
  name: string;
  fields: FieldDescriptions;
  views: Record<string, string>;
  records: ServerRecord[];
  /** What its methods answer (`call/<method>`), by method name. */
  methods?: Record<string, unknown>;
}
