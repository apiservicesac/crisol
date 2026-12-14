import { describe, expect, it } from 'vitest';
import type { ServerRecord } from '../../core/api/types/serverRecord';
import { RowSequence } from './rowSequence';

const row = (id: number, sequence: number): ServerRecord => ({ id, sequence });

describe('RowSequence', () => {
  it('numbers the rows from the lowest sequence in their new order', () => {
    const rows = [row(1, 10), row(2, 10), row(3, 10)];
    expect(RowSequence.changes(rows, 'sequence', 2, 0)).toEqual([
      { id: 1, sequence: 11 },
      { id: 2, sequence: 12 },
    ]);
  });

  it('only changes the rows whose sequence moves', () => {
    const rows = [row(1, 1), row(2, 2), row(3, 3), row(4, 4)];
    expect(RowSequence.changes(rows, 'sequence', 1, 2)).toEqual([
      { id: 3, sequence: 2 },
      { id: 2, sequence: 3 },
    ]);
  });
});
