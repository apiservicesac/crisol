import type { Many2oneValue } from '../../../core/api/types/recordValues';
import type { ActivityState } from './threadData';

/** One of the user's open activities in the activity menu. */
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

/** The user's open activities of one model, `mail.activity.systray_activity_groups`. */
export interface ActivityGroup {
  model: string;
  name: string;
  overdue: number;
  today: number;
  planned: number;
  total: number;
  activities: ActivitySummaryItem[];
}
