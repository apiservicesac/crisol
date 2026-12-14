import type { ServerRecord } from '../../../core/api/types/serverRecord';
import { ActivityDeadline } from '../chatter/activityDeadline';
import type { ActivityCell } from './activityCell';

export class ActivityMatrix {
  private readonly cells = new Map<string, ActivityCell>();
  private readonly counts = new Map<number, number>();

  constructor(activities: readonly ServerRecord[], today: Date) {
    const sorted = [...activities].sort((left, right) =>
      String(left['date_deadline']).localeCompare(String(right['date_deadline'])),
    );
    for (const activity of sorted) {
      const resId = activity['res_id'];
      const typeId = ActivityMatrix.relationId(activity['activity_type_id']);
      const deadline = activity['date_deadline'];
      if (typeof resId !== 'number' || typeId === null || typeof deadline !== 'string') {
        continue;
      }
      const key = ActivityMatrix.key(resId, typeId);
      const cell = this.cells.get(key);
      if (cell) {
        cell.activityIds.push(activity.id);
        continue;
      }
      const summary = activity['summary'];
      this.cells.set(key, {
        activityIds: [activity.id],
        deadline,
        days: ActivityDeadline.daysUntil(deadline, today),
        summary: typeof summary === 'string' ? summary : '',
      });
      this.counts.set(typeId, (this.counts.get(typeId) ?? 0) + 1);
    }
  }

  private static key(resId: number, typeId: number): string {
    return `${String(resId)}:${String(typeId)}`;
  }

  private static relationId(value: unknown): number | null {
    if (Array.isArray(value)) {
      const id = ActivityMatrix.at(value, 0);
      return typeof id === 'number' ? id : null;
    }
    return typeof value === 'number' ? value : null;
  }

  private static at(values: readonly unknown[], index: number): unknown {
    return values[index];
  }

  cell(resId: number, typeId: number): ActivityCell | null {
    return this.cells.get(ActivityMatrix.key(resId, typeId)) ?? null;
  }

  recordsWith(typeId: number): number {
    return this.counts.get(typeId) ?? 0;
  }
}
