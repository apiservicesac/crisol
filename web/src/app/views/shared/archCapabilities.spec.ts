import type { ArchElement } from '../../core/api/types/viewArch';
import { archCapabilities } from './archCapabilities';

describe('archCapabilities', () => {
  const root = (attrs: Record<string, string>): ArchElement => ({ tag: 'list', attrs, children: [] });

  it('allows everything an arch does not turn off', () => {
    expect(archCapabilities(root({}))).toEqual({ create: true, edit: true, delete: true, editable: null });
    expect(archCapabilities(null).create).toBe(true);
  });

  it('reads create, edit, delete and editable as Odoo writes them', () => {
    expect(archCapabilities(root({ create: '0', edit: 'false', delete: 'False', editable: 'bottom' }))).toEqual({
      create: false,
      edit: false,
      delete: false,
      editable: 'bottom',
    });
  });
});
