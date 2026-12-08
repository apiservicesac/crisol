import { ActionContext } from './actionContext';

describe('ActionContext', () => {
  it('reads and writes default values', () => {
    const context = new ActionContext({ default_is_company: true, default_ids: [1], other: 2 });
    expect(context.defaults()).toEqual({ is_company: true });
    expect(context.withDefaults({ parent_id: 5 }).defaults()).toEqual({ is_company: true, parent_id: 5 });
    expect(ActionContext.of('not a dict').values).toEqual({});
  });

  it('gives a bound wizard the record it was opened from', () => {
    const context = new ActionContext({ active_id_field: 'user_id' });
    expect(context.withActiveId(2).values).toEqual({ active_id_field: 'user_id', default_user_id: 2 });
    expect(context.withActiveId(null)).toBe(context);
  });

  it('filters the records pointing at the record an action was opened from', () => {
    const context = new ActionContext({ active_model_field: 'res_model', active_id_field: 'res_id' });
    expect(context.activeDomain({ model: 'res.partner', id: 5 })).toEqual([
      ['res_model', '=', 'res.partner'],
      ['res_id', '=', 5],
    ]);
    expect(context.activeDomain(null)).toEqual([]);
    expect(new ActionContext().activeDomain({ model: 'res.partner', id: 5 })).toEqual([]);
  });

  it('reads search defaults, active_test and the dialog size', () => {
    const context = new ActionContext({
      search_default_companies: 1,
      search_default_persons: 0,
      active_test: false,
      dialog_size: 'large',
    });
    expect(context.searchDefaults()).toEqual(['companies']);
    expect(context.searchContext()).toEqual({ active_test: false });
    expect(new ActionContext({ active_test: 0 }).searchContext()).toEqual({ active_test: false });
    expect(new ActionContext().searchContext()).toEqual({});
    expect(context.dialogSize()).toBe('large');
  });
});
