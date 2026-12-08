import type { Many2oneValue } from '../../../core/api/types/recordValues';

/** A message delivered to the user's inbox. */
export interface InboxNotification {
  id: number;
  message_id: number;
  is_read: boolean;
  date: string;
  body: string | false;
  preview: string | false;
  author: Many2oneValue | false;
  model: string | false;
  res_id: number | false;
  record_name: string | false;
  message_type: string;
}

/** `mail.notification.inbox_data`. */
export interface InboxFeed {
  unread: number;
  notifications: InboxNotification[];
}
