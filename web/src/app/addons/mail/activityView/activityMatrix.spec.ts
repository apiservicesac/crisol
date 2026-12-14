import { ActivityMatrix } from './activityMatrix';

describe('ActivityMatrix', () => {
  it('keeps the soonest activity of each record and type and counts the records', () => {
    const matrix = new ActivityMatrix(
      [
        { id: 1, res_id: 7, activity_type_id: [2, 'Call'], date_deadline: '2026-12-20', summary: 'Later' },
        { id: 2, res_id: 7, activity_type_id: [2, 'Call'], date_deadline: '2026-12-10', summary: 'Sooner' },
        { id: 3, res_id: 8, activity_type_id: [4, 'To-Do'], date_deadline: '2026-12-14', summary: '' },
      ],
      new Date(2026, 11, 14),
    );
    expect(matrix.cell(7, 2)).toEqual({ activityIds: [2, 1], deadline: '2026-12-10', days: -4, summary: 'Sooner' });
    expect(matrix.cell(8, 4)?.days).toBe(0);
    expect(matrix.cell(8, 2)).toBeNull();
    expect(matrix.recordsWith(2)).toBe(1);
  });
});
