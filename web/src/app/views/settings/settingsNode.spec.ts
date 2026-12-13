import { TestBed } from '@angular/core/testing';
import { ComponentTesting } from '../../../testing/componentTesting';
import { FakeServer } from '../../../testing/fakeServer';
import type { ArchElement } from '../../core/api/types/archElement';
import { FormContext } from '../form/host/formContext';
import { SettingsContext } from './settingsContext';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import { SettingsNode } from './settingsNode';

describe('SettingsNode', () => {
  it('labels a setting row with the string of the field it is for', async () => {
    new FakeServer({ '/navigation': () => ({ actions: [], menus: [] }) }).install();
    ComponentTesting.configure([FormContext, SettingsContext, { provide: ArchButtonHost, useValue: {} }]);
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
