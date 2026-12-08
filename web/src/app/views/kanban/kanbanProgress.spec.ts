import { KanbanProgress } from './kanbanProgress';

describe('KanbanProgress', () => {
  const arch = {
    tag: 'kanban',
    attrs: {},
    children: [
      {
        tag: 'progressbar',
        attrs: { field: 'state', colors: '{"done": "success", "late": "danger", "odd": "purple"}', sum_field: 'total' },
        children: [],
      },
    ],
  };

  it("reads the arch's progress bar: its field, known colors and summed field", () => {
    const progress = KanbanProgress.of(arch, {
      total: { type: 'monetary', string: 'Total', currency_field: 'currency_id' },
    });
    expect(progress?.field).toBe('state');
    expect([...(progress?.colors ?? new Map<string, string>()).entries()]).toEqual([
      ['done', 'success'],
      ['late', 'danger'],
    ]);
    expect(progress?.fieldNames()).toEqual(['state', 'total', 'currency_id']);
  });

  it('is absent without a progressbar element', () => {
    expect(KanbanProgress.of({ tag: 'kanban', attrs: {}, children: [] }, {})).toBeNull();
  });
});
