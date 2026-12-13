import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { TranslocoTestingModule } from '@jsverse/transloco';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../core/api/recordApi';
import type { RecordValues } from '../../core/api/types/recordValues';
import type { ArchElement } from '../../core/api/types/archElement';
import { FormContext } from '../form/host/formContext';
import { SearchableSetting } from './searchableSetting';
import { SettingsContext } from './settingsContext';

describe('SearchableSetting', () => {
  it('asks the onchange a checkbox setting is watched by', async () => {
    const changed: string[] = [];
    const recordApi: Pick<RecordApi, 'onchange'> = {
      onchange: (_model: string, _values: RecordValues, field: string | null): Promise<RecordValues> => {
        changed.push(field ?? '');
        return Promise.resolve({ auth_totp_policy: 'employee_required' });
      },
    };
    TestBed.configureTestingModule({
      imports: [TranslocoTestingModule.forRoot({ langs: { es: {} }, translocoConfig: { defaultLang: 'es' } })],
      providers: [
        provideRouter([]),
        provideTanStackQuery(() => new QueryClient()),
        FormContext,
        SettingsContext,
        { provide: RecordApi, useValue: recordApi },
      ],
    });
    const form = TestBed.inject(FormContext);
    form.model.set('res.config.settings');
    form.fields.set({
      auth_totp_enforce: { type: 'boolean', string: 'Enforce two-factor authentication', onchange: true },
      auth_totp_policy: { type: 'selection', string: 'Policy' },
    });
    form.state.record.set({ id: 1, auth_totp_enforce: false, auth_totp_policy: false });
    const setting: ArchElement = {
      tag: 'setting',
      attrs: { id: 'auth_totp_policy' },
      children: [{ tag: 'field', attrs: { name: 'auth_totp_enforce' }, children: [] }],
    };
    const fixture = TestBed.createComponent(SearchableSetting);
    fixture.componentRef.setInput('node', setting);
    fixture.componentRef.setInput('childTemplate', null);
    await fixture.whenStable();
    const element: unknown = fixture.nativeElement;
    const checkbox = element instanceof HTMLElement ? element.querySelector('input[type=checkbox]') : null;
    if (!(checkbox instanceof HTMLInputElement)) {
      throw new Error('no checkbox');
    }
    checkbox.click();
    await fixture.whenStable();
    expect(changed).toEqual(['auth_totp_enforce']);
    expect(form.state.values()['auth_totp_policy']).toBe('employee_required');
  });
});
