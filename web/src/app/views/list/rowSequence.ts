import { moveItemInArray } from '@angular/cdk/drag-drop';
import type { ServerRecord } from '../../core/api/types/serverRecord';

export interface SequenceChange {
  id: number;
  sequence: number;
}

export class RowSequence {
  /** The sequences the rows get when the one at `from` moves to `to`, numbered from the lowest one they had. */
  static changes(records: readonly ServerRecord[], field: string, from: number, to: number): SequenceChange[] {
    const ordered = [...records];
    moveItemInArray(ordered, from, to);
    const sequences = records.map((record) => RowSequence.sequenceOf(record, field));
    const start = sequences.length > 0 ? Math.min(...sequences) : 0;
    return ordered.flatMap((record, index) =>
      RowSequence.sequenceOf(record, field) === start + index ? [] : [{ id: record.id, sequence: start + index }],
    );
  }

  private static sequenceOf(record: ServerRecord, field: string): number {
    const value = record[field];
    return typeof value === 'number' ? value : 0;
  }
}
