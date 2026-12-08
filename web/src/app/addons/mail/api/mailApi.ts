import { Injectable, inject } from '@angular/core';
import { QueryClient, queryOptions } from '@tanstack/angular-query';
import { ApiClient } from '../../../core/api/apiClient';
import { ServerJson } from '../../../core/api/serverJson';
import type { ActivityGroup } from './activityGroup';
import type { InboxFeed } from './inboxFeed';
import type { FollowerSubtype, ThreadData } from './threadData';
import { QueryKeys } from '../../../core/api/queryKeys';

/** What a message posted from the chatter carries. */
export interface MessageDraft {
  body: string;
  note: boolean;
  partnerIds: number[];
  attachmentIds: number[];
}

/**
 * The `mail` module's chatter, inbox and activity menu, through model methods (`docs/11-messaging.md`). There is no
 * real-time bus yet: the queries poll every `pollMilliseconds`, and every change refetches them.
 */
@Injectable({ providedIn: 'root' })
export class MailApi {
  static readonly pollMilliseconds = 30_000;
  static readonly notificationModel = 'mail.notification';
  static readonly activityModel = 'mail.activity';
  static readonly threadKey = 'mail_thread';

  private readonly client = inject(ApiClient);
  private readonly queryClient = inject(QueryClient);

  threadQuery(model: string, id: number) {
    return queryOptions({
      // Under the model's record keys, so saving the record (which may log tracked changes) refetches its chatter.
      queryKey: QueryKeys.recordQuery(model, MailApi.threadKey, id),
      queryFn: async () => ServerJson.trustServerJson<ThreadData>(await this.call(model, 'mail_thread_data', [id])),
      refetchInterval: MailApi.pollMilliseconds,
      retry: false,
      meta: { errorDisplay: 'silent' },
    });
  }

  inboxQuery() {
    return queryOptions({
      queryKey: [...QueryKeys.mail(), 'inbox'] as const,
      queryFn: async () =>
        ServerJson.trustServerJson<InboxFeed>(await this.call(MailApi.notificationModel, 'inbox_data', [])),
      refetchInterval: MailApi.pollMilliseconds,
      retry: false,
      meta: { errorDisplay: 'silent' },
    });
  }

  activityGroupsQuery() {
    return queryOptions({
      queryKey: [...QueryKeys.mail(), 'activities'] as const,
      queryFn: async () =>
        ServerJson.trustServerJson<ActivityGroup[]>(
          await this.call(MailApi.activityModel, 'systray_activity_groups', []),
        ),
      refetchInterval: MailApi.pollMilliseconds,
      retry: false,
      meta: { errorDisplay: 'silent' },
    });
  }

  async postMessage(model: string, id: number, draft: MessageDraft): Promise<void> {
    await this.call(model, 'message_post', [id], {
      body: draft.body,
      subtype_xmlid: draft.note ? 'mail.mt_note' : 'mail.mt_comment',
      partner_ids: draft.partnerIds,
      attachment_ids: draft.attachmentIds,
    });
    await this.refresh();
  }

  async subscribe(model: string, id: number, partnerIds: number[], subtypeIds: number[] | null = null): Promise<void> {
    await this.call(model, 'message_subscribe', [id], {
      partner_ids: partnerIds,
      ...(subtypeIds === null ? {} : { subtype_ids: subtypeIds }),
    });
    await this.refresh();
  }

  async unsubscribe(model: string, id: number, partnerIds: number[]): Promise<void> {
    await this.call(model, 'message_unsubscribe', [id], { partner_ids: partnerIds });
    await this.refresh();
  }

  async followerSubtypes(model: string, id: number, followerId: number): Promise<FollowerSubtype[]> {
    return ServerJson.trustServerJson<FollowerSubtype[]>(
      await this.call(model, 'mail_follower_subtypes', [id], { follower_id: followerId }),
    );
  }

  async markActivityDone(activityId: number, feedback: string): Promise<void> {
    await this.call(MailApi.activityModel, 'action_feedback', [activityId], { feedback });
    await this.refresh();
  }

  async cancelActivity(activityId: number): Promise<void> {
    await this.client.post(`/models/${MailApi.activityModel}/unlink`, { ids: [activityId] });
    await this.refresh();
  }

  /** Marks notifications read; all unread ones of the user without ids. */
  async markRead(notificationIds: number[]): Promise<void> {
    await this.call(MailApi.notificationModel, 'mark_as_read', notificationIds);
    await this.refresh();
  }

  /** Refetches the chatters, the inbox and the activity menu. */
  async refresh(): Promise<void> {
    await this.queryClient.invalidateQueries({
      predicate: (query) => query.queryKey[0] === QueryKeys.mail()[0] || query.queryKey[2] === MailApi.threadKey,
    });
  }

  private async call(model: string, method: string, ids: number[], methodArguments: object = {}): Promise<unknown> {
    const result = await this.client.post<{ result: unknown }>(`/models/${model}/call/${method}`, {
      ids,
      arguments: methodArguments,
    });
    return result.result;
  }
}
