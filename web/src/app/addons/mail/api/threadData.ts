import type { Many2oneValue } from '../../../core/api/types/recordValues';

/** A file attached to a message. */
export interface ThreadAttachment {
  id: number;
  name: string;
  mimetype: string | false;
  file_size: number | false;
  checksum: string | false;
}

/** One field's change logged on a message, values in the column of their type. */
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

/** A message, note or system notification of a record's chatter. */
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

/** An open activity of a record. */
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

/** `mail_thread_data`: everything the chatter of one record shows. */
export interface ThreadData {
  can_write: boolean;
  is_follower: boolean;
  partner_id: number | null;
  messages: ThreadMessage[];
  followers: ThreadFollower[];
  activities: ThreadActivity[];
}

/** A subtype a follower may choose, `mail_follower_subtypes`. */
export interface FollowerSubtype {
  id: number;
  name: string;
  internal: boolean;
  followed: boolean;
}
