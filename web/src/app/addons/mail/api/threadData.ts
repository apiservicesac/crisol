import type { Many2oneValue } from '../../../core/api/types/recordValues';

export interface ThreadAttachment {
  id: number;
  name: string;
  mimetype: string | false;
  file_size: number | false;
  checksum: string | false;
}

export interface TrackingChange {
  id: number;
  field_label: string | false;
  field_type: string;
  old_value: string | number | boolean;
  new_value: string | number | boolean;
}

export interface ThreadSubtype {
  id: number;
  name: string;
  internal: boolean;
}

export interface ThreadMessage {
  id: number;
  date: string;
  body: string | false;
  subject: string | false;
  message_type: string;
  subtype: ThreadSubtype | false;
  is_note: boolean;
  author: Many2oneValue | false;
  email_from: string | false;
  activity_type: Many2oneValue | false;
  attachments: ThreadAttachment[];
  tracking: TrackingChange[];
}

export interface ThreadFollower {
  id: number;
  partner_id: number;
  name: string | false;
  email: string | false;
  is_active: boolean;
}

export type ActivityState = 'overdue' | 'today' | 'planned' | 'done';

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

export interface ThreadData {
  can_write: boolean;
  is_follower: boolean;
  partner_id: number | null;
  messages: ThreadMessage[];
  followers: ThreadFollower[];
  activities: ThreadActivity[];
}

export interface FollowerSubtype {
  id: number;
  name: string;
  internal: boolean;
  followed: boolean;
}
