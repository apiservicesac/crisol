import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { TranslocoTestingModule } from '@jsverse/transloco';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import type { ArchElement } from '../../core/api/types/viewArch';
import { FormContext } from '../form/host/formContext';
import { SettingsContext } from './settingsContext';
import { SettingsNode } from './settingsNode';

describe('SettingsNode', () => {
  it('labels a setting row with the string of the field it is for', async () => {
    TestBed.configureTestingModule({
      imports: [TranslocoTestingModule.forRoot({ langs: { es: {} }, translocoConfig: { defaultLang: 'es' } })],
      providers: [provideRouter([]), provideTanStackQuery(() => new QueryClient()), FormContext, SettingsContext],
    });
    const form = TestBed.inject(FormContext);
    form.fields.set({ sms_provider: { type: 'char', string: 'SMS Provider' } });
    const fixture = TestBed.createComponent(SettingsNode);
    const label: ArchElement = { tag: 'label', attrs: { for: 'sms_provider' }, children: [] };
    fixture.componentRef.setInput('node', label);
    await fixture.whenStable();
    const element: unknown = fixture.nativeElement;
    const rendered = element instanceof HTMLElement ? element.querySelector('label') : null;
    expect(rendered?.textContent.trim()).toBe('SMS Provider');
    expect(rendered?.getAttribute('for')).toBe('field-sms_provider');
  });
});
