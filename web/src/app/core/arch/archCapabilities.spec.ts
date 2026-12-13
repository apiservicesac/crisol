import type { ArchElement } from '../api/types/archElement';
import { ArchCapabilities } from './archCapabilities';

describe('ArchCapabilities', () => {
  const root = (attrs: Record<string, string>): ArchElement => ({ tag: 'list', attrs, children: [] });

  it('allows everything an arch does not turn off', () => {
    expect(ArchCapabilities.of(root({}))).toMatchObject({
      create: true,
      edit: true,
      delete: true,
      editable: null,
      open: true,
    });
    expect(ArchCapabilities.of(null).create).toBe(true);
  });

  it('reads create, edit, delete, editable and can_open as views write them', () => {
    expect(
      ArchCapabilities.of(root({ create: '0', edit: 'false', delete: 'False', editable: 'bottom', can_open: '0' })),
    ).toMatchObject({ create: false, edit: false, delete: false, editable: 'bottom', open: false });
  });
});
