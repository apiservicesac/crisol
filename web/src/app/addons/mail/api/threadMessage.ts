import type { Many2oneValue } from '../../../core/api/types/many2oneValue';
import type { ThreadAttachment } from './threadAttachment';
import type { TrackingChange } from './trackingChange';
import type { ThreadSubtype } from './threadSubtype';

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
