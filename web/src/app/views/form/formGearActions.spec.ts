import type { WindowAction } from '../../core/api/types/menuItem';
import { FormGearActions } from './formGearActions';

describe('FormGearActions', () => {
  const actions = new FormGearActions((key) => key);
  const send: WindowAction = {
    id: 7,
    xml_id: false,
    path: 'send',
    name: 'Send',
    model: 'test.partner',
    view_modes: ['form'],
    domain: [],
    context: {},
    target: 'new',
    binding_model: 'test.partner',
    help: false,
  };

  it('offers archiving, bound actions and deletion of a saved record', () => {
    const built = actions.build({
      archivable: true,
      archived: true,
      isNew: false,
      canDelete: true,
      boundActions: [send],
    });
    expect(built.map((action) => action.value)).toEqual(['unarchive', 'action:7', 'delete']);
    expect(FormGearActions.boundActionId('action:7')).toBe(7);
    expect(FormGearActions.boundActionId('delete')).toBeNull();
  });

  it('disables bound actions and deletion while the record is new', () => {
    const built = actions.build({ archivable: false, archived: false, isNew: true, canDelete: true, boundActions: [] });
    expect(built).toEqual([{ value: 'delete', label: 'actions.delete', icon: 'trash', disabled: true }]);
  });
});
