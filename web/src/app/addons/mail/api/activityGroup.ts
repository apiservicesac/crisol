import type { Many2oneValue } from '../../../core/api/types/many2oneValue';
import type { ActivityState } from './activityState';

export interface ActivitySummaryItem {
  id: number;
  res_id: number;
  res_name: string | false;
  summary: string | false;
  activity_type: Many2oneValue | false;
  icon: string | false;
  date_deadline: string;
  state: ActivityState;
}

export interface ActivityGroup {
  model: string;
  name: string;
  overdue: number;
  today: number;
  planned: number;
  total: number;
  activities: ActivitySummaryItem[];
}
