import { TestBed, type ComponentFixture } from '@angular/core/testing';
import { ComponentTesting } from '../../../../../testing/componentTesting';
import { FakeServer } from '../../../../../testing/fakeServer';
import { ArchButtonHost } from '../../../../core/actions/archButtonHost';
import { ArchButtonRunner } from '../../../../core/actions/archButtonRunner';
import { RecordApi } from '../../../../core/api/recordApi';
import type { RecordValues } from '../../../../core/api/types/recordValues';
import type { ArchElement } from '../../../../core/api/types/archElement';
import { FormContext } from '../../host/formContext';
import { LinkWidget } from './linkWidget';

describe('LinkWidget', () => {
  const field = { type: 'char', string: 'Phone', onchange: true } as const;

  function configure(record: RecordValues): { form: FormContext; calls: string[] } {
    const calls: string[] = [];
    const recordApi: Pick<RecordApi, 'onchange'> = {
      onchange: (_model: string, _values: RecordValues, changed: string | null): Promise<RecordValues> => {
        calls.push(changed ?? '');
        return Promise.resolve({ phone: '+51 987 654 321' });
      },
    };
    new FakeServer({ '/navigation': () => ({ actions: [], menus: [] }) }).install();
    ComponentTesting.configure([
      FormContext,
      { provide: RecordApi, useValue: recordApi },
      { provide: ArchButtonHost, useValue: {} },
    ]);
    const form = TestBed.inject(FormContext);
    form.model.set('res.partner');
    form.fields.set({ phone: field });
    form.state.record.set({ id: 5, ...record });
    return { form, calls };
  }

  async function create(attrs: Record<string, string>): Promise<ComponentFixture<LinkWidget>> {
    const fixture = TestBed.createComponent(LinkWidget);
    const node: ArchElement = { tag: 'field', attrs: { name: 'phone', widget: 'phone', ...attrs }, children: [] };
    fixture.componentRef.setInput('fieldName', 'phone');
    fixture.componentRef.setInput('field', field);
    fixture.componentRef.setInput('node', node);
    fixture.componentRef.setInput('readonly', false);
    fixture.componentRef.setInput('invalid', false);
    fixture.componentRef.setInput('inputId', 'field-phone');
    fixture.componentRef.setInput('display', 'block');
    await fixture.whenStable();
    return fixture;
  }

  function query(fixture: ComponentFixture<LinkWidget>, selector: string): HTMLElement | null {
    const element: unknown = fixture.nativeElement;
    return element instanceof HTMLElement ? element.querySelector<HTMLElement>(selector) : null;
  }

  it('asks the onchange once the phone is typed, not at every key', async () => {
    const { form, calls } = configure({ phone: false });
    const fixture = await create({});
    const input = query(fixture, 'input');
    if (!(input instanceof HTMLInputElement)) {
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

  it('opens the Send SMS dialog of the field when the sms module enables it', async () => {
    const { form } = configure({ phone: '+51 987 654 321' });
    const buttons: { method: string; arguments: object }[] = [];
    vi.spyOn(TestBed.inject(ArchButtonRunner), 'runObject').mockImplementation(
      (method: string, methodArguments: object) => {
        buttons.push({ method, arguments: methodArguments });
        return Promise.resolve();
      },
    );
    expect(form.model()).toBe('res.partner');
    const plain = await create({});
    expect(query(plain, 'button')).toBeNull();
    const fixture = await create({ options: "{'enable_sms': True}" });
    query(fixture, 'button')?.click();
    expect(buttons).toEqual([{ method: 'action_send_sms', arguments: { number_field_name: 'phone' } }]);
  });

  it('links web addresses but never another scheme', async () => {
    const cases: [string, string | null][] = [
      ['example.com/docs', 'https://example.com/docs'],
      ['www.example.com:8080', 'https://www.example.com:8080'],
      ['http://example.com', 'http://example.com'],
      ['javascript:alert(1)', null],
      ['JavaScript://%0aalert(1)', null],
      ['data:text/html,<script>', null],
    ];
    configure({ phone: false });
    for (const [address, expected] of cases) {
      const fixture = TestBed.createComponent(LinkWidget);
      const node: ArchElement = { tag: 'field', attrs: { name: 'phone', widget: 'url' }, children: [] };
      TestBed.inject(FormContext).state.record.set({ id: 5, phone: address });
      fixture.componentRef.setInput('fieldName', 'phone');
      fixture.componentRef.setInput('field', field);
      fixture.componentRef.setInput('node', node);
      fixture.componentRef.setInput('readonly', true);
      fixture.componentRef.setInput('invalid', false);
      fixture.componentRef.setInput('inputId', 'field-phone');
      fixture.componentRef.setInput('display', 'block');
      await fixture.whenStable();
      expect(query(fixture, 'a')?.getAttribute('href') ?? null).toBe(expected);
    }
  });
});
