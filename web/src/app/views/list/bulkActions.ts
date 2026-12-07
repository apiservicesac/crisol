import { computed, inject, type Signal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectMutation } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { RecordApi } from '../../core/api/recordApi';
import { pluralKey } from '../../core/i18n/pluralKey';
import { Confirmation } from '../../design/confirmDialog/confirmation';
import { ToastStore } from '../../core/feedback/toastStore';
import type { GearAction } from '../controlPanel/gearMenu';
import type { ListSelection } from './listSelection';

type BulkOperation = 'archive' | 'unarchive' | 'delete';

interface BulkRequest {
  operation: BulkOperation;
  ids: number[];
}

export interface BulkActionsSource {
  model: Signal<string>;
  archivable: Signal<boolean>;
  /** The arch allows deleting (`delete="0"` turns it off). */
  deletable: Signal<boolean>;
  selection: ListSelection;
}

/** The gear menu of a list or kanban: archive, unarchive and delete the selected records (export comes later). */
export function injectBulkActions(source: BulkActionsSource) {
  const recordApi = inject(RecordApi);
  const queryClient = inject(QueryClient);
  const transloco = inject(TranslocoService);
  const toastStore = inject(ToastStore);
  const confirmation = inject(Confirmation);
  const errorDescriber = inject(ErrorDescriber);

  const mutation = injectMutation<BulkOperation, Error, BulkRequest>(() => ({
    mutationFn: async ({ operation, ids }) => {
      if (operation === 'delete') {
        await recordApi.unlink(source.model(), ids);
      } else {
        await recordApi.write(source.model(), ids, { active: operation === 'unarchive' });
      }
      return operation;
    },
    onSuccess: async (operation, { ids }) => {
      source.selection.clear();
      const message = transloco.translate(pluralKey(`actions.done.${operation}`, ids.length), { count: ids.length });
      toastStore.show('success', message);
      await queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(source.model()) });
    },
    onError: (error) => {
      toastStore.show('danger', errorDescriber.describe(error));
    },
  }));

  const actions = computed<GearAction[]>(() => {
    const noSelection = source.selection.count() === 0;
    const action = (value: BulkOperation, icon: GearAction['icon']): GearAction => ({
      value,
      label: transloco.translate(`actions.${value}`),
      icon,
      disabled: noSelection,
    });
    return [
      ...(source.archivable() ? [action('archive', 'archive'), action('unarchive', 'unarchive')] : []),
      ...(source.deletable() ? [action('delete', 'trash')] : []),
      {
        value: 'export',
        label: transloco.translate('actions.export'),
        icon: 'download',
        disabled: true,
        hint: transloco.translate('common.comingSoon'),
      },
    ];
  });

  const run = async (value: string): Promise<void> => {
    if (value !== 'archive' && value !== 'unarchive' && value !== 'delete') {
      return;
    }
    const ids = [...source.selection.ids()];
    if (value === 'delete') {
      const confirmed = await confirmation.ask({
        title: transloco.translate('actions.deleteTitle'),
        message: transloco.translate(pluralKey('actions.deleteMessage', ids.length), { count: ids.length }),
        confirmLabel: transloco.translate('actions.delete'),
        cancelLabel: transloco.translate('common.cancel'),
        danger: true,
      });
      if (!confirmed) {
        return;
      }
    }
    mutation.mutate({ operation: value, ids });
  };

  return { actions, run };
}
