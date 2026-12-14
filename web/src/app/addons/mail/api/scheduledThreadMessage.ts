import type { Many2oneValue } from '../../../core/api/types/many2oneValue';

export interface ScheduledThreadMessage {
  id: number;
  subject: string | false;
  body: string | false;
  author_id: Many2oneValue | null;
  scheduled_date: string;
  is_note: boolean;
  email_cc: string | false;
}
