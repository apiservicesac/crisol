import type { WindowAction } from '../../core/api/types/menuItem';
import type { GearAction } from '../controlPanel/gearMenu';

export interface FormGearState {
  archivable: boolean;
  archived: boolean;
  isNew: boolean;
  canCreate: boolean;
  canDelete: boolean;
  boundActions: readonly WindowAction[];
}

export class FormGearActions {
  static readonly boundActionPrefix = 'action:';

  constructor(private readonly translate: (key: string) => string) {}

  static boundActionId(value: string): number | null {
    return value.startsWith(FormGearActions.boundActionPrefix)
      ? Number(value.slice(FormGearActions.boundActionPrefix.length))
      : null;
  }

  build(state: FormGearState): GearAction[] {
    const actions: GearAction[] = [];
    if (state.canCreate && !state.isNew) {
      actions.push({ value: 'duplicate', label: this.translate('actions.duplicate'), icon: 'copy', disabled: false });
    }
    if (state.archivable) {
      const value = state.archived ? 'unarchive' : 'archive';
      actions.push({ value, label: this.translate(`actions.${value}`), icon: value, disabled: false });
    }
    for (const bound of state.boundActions) {
      actions.push({
        value: `${FormGearActions.boundActionPrefix}${bound.id}`,
        label: bound.name,
        icon: 'arrowRight',
        disabled: state.isNew,
      });
    }
    if (state.canDelete) {
      actions.push({
        value: 'delete',
        label: this.translate('actions.delete'),
        icon: 'trash',
        disabled: state.isNew,
      });
    }
    return actions;
  }
}
