import type { FieldDescriptions } from '../../../core/api/types/fieldDescription';
import type { ArchElement } from '../../../core/api/types/archElement';
import { FormState } from './formState';

describe('FormState', () => {
  const fields: FieldDescriptions = {
    name: { type: 'char', string: 'Name', required: true },
    is_company: { type: 'boolean', string: 'Company' },
    parent_id: { type: 'many2one', string: 'Parent', relation: 'res.partner', required: true },
  };
  const arch: ArchElement = {
    tag: 'form',
    attrs: {},
    children: [
      { tag: 'field', attrs: { name: 'name' }, children: [] },
      { tag: 'field', attrs: { name: 'parent_id', invisible: '{"field":"is_company"}' }, children: [] },
    ],
  };

  it('tracks changes over the stored record', () => {
    const state = new FormState();
    state.record.set({ id: 7, name: 'Acme', is_company: false });
    expect(state.dirty()).toBe(false);
    state.setValue('name', 'Beta');
    expect(state.values()['name']).toBe('Beta');
    expect(state.dirty()).toBe(true);
    state.discard();
    expect(state.values()['name']).toBe('Acme');
  });

  it('serializes many2one changes as ids', () => {
    const state = new FormState();
    state.setValue('parent_id', [3, 'Beta']);
    state.setValue('name', null);
    expect(state.serializedChanges(fields)).toEqual({ parent_id: 3, name: false });
  });

  it('serializes every value for an onchange and keeps what it computed as changes', () => {
    const state = new FormState();
    state.record.set({ id: 1, name: 'Acme', is_company: true, parent_id: [3, 'Beta'] });
    state.setValue('name', 'Acme Corp');
    expect(state.serializedValues(fields)).toEqual({ name: 'Acme Corp', is_company: true, parent_id: 3 });
    state.applyComputed({ is_company: false });
    expect(state.serializedChanges(fields)).toEqual({ name: 'Acme Corp', is_company: false });
  });

  it('leaves the computed fields that take no writes out of what saving sends', () => {
    const state = new FormState();
    const withComputed: FieldDescriptions = {
      ...fields,
      complete_name: { type: 'char', string: 'Complete Name', readonly: true, depends: ['name'] },
      company_type: { type: 'selection', string: 'Company Type', depends: ['is_company'] },
    };
    state.setValue('name', 'Acme');
    state.applyComputed({ complete_name: 'Acme', company_type: 'company' });
    expect(state.serializedChanges(withComputed)).toEqual({ name: 'Acme', company_type: 'company' });
  });

  it('shows defaults under the edits of a new record and creates it with the values its action gave', () => {
    const state = new FormState();
    state.defaults.set({ is_company: false, name: '' });
    state.given.set({ is_company: true });
    state.setValue('name', 'Acme');
    expect(state.values()).toEqual({ is_company: true, name: 'Acme' });
    expect(state.serializedCreation(fields)).toEqual({ is_company: true, name: 'Acme' });
    expect(state.serializedChanges(fields)).toEqual({ name: 'Acme' });
  });

  it('reports required fields that are empty and visible', () => {
    const state = new FormState();
    state.record.set({ id: 1, name: '', is_company: true, parent_id: false });
    expect(state.missingRequiredFields(arch, fields)).toEqual(['name']);
    state.setValue('is_company', false);
    expect(state.missingRequiredFields(arch, fields)).toEqual(['name', 'parent_id']);
  });
});
