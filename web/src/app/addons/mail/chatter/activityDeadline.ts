export class ActivityDeadline {
  /** Whole days from today to a deadline (`YYYY-MM-DD`), in the browser's calendar: negative when overdue. */
  static daysUntil(deadline: string, today: Date): number {
    const [year = 0, month = 1, day = 1] = deadline.split('-').map(Number);
    const due = Date.UTC(year, month - 1, day);
    const now = Date.UTC(today.getFullYear(), today.getMonth(), today.getDate());
    return Math.round((due - now) / 86_400_000);
  }

  /** The translation key and count of an activity's deadline, as Odoo writes it: Today, Tomorrow, 3 days overdue. */
  static deadlineLabel(days: number): { key: string; count: number } {
    if (days === 0) {
      return { key: 'mail.dueToday', count: 0 };
    }
    if (days === 1) {
      return { key: 'mail.dueTomorrow', count: 1 };
    }
    if (days === -1) {
      return { key: 'mail.dueYesterday', count: 1 };
    }
    return days < 0 ? { key: 'mail.daysOverdue', count: -days } : { key: 'mail.dueInDays', count: days };
  }
}
