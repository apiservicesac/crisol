import { TestBed } from '@angular/core/testing';
import { RecordApi } from '../../../core/api/recordApi';
import type { RecordValues } from '../../../core/api/types/recordValues';
import { FormContext } from './formContext';

describe('FormContext', () => {
  function configure(answer: RecordValues): { form: FormContext; calls: string[] } {
    const calls: string[] = [];
    const recordApi: Pick<RecordApi, 'onchange'> = {
      onchange: (_model: string, _values: RecordValues, field: string | null): Promise<RecordValues> => {
        calls.push(field ?? '');
        return Promise.resolve(answer);
      },
    };
    TestBed.configureTestingModule({ providers: [FormContext, { provide: RecordApi, useValue: recordApi }] });
    const form = TestBed.inject(FormContext);
    form.model.set('res.partner');
    form.state.record.set({ id: 5, phone: '987654321', country_id: false });
    return { form, calls };
  }

  it('asks the server when an onchange method watches the changed field', async () => {
    const { form, calls } = configure({ phone: '+51 987 654 321' });
    form.fields.set({ phone: { type: 'char', string: 'Phone', onchange: true } });
    form.state.setValue('phone', '987654321');
    await form.fieldChanged('phone');
    expect(calls).toEqual(['phone']);
    expect(form.state.values()['phone']).toBe('+51 987 654 321');
  });

  it('leaves fields nothing watches alone', async () => {
    const { form, calls } = configure({});
    form.fields.set({ phone: { type: 'char', string: 'Phone' } });
    await form.fieldChanged('phone');
    expect(calls).toEqual([]);
  });

  it('applies only the answer to the last change when answers arrive out of order', async () => {
    const answers: ((values: RecordValues) => void)[] = [];
    const recordApi: Pick<RecordApi, 'onchange'> = {
      onchange: () =>
        new Promise<RecordValues>((resolve) => {
          answers.push(resolve);
        }),
    };
    TestBed.configureTestingModule({ providers: [FormContext, { provide: RecordApi, useValue: recordApi }] });
    const form = TestBed.inject(FormContext);
    form.fields.set({ phone: { type: 'char', string: 'Phone', onchange: true } });
    const first = form.fieldChanged('phone');
    const second = form.fieldChanged('phone');
    answers[1]?.({ phone: 'second' });
    await second;
    answers[0]?.({ phone: 'first' });
    await first;
    expect(form.state.values()['phone']).toBe('second');
  });
});
