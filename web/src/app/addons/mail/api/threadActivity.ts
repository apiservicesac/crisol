import type { Many2oneValue } from '../../../core/api/types/many2oneValue';
import type { ActivityState } from './activityState';

export interface ThreadActivity {
  id: number;
  activity_type: Many2oneValue | false;
  activity_category: string | false;
  icon: string | false;
  summary: string | false;
  note: string | false;
  date_deadline: string;
  state: ActivityState;
  user: Many2oneValue | false;
  create_user: Many2oneValue | false;
  create_date: string | false;
}
