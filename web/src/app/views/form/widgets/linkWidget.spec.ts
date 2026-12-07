import { TestBed } from '@angular/core/testing';
import { RecordApi } from '../../../core/api/recordApi';
import type { RecordValues } from '../../../core/api/types/recordValues';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { FormContext } from '../formContext';
import { LinkWidget } from './linkWidget';

describe('LinkWidget', () => {
  it('asks the onchange once the phone is typed, not at every key', async () => {
    const calls: string[] = [];
    const recordApi: Pick<RecordApi, 'onchange'> = {
      onchange: (_model: string, _values: RecordValues, field: string | null): Promise<RecordValues> => {
        calls.push(field ?? '');
        return Promise.resolve({ phone: '+51 987 654 321' });
      },
    };
    TestBed.configureTestingModule({ providers: [FormContext, { provide: RecordApi, useValue: recordApi }] });
    const form = TestBed.inject(FormContext);
    form.model.set('res.partner');
    form.fields.set({ phone: { type: 'char', string: 'Phone', onchange: true } });
    form.state.record.set({ id: 5, phone: false });
    const fixture = TestBed.createComponent(LinkWidget);
    const node: ArchElement = { tag: 'field', attrs: { name: 'phone', widget: 'phone' }, children: [] };
    fixture.componentRef.setInput('fieldName', 'phone');
    fixture.componentRef.setInput('field', { type: 'char', string: 'Phone', onchange: true });
    fixture.componentRef.setInput('node', node);
    fixture.componentRef.setInput('readonly', false);
    fixture.componentRef.setInput('invalid', false);
    fixture.componentRef.setInput('inputId', 'field-phone');
    fixture.componentRef.setInput('display', 'block');
    await fixture.whenStable();
    const element: unknown = fixture.nativeElement;
    const input = element instanceof HTMLElement ? element.querySelector('input') : null;
    if (!input) {
      throw new Error('the widget has no input');
    }
    input.value = '987654321';
    input.dispatchEvent(new Event('input'));
    expect(calls).toEqual([]);
    expect(form.state.values()['phone']).toBe('987654321');
    input.dispatchEvent(new Event('change'));
    await fixture.whenStable();
    expect(calls).toEqual(['phone']);
    expect(form.state.values()['phone']).toBe('+51 987 654 321');
  });
});
