import type { ServerRecord } from '../../core/api/types/serverRecord';

/** Whether a record is a company, which shows a building instead of its initial when it has no picture. */
export class CompanyRecord {
  static readonly field = 'is_company';

  static is(record: ServerRecord): boolean {
    return record[CompanyRecord.field] === true;
  }
}
