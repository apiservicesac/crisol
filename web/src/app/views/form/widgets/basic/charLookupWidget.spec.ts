import { TestBed, type ComponentFixture } from '@angular/core/testing';
import { TranslocoTestingModule } from '@jsverse/transloco';
import { ApiError } from '../../../../core/api/apiError';
import { RecordApi } from '../../../../core/api/recordApi';
import type { RecordValues } from '../../../../core/api/types/recordValues';
import type { ArchElement } from '../../../../core/api/types/archElement';
import { ToastStore } from '../../../../core/feedback/toastStore';
import { FormContext } from '../../host/formContext';
import { CharLookupWidget } from './charLookupWidget';

describe('CharLookupWidget', () => {
  const calls: { method: string; arguments: object }[] = [];
  const toasts: string[] = [];

  async function create(enabled: boolean, answer: () => Promise<unknown>): Promise<ComponentFixture<CharLookupWidget>> {
    calls.length = 0;
    toasts.length = 0;
    const recordApi: Pick<RecordApi, 'call' | 'onchange'> = {
      call: (_model: string, method: string, _ids: number[], methodArguments: object): Promise<unknown> => {
        calls.push({ method, arguments: methodArguments });
        return answer();
      },
      onchange: (): Promise<RecordValues> => Promise.resolve({}),
    };
    const toastStore: Pick<ToastStore, 'show'> = {
      show: (_tone, message: string): void => {
        toasts.push(message);
      },
    };
    TestBed.configureTestingModule({
      imports: [TranslocoTestingModule.forRoot({ langs: { es: {} }, translocoConfig: { defaultLang: 'es' } })],
      providers: [
        FormContext,
        { provide: RecordApi, useValue: recordApi },
        { provide: ToastStore, useValue: toastStore },
      ],
    });
    const form = TestBed.inject(FormContext);
    form.model.set('res.partner');
    form.state.record.set({ id: 4, vat: '20100070970', name: false, l10n_pe_lookup_enabled: enabled });
    const fixture = TestBed.createComponent(CharLookupWidget);
    const node: ArchElement = {
      tag: 'field',
      attrs: {
        name: 'vat',
        widget: 'char_lookup',
        title: 'Consultar RUC/DNI',
        options: "{'method': 'l10n_pe_lookup', 'enabled_field': 'l10n_pe_lookup_enabled'}",
      },
      children: [],
    };
    fixture.componentRef.setInput('fieldName', 'vat');
    fixture.componentRef.setInput('field', { type: 'char', string: 'RUC' });
    fixture.componentRef.setInput('node', node);
    fixture.componentRef.setInput('readonly', false);
    fixture.componentRef.setInput('invalid', false);
    fixture.componentRef.setInput('inputId', 'field-vat');
    fixture.componentRef.setInput('display', 'row');
    await fixture.whenStable();
    return fixture;
  }

  function button(fixture: ComponentFixture<CharLookupWidget>): HTMLButtonElement | null {
    const element: unknown = fixture.nativeElement;
    return element instanceof HTMLElement ? element.querySelector('button') : null;
  }

  it('fills the form with what the lookup answers', async () => {
    const fixture = await create(true, () =>
      Promise.resolve({ values: { name: 'SUPERMERCADOS PERUANOS', state_id: [15, 'Lima'] } }),
    );
    expect(button(fixture)?.textContent).toContain('Consultar RUC/DNI');
    button(fixture)?.click();
    await fixture.whenStable();
    expect(calls).toEqual([{ method: 'l10n_pe_lookup', arguments: { number: '20100070970' } }]);
    const form = TestBed.inject(FormContext);
    expect(form.state.values()['name']).toBe('SUPERMERCADOS PERUANOS');
    expect(form.state.values()['state_id']).toEqual([15, 'Lima']);
  });

  it('hides without a configured service and shows why a lookup fails', async () => {
    const hidden = await create(false, () => Promise.resolve({}));
    expect(button(hidden)).toBeNull();
    TestBed.resetTestingModule();
    const failing = await create(true, () =>
      Promise.reject(new ApiError(422, 'validation', 'No se encontró ningún contribuyente para 20100070970.')),
    );
    button(failing)?.click();
    await failing.whenStable();
    expect(toasts).toEqual(['No se encontró ningún contribuyente para 20100070970.']);
  });
});
