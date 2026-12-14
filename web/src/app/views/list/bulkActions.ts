import { computed, inject, type Signal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { injectMutation } from '@tanstack/angular-query';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { RecordMutations } from '../../core/data/recordMutations';
import { PluralKey } from '../../core/i18n/pluralKey';
import { Confirmation } from '../../design/confirmDialog/confirmation';
import { ToastStore } from '../../core/feedback/toastStore';
import type { GearAction } from '../controlPanel/gearMenu';
import type { ListSelection } from './listSelection';
import { ActionService } from '../../core/actions/actionService';
import { ActionResolver } from '../../core/router/actionResolver';
import { InstalledAddons } from '../../core/registry/installedAddons';

type BulkOperation = 'duplicate' | 'archive' | 'unarchive' | 'delete';

interface BulkRequest {
  operation: BulkOperation;
  ids: number[];
}

export interface BulkActionsSource {
  model: Signal<string>;
  creatable: Signal<boolean>;
  archivable: Signal<boolean>;
  deletable: Signal<boolean>;
  selection: ListSelection;
}

export function injectBulkActions(source: BulkActionsSource) {
  const operationKeys: Readonly<Record<BulkOperation, { label: string; done: string }>> = {
    duplicate: { label: 'actions.duplicate', done: 'actions.done.duplicate' },
    archive: { label: 'actions.archive', done: 'actions.done.archive' },
    unarchive: { label: 'actions.unarchive', done: 'actions.done.unarchive' },
    delete: { label: 'actions.delete', done: 'actions.done.delete' },
  };
  const mutations = inject(RecordMutations);
  const transloco = inject(TranslocoService);
  const toastStore = inject(ToastStore);
  const confirmation = inject(Confirmation);
  const errorReporter = inject(ErrorReporter);
  const actionService = inject(ActionService);
  const actionResolver = inject(ActionResolver);
  const addons = inject(InstalledAddons);
  const boundPrefix = 'action:';
  const importModule = 'base_import';
  const importTag = 'import';

  const mutation = injectMutation<BulkOperation, Error, BulkRequest>(() => ({
    mutationFn: async ({ operation, ids }) => {
      if (operation === 'delete') {
        await mutations.unlink(source.model(), ids);
      } else if (operation === 'duplicate') {
        await mutations.copy(source.model(), ids);
      } else {
        await mutations.write(source.model(), ids, { active: operation === 'unarchive' });
      }
      return operation;
    },
    onSuccess: async (operation, { ids }) => {
      source.selection.clear();
      const message = transloco.translate(PluralKey.pluralKey(operationKeys[operation].done, ids.length), {
        count: ids.length,
      });
      toastStore.show('success', message);
      await mutations.refresh(source.model());
    },
    onError: (error) => {
      errorReporter.report(error);
    },
  }));

  const actions = computed<GearAction[]>(() => {
    const noSelection = source.selection.count() === 0;
    const action = (value: BulkOperation, icon: GearAction['icon']): GearAction => ({
      value,
      label: transloco.translate(operationKeys[value].label),
      icon,
      disabled: noSelection,
    });
    const exportAction: GearAction = {
      value: 'export',
      label: transloco.translate('actions.export'),
      icon: 'download',
      disabled: true,
      hint: transloco.translate('common.comingSoon'),
    };
    if (noSelection) {
      return [
        ...(source.creatable() && addons.isInstalled(importModule)
          ? [
              {
                value: importTag,
                label: transloco.translate('import.records'),
                icon: 'upload' as const,
                disabled: false,
              },
            ]
          : []),
        exportAction,
      ];
    }
    return [
      exportAction,
      ...(source.creatable() ? [action('duplicate', 'copy')] : []),
      ...(source.archivable() ? [action('archive', 'archive'), action('unarchive', 'unarchive')] : []),
      ...actionResolver.boundTo(source.model()).map((bound): GearAction => ({
        value: `${boundPrefix}${String(bound.id)}`,
        label: bound.name,
        icon: 'arrowRight',
        disabled: noSelection,
      })),
      ...(source.deletable() ? [action('delete', 'trash')] : []),
    ];
  });

  const run = async (value: string): Promise<void> => {
    if (value === importTag) {
      await actionService.run({ type: 'ir.actions.client', tag: importTag, params: { model: source.model() } });
      return;
    }
    if (value.startsWith(boundPrefix)) {
      const bound = actionResolver.byId(Number(value.slice(boundPrefix.length)));
      if (bound) {
        await actionService.openAction(bound, [...source.selection.ids()]);
      }
      return;
    }
    if (value !== 'duplicate' && value !== 'archive' && value !== 'unarchive' && value !== 'delete') {
      return;
    }
    const ids = [...source.selection.ids()];
    if (value === 'delete') {
      const confirmed = await confirmation.ask({
        title: transloco.translate('actions.deleteTitle'),
        message: transloco.translate(PluralKey.pluralKey('actions.deleteMessage', ids.length), { count: ids.length }),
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
