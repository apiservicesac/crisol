import { Injectable, inject } from '@angular/core';
import { QueryClient, queryOptions } from '@tanstack/angular-query';
import { ApiClient } from '../../../core/api/apiClient';
import { ServerJson } from '../../../core/api/serverJson';
import type { ActivityGroup } from './activityGroup';
import type { Composition, CompositionTemplate, RenderedComposition } from './composition';
import type { InboxFeed } from './inboxFeed';
import type { TemplatePreview } from './templatePreview';
import type { FollowerSubtype } from './followerSubtype';
import type { ThreadData } from './threadData';
import { QueryKeys } from '../../../core/api/queryKeys';

export interface MessageDraft {
  body: string;
  note: boolean;
  partnerIds: number[];
  attachmentIds: number[];
}

@Injectable({ providedIn: 'root' })
export class MailApi {
  static readonly pollMilliseconds = 300_000;
  static readonly notificationModel = 'mail.notification';
  static readonly activityModel = 'mail.activity';
  static readonly scheduledMessageModel = 'mail.scheduled.message';
  static readonly threadKey = 'mail_thread';
  static readonly composerModel = 'mail.compose.message';
  static readonly templateModel = 'mail.template';

  private readonly client = inject(ApiClient);
  private readonly queryClient = inject(QueryClient);

  threadQuery(model: string, id: number) {
    return queryOptions({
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

  async postScheduledMessage(scheduledId: number): Promise<void> {
    await this.call(MailApi.scheduledMessageModel, 'post_message', [scheduledId]);
    await this.refresh();
  }

  async cancelScheduledMessage(scheduledId: number): Promise<void> {
    await this.client.post(`/models/${MailApi.scheduledMessageModel}/unlink`, { ids: [scheduledId] });
    await this.refresh();
  }

  async markRead(notificationIds: number[]): Promise<void> {
    await this.call(MailApi.notificationModel, 'mark_as_read', notificationIds);
    await this.refresh();
  }

  templatesQuery(model: string) {
    return queryOptions({
      queryKey: QueryKeys.recordQuery(MailApi.templateModel, 'composer', model),
      queryFn: async () => {
        const answer = await this.client.post<{ records: CompositionTemplate[] }>(
          `/models/${MailApi.templateModel}/search_read`,
          { domain: [['model', '=', model]], fields: ['id', 'name'], limit: 80, offset: 0 },
        );
        return answer.records;
      },
    });
  }

  async renderTemplate(templateId: number, recordId: number): Promise<RenderedComposition> {
    return ServerJson.trustServerJson<RenderedComposition>(
      await this.call(MailApi.composerModel, 'render_template', [], { template_id: templateId, res_id: recordId }),
    );
  }

  async sendComposition(composition: Composition): Promise<void> {
    const wizardId = await this.createComposition(composition);
    await this.call(MailApi.composerModel, 'action_send_mail', [wizardId]);
    await this.refresh();
  }

  async saveCompositionAsTemplate(composition: Composition): Promise<number> {
    const wizardId = await this.createComposition(composition);
    const answer = await this.call(MailApi.composerModel, 'action_save_as_template', [wizardId]);
    await this.queryClient.invalidateQueries({ queryKey: QueryKeys.records(MailApi.templateModel) });
    const templateId: unknown = ServerJson.isRecordObject(answer) ? answer['template_id'] : null;
    return typeof templateId === 'number' ? templateId : 0;
  }

  async previewTemplate(templateId: number, recordId: number, language: string): Promise<TemplatePreview> {
    return ServerJson.trustServerJson<TemplatePreview>(
      await this.call(MailApi.templateModel, 'preview', [templateId], { res_id: recordId, lang: language }),
    );
  }

  private async createComposition(composition: Composition): Promise<number> {
    const created = await this.client.post<{ id: number }>(`/models/${MailApi.composerModel}/create`, {
      values: {
        model: composition.model,
        res_ids: JSON.stringify([composition.recordId]),
        subject: composition.subject,
        body: composition.body,
        partner_ids: composition.partnerIds,
        attachment_ids: composition.attachmentIds,
        template_id: composition.templateId ?? false,
        email_cc: composition.emailCc.trim() || false,
        scheduled_date: composition.scheduledDate ? composition.scheduledDate.toISOString() : false,
      },
    });
    return created.id;
  }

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
