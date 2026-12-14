import type { ThreadActivity } from './threadActivity';
import type { ThreadFollower } from './threadFollower';
import type { ScheduledThreadMessage } from './scheduledThreadMessage';
import type { ThreadMessage } from './threadMessage';

export interface ThreadData {
  can_write: boolean;
  is_follower: boolean;
  partner_id: number | null;
  messages: ThreadMessage[];
  followers: ThreadFollower[];
  activities: ThreadActivity[];
  scheduled_messages: ScheduledThreadMessage[];
}
