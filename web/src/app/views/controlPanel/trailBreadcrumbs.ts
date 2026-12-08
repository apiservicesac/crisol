import { computed, inject, type Signal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { injectQueries } from '@tanstack/angular-query';
import { RecordApi } from '../../core/api/recordApi';
import { ActionStack } from '../../core/router/actionStack';
import { CrisolUrl } from '../../core/router/crisolUrl';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import type { Breadcrumb } from './breadcrumbs';

/** The breadcrumbs of a screen, and whether the names of its records are read. */
export interface TrailBreadcrumbs {
  crumbs: Signal<Breadcrumb[]>;
  loaded: Signal<boolean>;
}

/**
 * The breadcrumbs of a stack: each action by its name and each record by its name, linked to the URL of its
 * stack; the last one is the screen shown, labelled by the screen itself.
 */
export function injectTrailBreadcrumbs(
  trail: Signal<readonly ResolvedStackEntry[]>,
  currentLabel: Signal<string>,
): TrailBreadcrumbs {
  const recordApi = inject(RecordApi);
  const transloco = inject(TranslocoService);
  const crisolUrl = inject(CrisolUrl);
  const actionStack = inject(ActionStack);
  const parentRecords = computed(() =>
    trail()
      .slice(0, -1)
      .flatMap((entry) => (typeof entry.resId === 'number' ? [{ model: entry.action.model, id: entry.resId }] : [])),
  );
  // One query per record, under its model's key, so renaming it refreshes the breadcrumb.
  const names = injectQueries(() => ({
    queries: parentRecords().map((record) => recordApi.recordNameQuery(record.model, record.id)),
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
