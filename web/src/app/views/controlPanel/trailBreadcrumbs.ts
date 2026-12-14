import { computed, inject, type Signal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { injectQueries } from '@tanstack/angular-query';
import { RecordNames } from '../../core/data/recordNames';
import { ActionStack } from '../../core/router/actionStack';
import { CrisolUrl } from '../../core/router/crisolUrl';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import type { Breadcrumb } from './breadcrumbs';

export interface TrailBreadcrumbs {
  crumbs: Signal<Breadcrumb[]>;
  loaded: Signal<boolean>;
}

export function injectTrailBreadcrumbs(
  trail: Signal<readonly ResolvedStackEntry[]>,
  currentLabel: Signal<string>,
): TrailBreadcrumbs {
  const recordNames = inject(RecordNames);
  const transloco = inject(TranslocoService);
  const crisolUrl = inject(CrisolUrl);
  const actionStack = inject(ActionStack);
  const parentRecords = computed(() =>
    trail()
      .slice(0, -1)
      .flatMap((entry) => (typeof entry.resId === 'number' ? [{ model: entry.action.model, id: entry.resId }] : [])),
  );
  const names = injectQueries(() => ({
    queries: parentRecords().map((record) => recordNames.nameQuery(record.model, record.id)),
  }));
  const crumbs = computed(() => {
    const recordNames = names().map((query) => query.data());
    const prefixes = actionStack.prefixes(trail());
    return prefixes.map((stack, index) => {
      const entry = stack[stack.length - 1];
      if (index === prefixes.length - 1 || !entry) {
        return { label: currentLabel(), url: null };
      }
      const label =
        entry.resId === null
          ? entry.action.name
          : entry.resId === CrisolUrl.newRecord
            ? transloco.translate('form.newRecord')
            : (recordNames.shift() ?? '');
      return { label, url: crisolUrl.serialize(stack) };
    });
  });
  return { crumbs, loaded: computed(() => names().every((query) => !query.isPending())) };
}
