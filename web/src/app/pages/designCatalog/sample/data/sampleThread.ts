import type { ThreadData } from '../../../../addons/mail/api/threadData';

/** The chatter of a sample contact: a message, a note, a tracked change, followers and activities in each state. */
export class SampleThread {
  static data(): ThreadData {
    return {
      can_write: true,
      is_follower: true,
      partner_id: 2,
      followers: [
        { id: 1, partner_id: 2, name: 'Lucía Fernández', email: 'lucia@example.com', is_active: true },
        { id: 2, partner_id: 4, name: 'Martín Quispe', email: 'martin@example.com', is_active: true },
      ],
      activities: [
        SampleThread.activity(1, 'designCatalog.sample.chatter.call', '2026-12-01', 'overdue'),
        SampleThread.activity(2, 'designCatalog.sample.chatter.meeting', '2026-12-08', 'today'),
        SampleThread.activity(3, 'designCatalog.sample.chatter.email', '2026-12-20', 'planned'),
      ],
      messages: [
        {
          id: 3,
          date: '2026-12-05 14:32:00',
          body: '<p>designCatalog.sample.chatter.message</p>',
          subject: false,
          message_type: 'comment',
          subtype: { id: 1, name: 'Discussions', internal: false },
          is_note: false,
          author: [2, 'Lucía Fernández'],
          email_from: false,
          activity_type: false,
          attachments: [
            { id: 1, name: 'cotizacion-S00041.pdf', mimetype: 'application/pdf', file_size: 48213, checksum: false },
          ],
          tracking: [],
        },
        {
          id: 2,
          date: '2026-12-04 09:10:00',
          body: '<p>designCatalog.sample.chatter.note</p>',
          subject: false,
          message_type: 'comment',
          subtype: { id: 2, name: 'Note', internal: true },
          is_note: true,
          author: [4, 'Martín Quispe'],
          email_from: false,
          activity_type: false,
          attachments: [],
          tracking: [],
        },
        {
          id: 1,
          date: '2026-12-03 18:00:00',
          body: false,
          subject: false,
          message_type: 'notification',
          subtype: false,
          is_note: false,
          author: [4, 'Martín Quispe'],
          email_from: false,
          activity_type: false,
          attachments: [],
          tracking: [
            {
              id: 1,
              field_label: 'designCatalog.sample.fields.creditLimit',
              field_type: 'monetary',
              old_value: 20000,
              new_value: 25000,
            },
          ],
        },
      ],
    };
  }

  private static activity(
    id: number,
    summary: string,
    deadline: string,
    state: 'overdue' | 'today' | 'planned',
  ): ThreadData['activities'][number] {
    return {
      id,
      activity_type: [id, summary],
      activity_category: 'default',
      icon: id === 1 ? 'fa-phone' : id === 2 ? 'fa-users' : 'fa-envelope',
      summary,
      note: false,
      date_deadline: deadline,
      state,
      user: [2, 'Lucía Fernández'],
      create_user: [4, 'Martín Quispe'],
      create_date: '2026-11-30 10:00:00',
    };
  }
}
