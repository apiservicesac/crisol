import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { TranslocoTestingModule } from '@jsverse/transloco';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import type { ArchElement } from '../../../core/api/types/archElement';
import { FormContext } from '../host/formContext';
import { FormNode } from './formNode';

describe('FormNode', () => {
  it('drops the box of an alert while it is invisible', async () => {
    TestBed.configureTestingModule({
      imports: [TranslocoTestingModule.forRoot({ langs: { es: {} }, translocoConfig: { defaultLang: 'es' } })],
      providers: [provideRouter([]), provideTanStackQuery(() => new QueryClient()), FormContext],
    });
    const form = TestBed.inject(FormContext);
    form.state.record.set({ id: 1, duplicate: false });
    const alert: ArchElement = {
      tag: 'div',
      attrs: { class: 'alert alert-warning', invisible: '{"op":"not","operand":{"field":"duplicate"}}' },
      children: [{ text: 'Potential duplicates' }],
    };
    const fixture = TestBed.createComponent(FormNode);
    fixture.componentRef.setInput('node', alert);
    await fixture.whenStable();
    const host: unknown = fixture.nativeElement;
    expect(host instanceof HTMLElement && host.className).toBe('hidden');
    form.state.setValue('duplicate', true);
    await fixture.whenStable();
    expect(host instanceof HTMLElement && host.className).toContain('bg-warning-soft');
  });
});
